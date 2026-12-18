use crossterm::{cursor::MoveToNextLine, event::{KeyCode, KeyEvent}, queue, style::Print};
use std::io::Stdout;

use crate::{
    models::TimeEntry,
    types::{Mode, UserCommand},
    ui::entry_list::{render_entry_list, PAGE_SIZE},
};

#[derive(PartialEq)]
pub enum SearchPhase {
    EnterQuery,
    ViewResults,
}

pub struct SearchModeState {
    pub phase: SearchPhase,
    pub query: String,
    pub results: Vec<TimeEntry>,
    pub page: usize,
    pub selected_index: usize,
}

pub fn handle_input(event: KeyEvent, state: &mut SearchModeState) -> Option<UserCommand> {
    match state.phase {
        SearchPhase::EnterQuery => handle_enter_query(event, state),
        SearchPhase::ViewResults => handle_view_results(event, state),
    }
}

fn handle_enter_query(event: KeyEvent, state: &mut SearchModeState) -> Option<UserCommand> {
    match event.code {
        KeyCode::Enter => {
            if !state.query.is_empty() {
                return Some(UserCommand::SearchEntries(state.query.clone()));
            }
        }
        KeyCode::Char(c) => {
            state.query.push(c);
        }
        KeyCode::Backspace => {
            state.query.pop();
        }
        KeyCode::Esc => {
            return Some(UserCommand::ChangeMode(Mode::Display));
        }
        _ => {}
    }
    None
}

fn handle_view_results(event: KeyEvent, state: &mut SearchModeState) -> Option<UserCommand> {
    let total = state.results.len();
    let page_start = state.page * PAGE_SIZE;
    let page_end = (page_start + PAGE_SIZE).min(total);
    let page_count = if page_end > page_start { page_end - page_start } else { 0 };

    match event.code {
        KeyCode::Up => {
            if page_count > 0 {
                if state.selected_index <= page_start {
                    state.selected_index = page_end - 1;
                } else {
                    state.selected_index -= 1;
                }
            }
        }
        KeyCode::Down => {
            if page_count > 0 {
                if state.selected_index >= page_end - 1 {
                    state.selected_index = page_start;
                } else {
                    state.selected_index += 1;
                }
            }
        }
        KeyCode::Char('n') => {
            let total_pages = if total == 0 { 1 } else { (total + PAGE_SIZE - 1) / PAGE_SIZE };
            if state.page + 1 < total_pages {
                state.page += 1;
                state.selected_index = state.page * PAGE_SIZE;
            }
        }
        KeyCode::Char('p') => {
            if state.page > 0 {
                state.page -= 1;
                state.selected_index = state.page * PAGE_SIZE;
            }
        }
        KeyCode::Esc => {
            state.phase = SearchPhase::EnterQuery;
            state.results.clear();
            state.page = 0;
            state.selected_index = 0;
        }
        _ => {}
    }
    None
}

pub fn render(out: &Stdout, state: &SearchModeState) {
    match state.phase {
        SearchPhase::EnterQuery => render_enter_query(out, &state.query),
        SearchPhase::ViewResults => render_view_results(out, &state.query, state),
    }
}

fn render_enter_query(out: &Stdout, query: &str) {
    let mut out = out;
    queue!(
        out,
        Print("=== Search Entries ==="),
        MoveToNextLine(2),
        Print("Enter search query (tantivy syntax):"),
        MoveToNextLine(2),
        Print(format!("> {}", query)),
    )
    .unwrap();
}

fn render_view_results(out: &Stdout, query: &str, state: &SearchModeState) {
    let mut out_ref = out;
    queue!(
        out_ref,
        Print(format!("=== Results for \"{}\" ({} found) ===", query, state.results.len())),
        MoveToNextLine(2),
    )
    .unwrap();

    render_entry_list(out, &state.results, state.page, state.selected_index);
}
