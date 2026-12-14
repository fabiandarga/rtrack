use crate::modes::display_mode::DisplayModeState;
use crate::modes::start_timer_mode::{StartTimerModeState, TimerModePhase};
use crate::types::Mode;

pub struct AppState {
    pub mode: Mode,
    pub timer_mode: StartTimerModeState,
    pub display_mode: DisplayModeState,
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
        }
    }
}
