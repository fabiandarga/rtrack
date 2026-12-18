use std::path::PathBuf;

use crate::Timer;
use crate::store::kv;

pub type TimerStore = kv::Store;

pub fn build_timer_store(data_path: PathBuf) -> Result<TimerStore, Box<dyn std::error::Error>> {
    let db_path = data_path.join("db");
    kv::Store::open(&db_path, "timers")
}

pub fn create_timer(
    store: &TimerStore,
    track: String,
    message: String,
) -> Result<Timer, Box<dyn std::error::Error>> {
    let id = uuid::Uuid::new_v4().to_string();
    let start = chrono::Local::now().timestamp();
    let timer = Timer::new(id.clone(), track, message, start);
    add_timer(store, &timer)?;
    Ok(timer)
}

pub fn add_timer(store: &TimerStore, entry: &Timer) -> Result<(), Box<dyn std::error::Error>> {
    store.create(entry)?;
    Ok(())
}

pub fn get_all_timer_entries(
    store: &TimerStore,
) -> Result<Vec<kv::Document<Timer>>, Box<dyn std::error::Error>> {
    store.all::<Timer>()
}

pub fn get_timer_count(store: &TimerStore) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(store.count())
}

pub fn delete_timer(store: &TimerStore, id: u64) -> Result<(), Box<dyn std::error::Error>> {
    store.delete(id)?;
    Ok(())
}
