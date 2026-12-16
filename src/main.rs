#[macro_use]
extern crate serde;
extern crate chrono;
use std::error::Error;
use std::fmt::{self, Display, Formatter};

use chrono::Local;
use clap::{Parser, Subcommand};

use crate::main_loop::start_loop;
use crate::models::{TimeEntry, Timer};
use store::path_utils::{ensure_config_dir_exists, get_data_dir, get_timer_data_dir};
use store::time_entries::{add_time_entry, build_time_entry_store, get_last_n_time_entries};
use store::timers::build_timer_store;
use store::tracks;
use ui::display::print_time_entry_table;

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

#[derive(Parser)]
#[command(name = "rtrack", about = "A time tracking tool")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a time entry
    Add {
        /// Track name
        track: String,
        /// Duration in minutes
        minutes: u32,
        /// Description of work done
        message: String,
    },
    /// List recent time entries
    List {
        /// Number of entries to show
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ensure_config_dir_exists()?;

    let cli = Cli::parse();

    let data_path = get_data_dir();
    let time_entries = build_time_entry_store(data_path);

    let timer_data_path = get_timer_data_dir();
    let timers = build_timer_store(timer_data_path);

    match cli.command {
        Some(Commands::Add { track, minutes, message }) => {
            let te_store = time_entries.map_err(|_| Box::new(LoadError))?;
            let seconds = minutes * 60;
            let entry = TimeEntry::from_date(track.clone(), seconds, message, Local::now());
            add_time_entry(&te_store, &entry)?;
            let _ = tracks::add_track(&track);
            println!("Added time entry: {} - {} minutes", track, minutes);
        }
        Some(Commands::List { limit }) => {
            let te_store = time_entries.map_err(|_| Box::new(LoadError))?;
            let entries = get_last_n_time_entries(&te_store, limit)?;
            let lines = print_time_entry_table(&entries);
            for line in lines {
                println!("{}", line);
            }
        }
        None => {
            match (timers, time_entries) {
                (Ok(t), Ok(te)) => start_loop(t, te)?,
                _ => return Err(Box::new(LoadError)),
            }
        }
    }

    Ok(())
}
