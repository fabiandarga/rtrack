use chrono::{DateTime, Local};
use crossterm::{
    cursor::MoveToNextLine,
    event::{KeyCode, KeyEvent},
    queue,
    style::Print,
};
use std::io::Stdout;

use crate::{
    models::Timer,
    store::{
        time_entries::{get_last_n_time_entries, TimeEntryStore},
        timers::{get_all_timer_entries, TimerStore},
    },
    types::{Mode, UserCommand},
    ui::display::{print_time_entry_table, print_timer_table},
};

pub struct DisplayModeState {
    pub selected_index: usize,
}

pub fn handle_input(
    event: KeyEvent,
    state: &mut DisplayModeState,
    max_entires: usize,
) -> Option<UserCommand> {
    match event.code {
        KeyCode::Up => {
            if state.selected_index == 0 {
                state.selected_index = max_entires - 1; // Wrap around to the last index
            } else {
                state.selected_index -= 1;
            }
        }
        KeyCode::Down => {
            if state.selected_index >= max_entires - 1 {
                state.selected_index = 0; // Wrap around to the first index
            } else {
                state.selected_index += 1;
            }
        }
        KeyCode::Char('s') => {
            return Some(UserCommand::ChangeMode(Mode::Track));
        }
        KeyCode::Char('t') => {
            return Some(UserCommand::StopTimer(state.selected_index));
        }
        KeyCode::Char('l') => {
            return Some(UserCommand::ChangeMode(Mode::List));
        }
        KeyCode::Char('r') => {
            return Some(UserCommand::ChangeMode(Mode::Search));
        }
        KeyCode::Char('a') => {
            return Some(UserCommand::ChangeMode(Mode::Add));
        }
        KeyCode::Char('c') => {
            return Some(UserCommand::ChangeMode(Mode::CheckIn));
        }
        KeyCode::Char('p') => {
            return Some(UserCommand::ChangeMode(Mode::Pomodoro));
        }
        KeyCode::Char('q') => {
            return Some(UserCommand::ChangeMode(Mode::Quit));
        }
        _ => {}
    }
    None
}

pub fn render(
    mut out: &Stdout,
    state: &DisplayModeState,
    timers: &TimerStore,
    time_entries: &TimeEntryStore,
) {
    // get entries info
    let last_time_entries = get_last_n_time_entries(time_entries, 3).unwrap();

    queue!(
        out,
        Print("=== RTrack ==="),
        MoveToNextLine(1),
        Print("Welcome to RTrack!"),
        MoveToNextLine(2),
        Print("Timers"),
        MoveToNextLine(1),
        Print("----------")
    )
    .expect("could not render Display Head");

    let timers_result = get_all_timer_entries(&timers).unwrap();
    let current_timers: Vec<Timer> = timers_result.iter().map(|doc| doc.inner.clone()).collect();
    let now: DateTime<Local> = Local::now();
    let timer_lines = print_timer_table(&current_timers, now, state.selected_index);
    timer_lines.iter().for_each(|line| {
        queue!(out, MoveToNextLine(1), Print(line)).unwrap();
    });

    queue!(
        out,
        MoveToNextLine(2),
        Print("[s] start new timer"),
        MoveToNextLine(1),
        Print("[t] stop selected timer"),
        MoveToNextLine(2),
        Print("Entries"),
        MoveToNextLine(1),
        Print("----------")
    )
    .expect("Could not render display mode");

    let time_entry_lines = print_time_entry_table(&last_time_entries);
    time_entry_lines.iter().for_each(|line| {
        queue!(out, MoveToNextLine(1), Print(line)).unwrap();
    });

    queue!(
        out,
        MoveToNextLine(2),
        Print("[l] list | [r] search | [a] add entry manually"),
        MoveToNextLine(2),
        Print("Tools"),
        MoveToNextLine(1),
        Print("----------"),
        MoveToNextLine(1),
        Print("[c] check-in session"),
        MoveToNextLine(1),
        Print("[p] pomodoro session"),
        MoveToNextLine(2),
        Print("[q] quit"),
    )
    .expect("Could not render display mode");
}
