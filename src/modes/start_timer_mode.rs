use crate::{
    store::{time_entries::TimeEntryStore, timers::TimerStore},
    types::UserCommand,
};
use crossterm::{cursor::MoveToNextLine, queue, style::Print};
use std::io::Stdout;

pub struct StartTimerModeState {
    pub track_name: String,
}

pub fn handle_input(
    event: crossterm::event::KeyEvent,
    state: &mut StartTimerModeState,
) -> Option<UserCommand> {
    match event.code {
        crossterm::event::KeyCode::Enter => {
            // Here you would handle the logic to start tracking with the given track name
            println!("Starting timer: {}", state.track_name);

            return Some(UserCommand::StartTimer(
                state.track_name.clone(),
                "Test".to_string(),
            ));
        }
        crossterm::event::KeyCode::Char(c) => {
            state.track_name.push(c);
        }
        crossterm::event::KeyCode::Backspace => {
            state.track_name.pop();
        }
        crossterm::event::KeyCode::Esc => {
            return Some(UserCommand::ChangeMode(crate::types::Mode::Display));
        }
        _ => {}
    }
    None
}

pub fn render(mut out: &Stdout, timers: &TimerStore, time_entries: &TimeEntryStore, track_name: &str) {
    queue!(
        out,
        Print("Enter Timer name:"),
        MoveToNextLine(2),
        Print(format!("> {}", track_name)),
    )
    .expect("Could not render Start Timer prompt");
}
