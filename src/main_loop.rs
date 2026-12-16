use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyEvent},
    execute, queue,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};
use std::{
    io::{stdout, Write},
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use crate::{
    modes::{
        add_mode,
        display_mode,
        list_mode,
        search_mode::{self, SearchPhase},
        start_timer_mode::{self, TimerModePhase},
    },
    state::AppState,
    store::{
        time_entries::{add_time_entry, get_all_time_entries},
        timers::{create_timer, delete_timer, get_all_timer_entries, get_timer_count},
        tracks,
    },
    types::UserCommand,
};
use crate::{
    modes::add_mode::AddPhase,
    store::{time_entries::TimeEntryStore, timers::TimerStore},
    types::Mode,
};

pub fn start_loop(
    timer_store: TimerStore,
    time_entry_store: TimeEntryStore,
) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let (tx, rx) = mpsc::channel();
    let state = Arc::new(Mutex::new(AppState::new()));
    let timers = Arc::new(Mutex::new(timer_store));
    let time_entries = Arc::new(Mutex::new(time_entry_store));
    let input_handle = input_loop(tx, Arc::clone(&state));

    action_loop(
        rx,
        Arc::clone(&state),
        Arc::clone(&timers),
        Arc::clone(&time_entries),
    );
    render_loop(
        Arc::clone(&state),
        Arc::clone(&timers),
        Arc::clone(&time_entries),
    );
    input_handle.join().unwrap();
    disable_raw_mode()?;
    Ok(())
}

enum LoopEvent<I> {
    Input(I),
    Tick,
}

fn input_loop(tx: Sender<LoopEvent<KeyEvent>>, state: Arc<Mutex<AppState>>) -> JoinHandle<()> {
    thread::spawn(move || {
        let tick_rate = Duration::from_millis(200);

        let mut last_tick = Instant::now();
        while state.lock().unwrap().mode != Mode::Quit {
            let timeout = tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));

            if event::poll(timeout).expect("poll works") {
                if let Event::Key(key) = event::read().expect("can read events") {
                    tx.send(LoopEvent::Input(key)).expect("can send events");
                }
            }

            if last_tick.elapsed() >= tick_rate {
                if let Ok(_) = tx.send(LoopEvent::Tick) {
                    last_tick = Instant::now();
                }
            }
        }
    })
}

