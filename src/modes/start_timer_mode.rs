use crate::{
    store::{time_entries::TimeEntryStore, timers::TimerStore},
    types::UserCommand,
};
use crossterm::{cursor::MoveToNextLine, queue, style::Print};
use std::io::Stdout;

#[derive(PartialEq)]
pub enum TimerModePhase {
    SelectTrack,
    EnterName,
    EnterMessage,
}

pub struct StartTimerModeState {
    pub phase: TimerModePhase,
    pub available_tracks: Vec<String>,
    pub selected_index: usize,
    pub track_name: String,
    pub message: String,
}

pub fn handle_input(
    event: crossterm::event::KeyEvent,
    state: &mut StartTimerModeState,
) -> Option<UserCommand> {
    match state.phase {
        TimerModePhase::SelectTrack => handle_select_track(event, state),
        TimerModePhase::EnterName => handle_enter_name(event, state),
        TimerModePhase::EnterMessage => handle_enter_message(event, state),
    }
}

fn handle_select_track(
    event: crossterm::event::KeyEvent,
    state: &mut StartTimerModeState,
) -> Option<UserCommand> {
    let total = state.available_tracks.len() + 1; // +1 for "Enter new track name.."
    match event.code {
        crossterm::event::KeyCode::Up => {
            if state.selected_index == 0 {
                state.selected_index = total - 1;
            } else {
                state.selected_index -= 1;
            }
        }
        crossterm::event::KeyCode::Down => {
            state.selected_index = (state.selected_index + 1) % total;
        }
        crossterm::event::KeyCode::Enter => {
            if state.selected_index == 0 {
                state.phase = TimerModePhase::EnterName;
                state.track_name.clear();
            } else {
                state.track_name = state.available_tracks[state.selected_index - 1].clone();
                state.message.clear();
                state.phase = TimerModePhase::EnterMessage;
            }
        }
        crossterm::event::KeyCode::Esc => {
            return Some(UserCommand::ChangeMode(crate::types::Mode::Display));
        }
        _ => {}
    }
    None
}

fn handle_enter_name(
    event: crossterm::event::KeyEvent,
    state: &mut StartTimerModeState,
) -> Option<UserCommand> {
    match event.code {
        crossterm::event::KeyCode::Enter => {
            if !state.track_name.is_empty() {
                state.message.clear();
                state.phase = TimerModePhase::EnterMessage;
            }
        }
        crossterm::event::KeyCode::Char(c) => {
            state.track_name.push(c);
        }
        crossterm::event::KeyCode::Backspace => {
            state.track_name.pop();
        }
        crossterm::event::KeyCode::Esc => {
            state.phase = TimerModePhase::SelectTrack;
        }
        _ => {}
    }
    None
}

fn handle_enter_message(
    event: crossterm::event::KeyEvent,
    state: &mut StartTimerModeState,
) -> Option<UserCommand> {
    match event.code {
        crossterm::event::KeyCode::Enter => {
            return Some(UserCommand::StartTimer(
                state.track_name.clone(),
                state.message.clone(),
            ));
        }
        crossterm::event::KeyCode::Char(c) => {
            state.message.push(c);
        }
        crossterm::event::KeyCode::Backspace => {
            state.message.pop();
        }
        crossterm::event::KeyCode::Esc => {
            state.phase = TimerModePhase::EnterName;
        }
        _ => {}
    }
    None
}

pub fn render(out: &Stdout, _timers: &TimerStore, _time_entries: &TimeEntryStore, state: &StartTimerModeState) {
    match state.phase {
        TimerModePhase::SelectTrack => render_select_track(out, state),
        TimerModePhase::EnterName => render_enter_name(out, &state.track_name),
        TimerModePhase::EnterMessage => render_enter_message(out, &state.track_name, &state.message),
    }
}

fn render_select_track(mut out: &Stdout, state: &StartTimerModeState) {
    queue!(out, Print("Select a track:"), MoveToNextLine(1)).expect("Could not render");

    let marker = if state.selected_index == 0 { "> " } else { "  " };
    queue!(
        out,
        Print(format!("{}Enter new track name..", marker)),
        MoveToNextLine(1),
    )
    .expect("Could not render");

    for (i, track) in state.available_tracks.iter().enumerate() {
        let marker = if state.selected_index == i + 1 { "> " } else { "  " };
        queue!(
            out,
            Print(format!("{}{}", marker, track)),
            MoveToNextLine(1),
        )
        .expect("Could not render");
    }
}

fn render_enter_name(mut out: &Stdout, track_name: &str) {
    queue!(
        out,
        Print("Enter Timer name:"),
        MoveToNextLine(2),
        Print(format!("> {}", track_name)),
    )
    .expect("Could not render Start Timer prompt");
}

fn render_enter_message(mut out: &Stdout, track_name: &str, message: &str) {
    queue!(
        out,
        Print(format!("Track: {}", track_name)),
        MoveToNextLine(2),
        Print("Message (What are you doing?)"),
        MoveToNextLine(2),
        Print(format!("> {}", message)),
    )
    .expect("Could not render Enter Message prompt");
}
