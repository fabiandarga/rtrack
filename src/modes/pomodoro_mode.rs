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
pub enum PomodoroPhase {
    SelectTrack,
    EnterTrackName,
    Configure,
    Work,
    PromptNote,
    ShortBreak,
    LongBreak,
    BreakDone,
    Report,
}

pub struct PomodoroModeState {
    pub phase: PomodoroPhase,
    // Setup
    pub available_tracks: Vec<String>,
    pub selected_index: usize,
    pub track_name: String,
    // Config
    pub work_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub pomos_before_long: u32,
    pub config_selected: usize,
    pub config_input: String,
    // Running
    pub phase_start: Instant,
    pub phase_duration: Duration,
    pub current_timer_doc_id: Option<u64>,
    pub pomodoro_count: u32,
    pub total_pomodoros: u32,
    // Prompt
    pub note_text: String,
    // Report
    pub return_phase: PomodoroPhase,
    pub session_entries: Vec<TimeEntry>,
    pub report_page: usize,
}

impl PomodoroModeState {
    pub fn new() -> Self {
        PomodoroModeState {
            phase: PomodoroPhase::SelectTrack,
            available_tracks: vec![],
            selected_index: 0,
            track_name: String::new(),
            work_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            pomos_before_long: 4,
            config_selected: 0,
            config_input: String::new(),
            phase_start: Instant::now(),
            phase_duration: Duration::from_secs(25 * 60),
            current_timer_doc_id: None,
            pomodoro_count: 0,
            total_pomodoros: 0,
            note_text: String::new(),
            return_phase: PomodoroPhase::Work,
            session_entries: vec![],
            report_page: 0,
        }
    }
}

pub fn handle_input(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match state.phase {
        PomodoroPhase::SelectTrack => handle_select_track(event, state),
        PomodoroPhase::EnterTrackName => handle_enter_track_name(event, state),
        PomodoroPhase::Configure => handle_configure(event, state),
        PomodoroPhase::Work => handle_work(event, state),
        PomodoroPhase::PromptNote => handle_prompt_note(event, state),
        PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => handle_break(event, state),
        PomodoroPhase::BreakDone => handle_break_done(event, state),
        PomodoroPhase::Report => handle_report(event, state),
    }
}

fn handle_select_track(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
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
                state.config_selected = 0;
                state.config_input.clear();
                state.phase = PomodoroPhase::Configure;
            } else {
                state.track_name.clear();
                state.phase = PomodoroPhase::EnterTrackName;
            }
        }
        KeyCode::Esc => {
            return Some(UserCommand::ChangeMode(Mode::Display));
        }
        _ => {}
    }
    None
}

fn handle_enter_track_name(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.track_name.push(c);
        }
        KeyCode::Backspace => {
            state.track_name.pop();
        }
        KeyCode::Enter => {
            if !state.track_name.is_empty() {
                state.config_selected = 0;
                state.config_input.clear();
                state.phase = PomodoroPhase::Configure;
            }
        }
        KeyCode::Esc => {
            state.track_name.clear();
            state.phase = PomodoroPhase::SelectTrack;
            state.selected_index = 0;
        }
        _ => {}
    }
    None
}

fn handle_configure(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Up => {
            if state.config_selected == 0 {
                state.config_selected = 3;
            } else {
                state.config_selected -= 1;
            }
            state.config_input.clear();
        }
        KeyCode::Down => {
            if state.config_selected >= 3 {
                state.config_selected = 0;
            } else {
                state.config_selected += 1;
            }
            state.config_input.clear();
        }
        KeyCode::Char(c) if c.is_ascii_digit() => {
            state.config_input.push(c);
            if let Ok(val) = state.config_input.parse::<u32>() {
                if val > 0 {
                    match state.config_selected {
                        0 => state.work_minutes = val,
                        1 => state.short_break_minutes = val,
                        2 => state.long_break_minutes = val,
                        3 => state.pomos_before_long = val,
                        _ => {}
                    }
                }
            }
        }
        KeyCode::Backspace => {
            state.config_input.pop();
            if state.config_input.is_empty() {
                match state.config_selected {
                    0 => state.work_minutes = 25,
                    1 => state.short_break_minutes = 5,
                    2 => state.long_break_minutes = 15,
                    3 => state.pomos_before_long = 4,
                    _ => {}
                }
            } else if let Ok(val) = state.config_input.parse::<u32>() {
                if val > 0 {
                    match state.config_selected {
                        0 => state.work_minutes = val,
                        1 => state.short_break_minutes = val,
                        2 => state.long_break_minutes = val,
                        3 => state.pomos_before_long = val,
                        _ => {}
                    }
                }
            }
        }
        KeyCode::Enter => {
            let track = state.track_name.clone();
            let work = state.work_minutes;
            let short_break = state.short_break_minutes;
            let long_break = state.long_break_minutes;
            let pomos = state.pomos_before_long;
            return Some(UserCommand::StartPomodoro(track, work, short_break, long_break, pomos));
        }
        KeyCode::Esc => {
            state.phase = PomodoroPhase::SelectTrack;
            state.selected_index = 0;
        }
        _ => {}
    }
    None
}

