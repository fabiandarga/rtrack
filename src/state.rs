use crate::modes::add_mode::{AddModeState, AddPhase};
use crate::modes::checkin_mode::CheckInModeState;
use crate::modes::display_mode::DisplayModeState;
use crate::modes::list_mode::ListModeState;
use crate::modes::pomodoro_mode::PomodoroModeState;
use crate::modes::search_mode::{SearchModeState, SearchPhase};
use crate::modes::start_timer_mode::{StartTimerModeState, TimerModePhase};
use crate::types::Mode;

pub struct AppState {
    pub mode: Mode,
    pub timer_mode: StartTimerModeState,
    pub display_mode: DisplayModeState,
    pub list_mode: ListModeState,
    pub search_mode: SearchModeState,
    pub add_mode: AddModeState,
    pub checkin_mode: CheckInModeState,
    pub pomodoro_mode: PomodoroModeState,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            mode: Mode::Display,
            display_mode: DisplayModeState { selected_index: 0 },
            timer_mode: StartTimerModeState {
                phase: TimerModePhase::SelectTrack,
                available_tracks: vec![],
                selected_index: 0,
                track_name: String::new(),
                message: String::new(),
            },
            list_mode: ListModeState {
                entries: vec![],
                page: 0,
                selected_index: 0,
            },
            search_mode: SearchModeState {
                phase: SearchPhase::EnterQuery,
                query: String::new(),
                results: vec![],
                page: 0,
                selected_index: 0,
            },
            add_mode: AddModeState {
                phase: AddPhase::SelectTrack,
                available_tracks: vec![],
                selected_index: 0,
                track_name: String::new(),
                duration_input: String::new(),
                message: String::new(),
            },
            checkin_mode: CheckInModeState::new(),
            pomodoro_mode: PomodoroModeState::new(),
        }
    }
}
