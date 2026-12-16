use chrono::Local;
use crossterm::{cursor::MoveToNextLine, event::{KeyCode, KeyEvent}, queue, style::Print};
use std::io::Stdout;

use crate::{
    models::TimeEntry,
    types::{Mode, UserCommand},
};

#[derive(PartialEq)]
pub enum AddPhase {
    SelectTrack,
    EnterTrackName,
    EnterDuration,
    EnterMessage,
    Confirm,
}

pub struct AddModeState {
    pub phase: AddPhase,
    pub available_tracks: Vec<String>,
    pub selected_index: usize,
    pub track_name: String,
    pub duration_input: String,
    pub message: String,
}

pub fn handle_input(event: KeyEvent, state: &mut AddModeState) -> Option<UserCommand> {
    match state.phase {
        AddPhase::SelectTrack => handle_select_track(event, state),
        AddPhase::EnterTrackName => handle_enter_track_name(event, state),
        AddPhase::EnterDuration => handle_enter_duration(event, state),
        AddPhase::EnterMessage => handle_enter_message(event, state),
        AddPhase::Confirm => handle_confirm(event, state),
    }
}

fn handle_select_track(event: KeyEvent, state: &mut AddModeState) -> Option<UserCommand> {
    let total = state.available_tracks.len() + 1; // +1 for "Enter new track name.."
    match event.code {
        KeyCode::Up => {
            if state.selected_index == 0 {
                state.selected_index = total - 1;
            } else {
                state.selected_index -= 1;
            }
        }
        KeyCode::Down => {
            state.selected_index = (state.selected_index + 1) % total;
        }
        KeyCode::Enter => {
            if state.selected_index == 0 {
                state.phase = AddPhase::EnterTrackName;
                state.track_name.clear();
            } else {
                state.track_name = state.available_tracks[state.selected_index - 1].clone();
                state.duration_input.clear();
                state.phase = AddPhase::EnterDuration;
            }
        }
        KeyCode::Esc => {
            return Some(UserCommand::ChangeMode(Mode::Display));
        }
        _ => {}
    }
    None
}

fn handle_enter_track_name(event: KeyEvent, state: &mut AddModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Enter => {
            if !state.track_name.is_empty() {
                state.duration_input.clear();
                state.phase = AddPhase::EnterDuration;
            }
        }
        KeyCode::Char(c) => {
            state.track_name.push(c);
        }
        KeyCode::Backspace => {
            state.track_name.pop();
        }
        KeyCode::Esc => {
            state.phase = AddPhase::SelectTrack;
        }
        _ => {}
    }
    None
}

fn handle_enter_duration(event: KeyEvent, state: &mut AddModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Enter => {
            if !state.duration_input.is_empty() {
                state.message.clear();
                state.phase = AddPhase::EnterMessage;
            }
        }
        KeyCode::Char(c) if c.is_ascii_digit() => {
            state.duration_input.push(c);
        }
        KeyCode::Backspace => {
            state.duration_input.pop();
        }
        KeyCode::Esc => {
            state.phase = AddPhase::SelectTrack;
        }
        _ => {}
    }
    None
}

fn handle_enter_message(event: KeyEvent, state: &mut AddModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Enter => {
            state.phase = AddPhase::Confirm;
        }
        KeyCode::Char(c) => {
            state.message.push(c);
        }
        KeyCode::Backspace => {
            state.message.pop();
        }
        KeyCode::Esc => {
            state.phase = AddPhase::EnterDuration;
        }
        _ => {}
    }
    None
}

fn handle_confirm(event: KeyEvent, state: &mut AddModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Enter => {
            let minutes: u32 = state.duration_input.parse().unwrap_or(0);
            let seconds = minutes * 60;
            let entry = TimeEntry::from_date(
                state.track_name.clone(),
                seconds,
                state.message.clone(),
                Local::now(),
            );
            return Some(UserCommand::AddTimeEntry(entry));
        }
        KeyCode::Esc => {
            state.phase = AddPhase::EnterMessage;
        }
        _ => {}
    }
    None
}

pub fn render(out: &Stdout, state: &AddModeState) {
    match state.phase {
        AddPhase::SelectTrack => render_select_track(out, state),
        AddPhase::EnterTrackName => render_enter_track_name(out, &state.track_name),
        AddPhase::EnterDuration => render_enter_duration(out, &state.track_name, &state.duration_input),
        AddPhase::EnterMessage => render_enter_message(out, &state.track_name, &state.duration_input, &state.message),
        AddPhase::Confirm => render_confirm(out, state),
    }
}

fn render_select_track(out: &Stdout, state: &AddModeState) {
    let mut out = out;
    queue!(
        out,
        Print("=== Add Time Entry ==="),
        MoveToNextLine(2),
        Print("Select a track:"),
        MoveToNextLine(1),
    )
    .unwrap();

    let marker = if state.selected_index == 0 { "> " } else { "  " };
    queue!(out, Print(format!("{}Enter new track name..", marker)), MoveToNextLine(1)).unwrap();

    for (i, track) in state.available_tracks.iter().enumerate() {
        let marker = if state.selected_index == i + 1 { "> " } else { "  " };
        queue!(out, Print(format!("{}{}", marker, track)), MoveToNextLine(1)).unwrap();
    }
}

fn render_enter_track_name(out: &Stdout, track_name: &str) {
    let mut out = out;
    queue!(
        out,
        Print("=== Add Time Entry ==="),
        MoveToNextLine(2),
        Print("Enter track name:"),
        MoveToNextLine(2),
        Print(format!("> {}", track_name)),
    )
    .unwrap();
}

fn render_enter_duration(out: &Stdout, track_name: &str, duration_input: &str) {
    let mut out = out;
    queue!(
        out,
        Print("=== Add Time Entry ==="),
        MoveToNextLine(2),
        Print(format!("Track: {}", track_name)),
        MoveToNextLine(2),
        Print("Duration in minutes:"),
        MoveToNextLine(2),
        Print(format!("> {}", duration_input)),
    )
    .unwrap();
}

fn render_enter_message(out: &Stdout, track_name: &str, duration_input: &str, message: &str) {
    let mut out = out;
    queue!(
        out,
        Print("=== Add Time Entry ==="),
        MoveToNextLine(2),
        Print(format!("Track: {}", track_name)),
        MoveToNextLine(1),
        Print(format!("Duration: {} minutes", duration_input)),
        MoveToNextLine(2),
        Print("Message (What did you do?)"),
        MoveToNextLine(2),
        Print(format!("> {}", message)),
    )
    .unwrap();
}

fn render_confirm(out: &Stdout, state: &AddModeState) {
    let mut out = out;
    queue!(
        out,
        Print("=== Add Time Entry - Confirm ==="),
        MoveToNextLine(2),
        Print(format!("Track:    {}", state.track_name)),
        MoveToNextLine(1),
        Print(format!("Duration: {} minutes", state.duration_input)),
        MoveToNextLine(1),
        Print(format!("Message:  {}", state.message)),
        MoveToNextLine(2),
        Print("[Enter] confirm | [Esc] go back"),
    )
    .unwrap();
}
