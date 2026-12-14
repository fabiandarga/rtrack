use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent},
    execute, queue,
    style::Print,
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
        display_mode,
        start_timer_mode::{self, TimerModePhase},
    },
    state::AppState,
    store::{
        time_entries::add_time_entry,
        timers::{create_timer, delete_timer, get_all_timer_entries, get_timer_count},
        tracks,
    },
    types::UserCommand,
};
use crate::{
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
                    match event.code {
                        KeyCode::Esc | KeyCode::Char('q') => {
                            let mut out = stdout();
                            execute!(out, Show, Clear(ClearType::All), MoveTo(0, 0)).unwrap();
                            state.lock().unwrap().mode = Mode::Quit;
                        }
                        _ => {}
                    }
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
                            _ => {}
                        }
                    }

                    if let Some(cmd) = res {
                        match cmd {
                            UserCommand::ChangeMode(new_mode) => {
                                let mut s = state.lock().unwrap();
                                if new_mode == Mode::Track {
                                    s.timer_mode.track_name.clear();
                                    s.timer_mode.message.clear();
                                    s.timer_mode.selected_index = 0;
                                    s.timer_mode.phase = TimerModePhase::SelectTrack;
                                    s.timer_mode.available_tracks =
                                        tracks::get_tracks().unwrap_or_default();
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
                                        println!("Added time entry: {:?}", entry);
                                        let _ = delete_timer(&store, timer.id);
                                    }
                                }
                            }
                            UserCommand::PauseTimer(index) => {
                                println!("PauseTimer command received for index: {}", index);
                                // let store = timer_store.lock().unwrap();
                                // let timers = get_all_timer_entries(&store);
                                // let selected_timer =
                                //     timers.ok().and_then(|t| t.into_iter().nth(index));
                                // if let Some(timer) = selected_timer {
                                //     let _ = timer.pause();
                                // }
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
                _ => {
                    drop(s);
                    queue!(out, Print("OTHER")).unwrap();
                }
            }

            out.flush().unwrap();

            thread::sleep(Duration::from_millis(200));
        }
    })
}
