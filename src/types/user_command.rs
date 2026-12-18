use crate::models::TimeEntry;
use crate::types::Mode;

pub enum UserCommand {
    ChangeMode(Mode),
    StartTimer(String, String),
    StopTimer(usize),
    AddTimeEntry(TimeEntry),
    SearchEntries(String),
    StartCheckIn(String, String, u32),
    CheckInSubmit(String, String, String),
    StopCheckIn,
    ViewCheckInReport,
    ExportCheckInCsv,
    StartPomodoro(String, u32, u32, u32, u32),
    PomodoroNote(String),
    SkipBreak,
    StopPomodoro,
}