fn handle_work(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Esc => {
            return Some(UserCommand::StopPomodoro);
        }
        KeyCode::Char('r') => {
            state.return_phase = PomodoroPhase::Work;
            state.report_page = 0;
            state.phase = PomodoroPhase::Report;
        }
        _ => {}
    }
    None
}

fn handle_prompt_note(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char(c) => {
            state.note_text.push(c);
        }
        KeyCode::Backspace => {
            state.note_text.pop();
        }
        KeyCode::Enter => {
            let note = if state.note_text.is_empty() {
                "(no note)".to_string()
            } else {
                state.note_text.clone()
            };
            return Some(UserCommand::PomodoroNote(note));
        }
        KeyCode::Esc => {
            return Some(UserCommand::PomodoroNote("(skipped)".to_string()));
        }
        _ => {}
    }
    None
}

fn handle_break(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Esc => {
            return Some(UserCommand::StopPomodoro);
        }
        KeyCode::Char('s') => {
            return Some(UserCommand::SkipBreak);
        }
        KeyCode::Char('r') => {
            state.return_phase = state.phase.clone();
            state.report_page = 0;
            state.phase = PomodoroPhase::Report;
        }
        _ => {}
    }
    None
}

fn handle_break_done(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Enter => {
            return Some(UserCommand::SkipBreak);
        }
        KeyCode::Esc => {
            return Some(UserCommand::StopPomodoro);
        }
        KeyCode::Char('r') => {
            state.return_phase = PomodoroPhase::BreakDone;
            state.report_page = 0;
            state.phase = PomodoroPhase::Report;
        }
        _ => {}
    }
    None
}

const REPORT_PAGE_SIZE: usize = 15;

fn handle_report(event: KeyEvent, state: &mut PomodoroModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Char('n') => {
            let total_pages = if state.session_entries.is_empty() {
                1
            } else {
                (state.session_entries.len() + REPORT_PAGE_SIZE - 1) / REPORT_PAGE_SIZE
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
            state.phase = state.return_phase.clone();
        }
        _ => {}
    }
    None
}

// ─── Render ─────────────────────────────────────────────────────────────

pub fn render(out: &Stdout, state: &PomodoroModeState) {
    let mut out = out;
    queue!(
        out,
        Print("=== RTrack - Pomodoro Timer ==="),
        MoveToNextLine(2),
    )
    .unwrap();

    match state.phase {
        PomodoroPhase::SelectTrack => render_select_track(&mut out, state),
        PomodoroPhase::EnterTrackName => render_enter_track_name(&mut out, state),
        PomodoroPhase::Configure => render_configure(&mut out, state),
        PomodoroPhase::Work => render_work(&mut out, state),
        PomodoroPhase::PromptNote => render_prompt_note(&mut out, state),
        PomodoroPhase::ShortBreak => render_break(&mut out, state, "SHORT BREAK"),
        PomodoroPhase::LongBreak => render_break(&mut out, state, "LONG BREAK"),
        PomodoroPhase::BreakDone => render_break_done(&mut out, state),
        PomodoroPhase::Report => render_report(&mut out, state),
    }
}

