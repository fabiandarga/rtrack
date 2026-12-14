use crate::types::Mode;

pub enum UserCommand {
    ChangeMode(Mode),
    StartTimer(String, String),
    StopTimer(usize),
    PauseTimer(usize),
}
