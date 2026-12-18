use crossterm::{
    cursor::MoveToNextLine,
    event::{KeyCode, KeyEvent},
    queue,
    style::Print,
};
use std::io::Stdout;
use std::time::{Duration, Instant};

use crate::{
    models::TimeEntry,
    types::{Mode, UserCommand},
    ui::{display::print_time_entry_table, format::seconds_to_hr_short},
    data::Seconds,
};

#[derive(Debug, PartialEq, Clone)]
pub enum CheckInPhase {
    SelectTrack,
    EnterTrackName,
    SetInterval,
    EnterFirstPlan,
    Running,
    PromptDone,
    PromptNext,
    PromptTrack,
    EnterNewTrackName,
    Report,
}

pub struct CheckInModeState {
    pub phase: CheckInPhase,
    // Setup
    pub available_tracks: Vec<String>,
    pub selected_index: usize,
    pub track_name: String,
    pub interval_input: String,
    pub interval_minutes: u32,
    // Running
    pub current_plan: String,
    pub interval_start: Instant,
    pub interval_duration: Duration,
    pub current_timer_doc_id: Option<u64>,
    // Prompts
    pub done_text: String,
    pub next_text: String,
    pub plan_text: String,
    pub next_track_name: String,
    pub next_track_selected: usize,
    // Report
    pub report_entries: Vec<TimeEntry>,
    pub report_page: usize,
    pub report_selected: usize,
    pub export_path: Option<String>,
}

impl CheckInModeState {
    pub fn new() -> Self {
        CheckInModeState {
            phase: CheckInPhase::SelectTrack,
            available_tracks: vec![],
            selected_index: 0,
            track_name: String::new(),
            interval_input: "15".to_string(),
            interval_minutes: 15,
            current_plan: String::new(),
            interval_start: Instant::now(),
            interval_duration: Duration::from_secs(15 * 60),
            current_timer_doc_id: None,
            done_text: String::new(),
            next_text: String::new(),
            plan_text: String::new(),
            next_track_name: String::new(),
            next_track_selected: 0,
            report_entries: vec![],
            report_page: 0,
            report_selected: 0,
            export_path: None,
        }
    }
}

pub fn handle_input(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match state.phase {
        CheckInPhase::SelectTrack => handle_select_track(event, state),
        CheckInPhase::EnterTrackName => handle_enter_track_name(event, state),
        CheckInPhase::SetInterval => handle_set_interval(event, state),
        CheckInPhase::EnterFirstPlan => handle_enter_first_plan(event, state),
        CheckInPhase::Running => handle_running(event, state),
        CheckInPhase::PromptDone => handle_prompt_done(event, state),
        CheckInPhase::PromptNext => handle_prompt_next(event, state),
        CheckInPhase::PromptTrack => handle_prompt_track(event, state),
        CheckInPhase::EnterNewTrackName => handle_enter_new_track_name(event, state),
        CheckInPhase::Report => handle_report(event, state),
    }
}

fn handle_select_track(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    let total_options = state.available_tracks.len() + 1;
    match event.code {
        KeyCode::Up => {
            if state.selected_index == 0 {
                state.selected_index = total_options.saturating_sub(1);
            } else {
                state.selected_index -= 1;
            }
        }
        KeyCode::Down => {
            if state.selected_index >= total_options.saturating_sub(1) {
                state.selected_index = 0;
            } else {
                state.selected_index += 1;
            }
        }
        KeyCode::Enter => {
            if state.selected_index < state.available_tracks.len() {
                state.track_name = state.available_tracks[state.selected_index].clone();
                state.phase = CheckInPhase::SetInterval;
            } else {
                state.track_name.clear();
                state.phase = CheckInPhase::EnterTrackName;
            }
        }
        KeyCode::Esc => {
            return Some(UserCommand::ChangeMode(Mode::Display));
        }
        _ => {}
    }
    None
}

fn handle_enter_track_name(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.track_name.push(c);
        }
        KeyCode::Backspace => {
            state.track_name.pop();
        }
        KeyCode::Enter => {
            if !state.track_name.is_empty() {
                state.phase = CheckInPhase::SetInterval;
            }
        }
        KeyCode::Esc => {
            state.track_name.clear();
            state.phase = CheckInPhase::SelectTrack;
            state.selected_index = 0;
        }
        _ => {}
    }
    None
}