fn render_select_track(out: &mut &Stdout, state: &PomodoroModeState) {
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

fn render_enter_track_name(out: &mut &Stdout, state: &PomodoroModeState) {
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

fn render_configure(out: &mut &Stdout, state: &PomodoroModeState) {
    queue!(
        out,
        Print(format!("Track: {}", state.track_name)),
        MoveToNextLine(2),
        Print("Configure Pomodoro settings:"),
        MoveToNextLine(2),
    )
    .unwrap();

    let fields = [
        ("Work duration (min)", state.work_minutes),
        ("Short break (min)", state.short_break_minutes),
        ("Long break (min)", state.long_break_minutes),
        ("Pomodoros before long break", state.pomos_before_long),
    ];

    for (i, (label, value)) in fields.iter().enumerate() {
        let marker = if i == state.config_selected { "> " } else { "  " };
        let editing = if i == state.config_selected && !state.config_input.is_empty() {
            format!(" (editing: {})", state.config_input)
        } else {
            String::new()
        };
        queue!(
            out,
            Print(format!("{}{}: {}{}", marker, label, value, editing)),
            MoveToNextLine(1),
        )
        .unwrap();
    }

    queue!(
        out,
        MoveToNextLine(1),
        Print("[Up/Down] select field | [0-9] set value | [Enter] start | [Esc] back"),
    )
    .unwrap();
}

fn render_work(out: &mut &Stdout, state: &PomodoroModeState) {
    let elapsed = state.phase_start.elapsed();
    let remaining = state.phase_duration.saturating_sub(elapsed);
    let elapsed_secs = elapsed.as_secs() as i64;
    let total_secs = state.phase_duration.as_secs() as i64;
    let remaining_secs = remaining.as_secs() as i64;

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

    let cycle_pos = (state.total_pomodoros % state.pomos_before_long) + 1;

    queue!(
        out,
        Print(format!("Track: {}", state.track_name)),
        MoveToNextLine(1),
        Print(format!("Pomodoro {}/{}  |  Total completed: {}", cycle_pos, state.pomos_before_long, state.pomodoro_count)),
        MoveToNextLine(2),
        Print("WORK"),
        MoveToNextLine(2),
        Print(bar),
        MoveToNextLine(1),
        Print(format!(
            "Elapsed: {}  |  Remaining: {}",
            seconds_to_hr_short(Seconds::new(elapsed_secs)),
            seconds_to_hr_short(Seconds::new(remaining_secs)),
        )),
        MoveToNextLine(2),
        Print("[Esc] stop | [r] report"),
    )
    .unwrap();
}

fn render_prompt_note(out: &mut &Stdout, state: &PomodoroModeState) {
    queue!(
        out,
        Print("Work phase complete!"),
        MoveToNextLine(2),
        Print("What did you accomplish?"),
        MoveToNextLine(1),
        Print(format!("> {}_", state.note_text)),
        MoveToNextLine(2),
        Print("[Enter] submit | [Esc] skip"),
    )
    .unwrap();
}

fn render_break(out: &mut &Stdout, state: &PomodoroModeState, label: &str) {
    let elapsed = state.phase_start.elapsed();
    let remaining = state.phase_duration.saturating_sub(elapsed);
    let elapsed_secs = elapsed.as_secs() as i64;
    let total_secs = state.phase_duration.as_secs() as i64;
    let remaining_secs = remaining.as_secs() as i64;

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
        Print(format!("Pomodoros completed: {}", state.pomodoro_count)),
        MoveToNextLine(2),
        Print(label),
        MoveToNextLine(2),
        Print(bar),
        MoveToNextLine(1),
        Print(format!(
            "Elapsed: {}  |  Remaining: {}",
            seconds_to_hr_short(Seconds::new(elapsed_secs)),
            seconds_to_hr_short(Seconds::new(remaining_secs)),
        )),
        MoveToNextLine(2),
        Print("[s] skip | [Esc] stop | [r] report"),
    )
    .unwrap();
}

fn render_break_done(out: &mut &Stdout, state: &PomodoroModeState) {
    let cycle_pos = (state.total_pomodoros % state.pomos_before_long) + 1;

    queue!(
        out,
        Print(format!("Track: {}", state.track_name)),
        MoveToNextLine(1),
        Print(format!("Pomodoros completed: {}", state.pomodoro_count)),
        MoveToNextLine(2),
        Print("Break over! Ready for the next work phase."),
        MoveToNextLine(1),
        Print(format!("Next: Pomodoro {}/{}", cycle_pos, state.pomos_before_long)),
        MoveToNextLine(2),
        Print("[Enter] start work | [Esc] stop | [r] report"),
    )
    .unwrap();
}

fn render_report(out: &mut &Stdout, state: &PomodoroModeState) {
    queue!(
        out,
        Print(format!("Pomodoro Report: {}", state.track_name)),
        MoveToNextLine(2),
    )
    .unwrap();

    if state.session_entries.is_empty() {
        queue!(out, Print("No entries yet."), MoveToNextLine(1)).unwrap();
    } else {
        let total = state.session_entries.len();
        let total_pages = (total + REPORT_PAGE_SIZE - 1) / REPORT_PAGE_SIZE;
        let start = state.report_page * REPORT_PAGE_SIZE;
        let end = (start + REPORT_PAGE_SIZE).min(total);

        let page_entries: Vec<TimeEntry> = state.session_entries[start..end].to_vec();
        let lines = print_time_entry_table(&page_entries);
        for line in &lines {
            queue!(out, Print(line), MoveToNextLine(1)).unwrap();
        }

        let total_secs: u32 = state.session_entries.iter().map(|e| e.minutes).sum();
        queue!(
            out,
            MoveToNextLine(1),
            Print(format!(
                "Total focus time: {} ({} pomodoros)",
                seconds_to_hr_short(Seconds::new(total_secs as i64)),
                state.pomodoro_count,
            )),
            MoveToNextLine(1),
            Print(format!("Page {}/{}", state.report_page + 1, total_pages)),
        )
        .unwrap();
    }

    queue!(
        out,
        MoveToNextLine(2),
        Print("[n] next page | [p] prev page | [Esc] back"),
    )
    .unwrap();
}
