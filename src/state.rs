use crate::modes::start_timer_mode::StartTimerModeState;
use crate::types::Mode;

pub struct AppState {
    pub mode: Mode,
    pub timer_mode: StartTimerModeState,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            mode: Mode::Display,
            timer_mode: StartTimerModeState {
                track_name: String::new(),
            },
        }
    }
}