fn handle_set_interval(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) if c.is_ascii_digit() => {
            state.interval_input.push(c);
        }
        KeyCode::Backspace => {
            state.interval_input.pop();
        }
        KeyCode::Enter => {
            let minutes: u32 = state.interval_input.parse().unwrap_or(15);
            if minutes > 0 {
                state.interval_minutes = minutes;
                // If track_name is empty, need to enter it
                if state.track_name.is_empty() {
                    state.track_name.clear();
                    // Go back to let them type a name - repurpose plan phase
                    state.phase = CheckInPhase::EnterFirstPlan;
                } else {
                    state.phase = CheckInPhase::EnterFirstPlan;
                }
            }
        }
        KeyCode::Esc => {
            state.phase = CheckInPhase::SelectTrack;
            state.selected_index = 0;
        }
        _ => {}
    }
    None
}

fn handle_enter_first_plan(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.plan_text.push(c);
        }
        KeyCode::Backspace => {
            state.plan_text.pop();
        }
        KeyCode::Enter => {
            if !state.plan_text.is_empty() {
                let track = state.track_name.clone();
                let plan = state.plan_text.clone();
                let interval = state.interval_minutes;
                return Some(UserCommand::StartCheckIn(track, plan, interval));
            }
        }
        KeyCode::Esc => {
            state.plan_text.clear();
            state.phase = CheckInPhase::SetInterval;
        }
        _ => {}
    }
    None
}

fn handle_running(event: KeyEvent, _state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Esc => {
            return Some(UserCommand::StopCheckIn);
        }
        KeyCode::Char('r') => {
            return Some(UserCommand::ViewCheckInReport);
        }
        _ => {}
    }
    None
}

fn handle_prompt_done(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.done_text.push(c);
        }
        KeyCode::Backspace => {
            state.done_text.pop();
        }
        KeyCode::Enter => {
            state.phase = CheckInPhase::PromptNext;
        }
        KeyCode::Esc => {
            // Skip - submit with "(skipped)"
            state.done_text = "(skipped)".to_string();
            state.phase = CheckInPhase::PromptNext;
        }
        _ => {}
    }
    None
}

fn handle_prompt_next(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.next_text.push(c);
        }
        KeyCode::Backspace => {
            state.next_text.pop();
        }
        KeyCode::Enter => {
            if state.next_text.is_empty() {
                state.next_text = state.current_plan.clone();
            }
            state.next_track_name.clear();
            state.next_track_selected = preselect_current_track(state);
            state.phase = CheckInPhase::PromptTrack;
        }
        KeyCode::Esc => {
            state.next_text = state.current_plan.clone();
            state.next_track_name.clear();
            state.next_track_selected = preselect_current_track(state);
            state.phase = CheckInPhase::PromptTrack;
        }
        _ => {}
    }
    None
}

fn preselect_current_track(state: &CheckInModeState) -> usize {
    state
        .available_tracks
        .iter()
        .position(|t| *t == state.track_name)
        .unwrap_or(0)
}

fn handle_prompt_track(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    let total_options = state.available_tracks.len() + 1;
    match event.code {
        KeyCode::Up => {
            if state.next_track_selected == 0 {
                state.next_track_selected = total_options.saturating_sub(1);
            } else {
                state.next_track_selected -= 1;
            }
        }
        KeyCode::Down => {
            if state.next_track_selected >= total_options.saturating_sub(1) {
                state.next_track_selected = 0;
            } else {
                state.next_track_selected += 1;
            }
        }
        KeyCode::Enter => {
            if state.next_track_selected < state.available_tracks.len() {
                let track = state.available_tracks[state.next_track_selected].clone();
                let done = state.done_text.clone();
                let next = state.next_text.clone();
                return Some(UserCommand::CheckInSubmit(done, next, track));
            } else {
                state.next_track_name.clear();
                state.phase = CheckInPhase::EnterNewTrackName;
            }
        }
        KeyCode::Esc => {
            // Keep same track
            let done = state.done_text.clone();
            let next = state.next_text.clone();
            let track = state.track_name.clone();
            return Some(UserCommand::CheckInSubmit(done, next, track));
        }
        _ => {}
    }
    None
}

fn handle_enter_new_track_name(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.next_track_name.push(c);
        }
        KeyCode::Backspace => {
            state.next_track_name.pop();
        }
        KeyCode::Enter => {
            if !state.next_track_name.is_empty() {
                let track = state.next_track_name.clone();
                let done = state.done_text.clone();
                let next = state.next_text.clone();
                return Some(UserCommand::CheckInSubmit(done, next, track));
            }
        }
        KeyCode::Esc => {
            state.next_track_name.clear();
            state.phase = CheckInPhase::PromptTrack;
        }
        _ => {}
    }
    None
}