fn action_loop(
    rx: Receiver<LoopEvent<KeyEvent>>,
    state: Arc<Mutex<AppState>>,
    timer_store: Arc<Mutex<TimerStore>>,
    time_entries: Arc<Mutex<TimeEntryStore>>,
) -> JoinHandle<()> {
    thread::spawn(move || {
        while state.lock().unwrap().mode != Mode::Quit {
            match rx.recv().unwrap() {
                LoopEvent::Input(event) => {
                    let mut res: Option<UserCommand> = None;
                    {
                        let mut s = state.lock().unwrap();
                        match s.mode {
                            Mode::Display => {
                                let amount_of_timers =
                                    get_timer_count(&timer_store.lock().unwrap()).unwrap_or(0);
                                res = display_mode::handle_input(
                                    event,
                                    &mut s.display_mode,
                                    amount_of_timers,
                                );
                            }
                            Mode::Track => {
                                res = start_timer_mode::handle_input(event, &mut s.timer_mode);
                            }
                            Mode::List => {
                                res = list_mode::handle_input(event, &mut s.list_mode);
                            }
                            Mode::Search => {
                                res = search_mode::handle_input(event, &mut s.search_mode);
                            }
                            Mode::Add => {
                                res = add_mode::handle_input(event, &mut s.add_mode);
                            }
                            Mode::Quit => {}
                        }
                    }

                    if let Some(cmd) = res {
                        match cmd {
                            UserCommand::ChangeMode(new_mode) => {
                                if new_mode == Mode::Quit {
                                    let mut out = stdout();
                                    execute!(out, Show, Clear(ClearType::All), MoveTo(0, 0))
                                        .unwrap();
                                    state.lock().unwrap().mode = Mode::Quit;
                                    return;
                                }
                                let mut s = state.lock().unwrap();
                                match new_mode {
                                    Mode::Track => {
                                        s.timer_mode.track_name.clear();
                                        s.timer_mode.message.clear();
                                        s.timer_mode.selected_index = 0;
                                        s.timer_mode.phase = TimerModePhase::SelectTrack;
                                        s.timer_mode.available_tracks =
                                            tracks::get_tracks().unwrap_or_default();
                                    }
                                    Mode::List => {
                                        let entries = get_all_time_entries(
                                            &time_entries.lock().unwrap(),
                                        )
                                        .unwrap_or_default();
                                        s.list_mode.reset(entries);
                                    }
                                    Mode::Search => {
                                        s.search_mode.phase = SearchPhase::EnterQuery;
                                        s.search_mode.query.clear();
                                        s.search_mode.results.clear();
                                        s.search_mode.page = 0;
                                        s.search_mode.selected_index = 0;
                                    }
                                    Mode::Add => {
                                        s.add_mode.phase = AddPhase::SelectTrack;
                                        s.add_mode.available_tracks =
                                            tracks::get_tracks().unwrap_or_default();
                                        s.add_mode.selected_index = 0;
                                        s.add_mode.track_name.clear();
                                        s.add_mode.duration_input.clear();
                                        s.add_mode.message.clear();
                                    }
                                    _ => {}
                                }
                                s.mode = new_mode;
                            }
                            UserCommand::StartTimer(track_name, message) => {
                                let _ = tracks::add_track(&track_name);
                                {
                                    let store = timer_store.lock().unwrap();
                                    let _ = create_timer(&store, track_name, message);
                                }
                                state.lock().unwrap().mode = Mode::Display;
                            }
                            UserCommand::StopTimer(index) => {
                                let store = timer_store.lock().unwrap();
                                let timers = get_all_timer_entries(&store);
                                let selected_timer =
                                    timers.ok().and_then(|t| t.into_iter().nth(index));
                                if let Some(timer) = selected_timer {
                                    let entry = timer.finish(chrono::Local::now());
                                    let done =
                                        add_time_entry(&time_entries.lock().unwrap(), &entry);
                                    if done.is_ok() {
                                        let _ = delete_timer(&store, timer.id);
                                    }
                                }
                            }
                            UserCommand::AddTimeEntry(entry) => {
                                let _ = tracks::add_track(&entry.track);
                                let _ =
                                    add_time_entry(&time_entries.lock().unwrap(), &entry);
                                state.lock().unwrap().mode = Mode::Display;
                            }
                            UserCommand::SearchEntries(query) => {
                                let store = time_entries.lock().unwrap();
                                let results = store.search(query.as_str()).ok();
                                let mut s = state.lock().unwrap();
                                if let Some(r) = results {
                                    s.search_mode.results = r
                                        .hits
                                        .iter()
                                        .map(|h| h.doc.inner.clone())
                                        .collect();
                                } else {
                                    s.search_mode.results.clear();
                                }
                                s.search_mode.page = 0;
                                s.search_mode.selected_index = 0;
                                s.search_mode.phase = SearchPhase::ViewResults;
                            }
                        }
                    }
                }
                LoopEvent::Tick => {}
            };
        }
    })
}

pub fn render_loop(
    state: Arc<Mutex<AppState>>,
    timers: Arc<Mutex<TimerStore>>,
    time_entries: Arc<Mutex<TimeEntryStore>>,
) -> JoinHandle<()> {
    thread::spawn(move || {
        while state.lock().unwrap().mode != Mode::Quit {
            let mut out = stdout();
            queue!(out, Hide, Clear(ClearType::All), MoveTo(0, 0),).unwrap();

            let s = state.lock().unwrap();
            match s.mode {
                Mode::Display => {
                    display_mode::render(
                        &out,
                        &s.display_mode,
                        &timers.lock().unwrap(),
                        &time_entries.lock().unwrap(),
                    );
                    drop(s);
                }
                Mode::Track => {
                    start_timer_mode::render(
                        &out,
                        &timers.lock().unwrap(),
                        &time_entries.lock().unwrap(),
                        &s.timer_mode,
                    );
                    drop(s);
                }
                Mode::List => {
                    list_mode::render(&out, &s.list_mode);
                    drop(s);
                }
                Mode::Search => {
                    search_mode::render(&out, &s.search_mode);
                    drop(s);
                }
                Mode::Add => {
                    add_mode::render(&out, &s.add_mode);
                    drop(s);
                }
                Mode::Quit => {
                    drop(s);
                }
            }

            out.flush().unwrap();

            thread::sleep(Duration::from_millis(200));
        }
    })
}
