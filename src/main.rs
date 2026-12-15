#[macro_use]
extern crate serde;
extern crate chrono;
use std::error::Error;
use std::fmt::{self, Display, Formatter};

use crate::main_loop::start_loop;
use crate::models::{TimeEntry, Timer};
use store::path_utils::{ensure_config_dir_exists, get_data_dir, get_timer_data_dir};
use store::time_entries::build_time_entry_store;
use store::timers::build_timer_store;

mod data;
mod main_loop;
mod models;
mod modes;
mod state;
mod store;
mod types;
mod ui;

#[derive(Debug)]
struct LoadError;

impl Display for LoadError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Could not load program data")
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ensure_config_dir_exists()?;

    let data_path = get_data_dir();
    let time_entries = build_time_entry_store(data_path);

    let timer_data_path = get_timer_data_dir();
    let timers = build_timer_store(timer_data_path);

    match (timers, time_entries) {
        (Ok(t), Ok(te)) => start_loop(t, te)?,
        _ => return Err(Box::new(LoadError)),
    }

    Ok(())
}