const REPORT_PAGE_SIZE: usize = 15;

fn handle_report(event: KeyEvent, state: &mut CheckInModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char('e') => {
            return Some(UserCommand::ExportCheckInCsv);
        }
        KeyCode::Char('n') => {
            let total_pages = if state.report_entries.is_empty() {
                1
            } else {
                (state.report_entries.len() + REPORT_PAGE_SIZE - 1) / REPORT_PAGE_SIZE
            };
            if state.report_page + 1 < total_pages {
                state.report_page += 1;
            }
        }
        KeyCode::Char('p') => {
            if state.report_page > 0 {
                state.report_page -= 1;
            }
        }
        KeyCode::Esc => {
            state.phase = CheckInPhase::Running;
            state.export_path = None;
        }
        _ => {}
    }
    None
}

pub fn render(out: &Stdout, state: &CheckInModeState) {
    let mut out = out;
    queue!(
        out,
        Print("=== RTrack - Check-in Session ==="),
        MoveToNextLine(2),
    )
    .unwrap();

    match state.phase {
        CheckInPhase::SelectTrack => render_select_track(&mut out, state),
        CheckInPhase::EnterTrackName => render_enter_track_name(&mut out, state),
        CheckInPhase::SetInterval => render_set_interval(&mut out, state),
        CheckInPhase::EnterFirstPlan => render_enter_first_plan(&mut out, state),
        CheckInPhase::Running => render_running(&mut out, state),
        CheckInPhase::PromptDone => render_prompt_done(&mut out, state),
        CheckInPhase::PromptNext => render_prompt_next(&mut out, state),
        CheckInPhase::PromptTrack => render_prompt_track(&mut out, state),
        CheckInPhase::EnterNewTrackName => render_enter_new_track_name(&mut out, state),
        CheckInPhase::Report => render_report(&mut out, state),
    }
}

fn render_select_track(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print("Select a track for this session:"),
        MoveToNextLine(2),
    )
    .unwrap();

    for (i, track) in state.available_tracks.iter().enumerate() {
        let marker = if i == state.selected_index { "> " } else { "  " };
        queue!(out, Print(format!("{}{}", marker, track)), MoveToNextLine(1)).unwrap();
    }

    let new_marker = if state.selected_index == state.available_tracks.len() {
        "> "
    } else {
        "  "
    };
    queue!(
        out,
        Print(format!("{}[Enter new name...]", new_marker)),
        MoveToNextLine(2),
        Print("[Up/Down] select | [Enter] confirm | [Esc] back"),
    )
    .unwrap();
}

fn render_enter_track_name(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print("Enter new track name:"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.track_name)),
        MoveToNextLine(2),
        Print("[Enter] confirm | [Esc] back"),
    )
    .unwrap();
}

fn render_set_interval(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print(format!("Track: {}", state.track_name)),
        MoveToNextLine(2),
        Print("Check-in interval (minutes):"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.interval_input)),
        MoveToNextLine(2),
        Print("[Enter] confirm | [Esc] back"),
    )
    .unwrap();
}

fn render_enter_first_plan(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print(format!("Track: {} | Interval: {} min", state.track_name, state.interval_minutes)),
        MoveToNextLine(2),
        Print("What will you work on first?"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.plan_text)),
        MoveToNextLine(2),
        Print("[Enter] start session | [Esc] back"),
    )
    .unwrap();
}

fn render_running(out: &mut &Stdout, state: &CheckInModeState) {
    let elapsed = state.interval_start.elapsed();
    let remaining = state.interval_duration.saturating_sub(elapsed);
    let elapsed_secs = elapsed.as_secs() as i64;
    let total_secs = state.interval_duration.as_secs() as i64;
    let remaining_secs = remaining.as_secs() as i64;

    // Progress bar
    let bar_width = 40;
    let progress = if total_secs > 0 {
        ((elapsed_secs as f64 / total_secs as f64) * bar_width as f64).min(bar_width as f64) as usize
    } else {
        0
    };
    let bar: String = format!(
        "[{}{}]",
        "#".repeat(progress),
        "-".repeat(bar_width - progress)
    );

    queue!(
        out,
        Print(format!("Track: {}", state.track_name)),
        MoveToNextLine(1),
        Print(format!("Plan:  {}", state.current_plan)),
        MoveToNextLine(2),
        Print(bar),
        MoveToNextLine(1),
        Print(format!(
            "Elapsed: {}  |  Remaining: {}  |  Interval: {} min",
            seconds_to_hr_short(Seconds::new(elapsed_secs)),
            seconds_to_hr_short(Seconds::new(remaining_secs)),
            state.interval_minutes,
        )),
        MoveToNextLine(2),
        Print("[Esc] stop session | [r] view report"),
    )
    .unwrap();
}

