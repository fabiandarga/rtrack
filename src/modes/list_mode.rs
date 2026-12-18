use crossterm::{cursor::MoveToNextLine, event::{KeyCode, KeyEvent}, queue, style::Print};
use std::io::Stdout;

use crate::{
    models::TimeEntry,
    types::{Mode, UserCommand},
    ui::entry_list::{render_entry_list, PAGE_SIZE},
};

pub struct ListModeState {
    pub entries: Vec<TimeEntry>,
    pub page: usize,
    pub selected_index: usize,
}

impl ListModeState {
    pub fn reset(&mut self, entries: Vec<TimeEntry>) {
        self.entries = entries;
        self.page = 0;
        self.selected_index = 0;
    }
}

pub fn handle_input(event: KeyEvent, state: &mut ListModeState) -> Option<UserCommand> {
    let total = state.entries.len();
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
            return Some(UserCommand::ChangeMode(Mode::Display));
        }
        _ => {}
    }
    None
}

pub fn render(out: &Stdout, state: &ListModeState) {
    let mut out_ref = out;
    queue!(
        out_ref,
        Print("=== List Entries ==="),
        MoveToNextLine(2),
    )
    .unwrap();

    render_entry_list(out, &state.entries, state.page, state.selected_index);
}
