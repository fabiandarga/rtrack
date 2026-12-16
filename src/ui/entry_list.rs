use crossterm::{cursor::MoveToNextLine, queue, style::Print};
use std::io::Stdout;

use crate::models::TimeEntry;
use crate::ui::display::print_time_entry_table;

pub const PAGE_SIZE: usize = 20;

pub fn render_entry_list(
    out: &Stdout,
    entries: &[TimeEntry],
    page: usize,
    selected_index: usize,
) {
    let total = entries.len();
    let total_pages = if total == 0 { 1 } else { (total + PAGE_SIZE - 1) / PAGE_SIZE };
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total);

    if start >= total {
        let mut out = out;
        queue!(out, Print("No entries to display."), MoveToNextLine(1)).unwrap();
    } else {
        let page_entries: Vec<TimeEntry> = entries[start..end].to_vec();
        let lines = print_time_entry_table(&page_entries);

        let mut out = out;
        for (i, line) in lines.iter().enumerate() {
            if i == 0 {
                // Header line - add spacing for selection marker
                queue!(out, Print(format!("  {}", line)), MoveToNextLine(1)).unwrap();
            } else {
                let entry_index = start + i - 1; // -1 for header
                let marker = if entry_index == selected_index { "> " } else { "  " };
                queue!(out, Print(format!("{}{}", marker, line)), MoveToNextLine(1)).unwrap();
            }
        }
    }

    let mut out = out;
    queue!(
        out,
        MoveToNextLine(1),
        Print(format!("Page {}/{}", page + 1, total_pages)),
        MoveToNextLine(1),
        Print("[n] next | [p] prev | [Esc] back"),
    )
    .unwrap();
}