fn render_prompt_done(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print("--- Check-in Time! ---"),
        MoveToNextLine(2),
        Print(format!("You planned: {}", state.plan_text)),
        MoveToNextLine(2),
        Print("What did you do?"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.done_text)),
        MoveToNextLine(2),
        Print("[Enter] next | [Esc] skip"),
    )
    .unwrap();
}

fn render_prompt_next(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print("--- Check-in Time! ---"),
        MoveToNextLine(2),
        Print(format!("Done: {}", state.done_text)),
        MoveToNextLine(2),
        Print("What will you work on next?"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.next_text)),
        MoveToNextLine(2),
        Print("[Enter] submit | [Esc] reuse previous plan"),
    )
    .unwrap();
}

fn render_prompt_track(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print("--- Check-in Time! ---"),
        MoveToNextLine(2),
        Print(format!("Done: {}", state.done_text)),
        MoveToNextLine(1),
        Print(format!("Next: {}", state.next_text)),
        MoveToNextLine(2),
        Print("Select track for next interval:"),
        MoveToNextLine(1),
    )
    .unwrap();

    for (i, track) in state.available_tracks.iter().enumerate() {
        let marker = if i == state.next_track_selected { "> " } else { "  " };
        let current = if *track == state.track_name { " (current)" } else { "" };
        queue!(out, Print(format!("{}{}{}", marker, track, current)), MoveToNextLine(1)).unwrap();
    }

    let new_marker = if state.next_track_selected == state.available_tracks.len() {
        "> "
    } else {
        "  "
    };
    queue!(
        out,
        Print(format!("{}[Enter new name...]", new_marker)),
        MoveToNextLine(2),
        Print("[Up/Down] select | [Enter] confirm | [Esc] keep current track"),
    )
    .unwrap();
}

fn render_enter_new_track_name(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print("--- Check-in Time! ---"),
        MoveToNextLine(2),
        Print(format!("Done: {}", state.done_text)),
        MoveToNextLine(1),
        Print(format!("Next: {}", state.next_text)),
        MoveToNextLine(2),
        Print("Enter new track name:"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.next_track_name)),
        MoveToNextLine(2),
        Print("[Enter] confirm | [Esc] back"),
    )
    .unwrap();
}

fn render_report(out: &mut &Stdout, state: &CheckInModeState) {
    queue!(
        out,
        Print(format!("Report: {} - Today's entries", state.track_name)),
        MoveToNextLine(2),
    )
    .unwrap();

    if state.report_entries.is_empty() {
        queue!(out, Print("No entries yet."), MoveToNextLine(1)).unwrap();
    } else {
        let total = state.report_entries.len();
        let total_pages = (total + REPORT_PAGE_SIZE - 1) / REPORT_PAGE_SIZE;
        let start = state.report_page * REPORT_PAGE_SIZE;
        let end = (start + REPORT_PAGE_SIZE).min(total);

        let page_entries: Vec<TimeEntry> = state.report_entries[start..end].to_vec();
        let lines = print_time_entry_table(&page_entries);
        for line in &lines {
            queue!(out, Print(line), MoveToNextLine(1)).unwrap();
        }

        // Total duration
        let total_secs: u32 = state.report_entries.iter().map(|e| e.minutes).sum();
        queue!(
            out,
            MoveToNextLine(1),
            Print(format!(
                "Total: {} ({} entries)",
                seconds_to_hr_short(Seconds::new(total_secs as i64)),
                total,
            )),
            MoveToNextLine(1),
            Print(format!("Page {}/{}", state.report_page + 1, total_pages)),
        )
        .unwrap();
    }

    if let Some(ref path) = state.export_path {
        queue!(
            out,
            MoveToNextLine(1),
            Print(format!("Exported to: {}", path)),
        )
        .unwrap();
    }

    queue!(
        out,
        MoveToNextLine(2),
        Print("[e] export CSV | [n] next page | [p] prev page | [Esc] back"),
    )
    .unwrap();
}
