use crate::data::Seconds;
use crate::ui::format::seconds_to_hr_short;
use crate::TimeEntry;
use crate::Timer;
use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

pub fn print_tracks(tracks: &Vec<String>) {
    if tracks.len() != 0 {
        println!("Tracks: {:?}", tracks);
    } else {
        println!("No tracks, yet")
    }
}

pub fn print_time_entry(entry: &TimeEntry) -> String {
    let dur_str = seconds_to_hr_short(Seconds::new(entry.minutes as i64));
    format!(
        "{:<18} | {:<13} | {:<11} | {}",
        entry.track, entry.date, dur_str, entry.message
    )
}

pub fn print_time_entry_table(entries: &Vec<TimeEntry>) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    lines.push(format!(
        "{:<18} | {:<13} | {:<11} | Message",
        "Track", "Date", "Duration"
    ));
    lines.extend(entries.iter().map(|entry| print_time_entry(entry)));
    lines
}

pub fn print_timer(
    entry: &Timer,
    time: DateTime<Local>,
    index: usize,
    is_selected: bool,
) -> String {
    let start = Local.timestamp(entry.start, 0);
    let start_str = format!(
        "{y}-{m:02}-{d:02} {h:02}:{min:02}:{s:02}",
        y = start.year(),
        m = start.month(),
        d = start.day(),
        h = start.hour(),
        min = start.minute(),
        s = start.second()
    );
    let diff = time.timestamp() - start.timestamp();
    let dur_str = seconds_to_hr_short(Seconds::new(diff));
    format!(
        "{} #{} | {:<13} | {:<14} | {:<19} | {}",
        if is_selected { ">" } else { " " },
        index,
        entry.track,
        dur_str,
        start_str,
        entry.message
    )
}

pub fn print_timer_table(
    entries: &Vec<Timer>,
    time: DateTime<Local>,
    selected_index: usize,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    lines.push(format!(
        "No. | {:<13} | {:<14} | {:<19} | Message",
        "Track", "Duration", "Start"
    ));
    lines.extend(
        entries
            .iter()
            .enumerate()
            .map(|(index, entry)| print_timer(entry, time, index, index == selected_index)),
    );
    lines
}

pub fn print_selected_track(track_name: &str) {
    println!("Selected Track: {}", track_name);
}

pub fn print_track_added(entry: &TimeEntry) {
    println!(
        "Added: {} \"{}\" {} Minutes",
        entry.track, entry.message, entry.minutes
    );
}
