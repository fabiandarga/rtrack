use std::path::PathBuf;

use crate::Timer;
use pallet::search::Results;
use pallet::Document;

pub type TimerStore = pallet::Store<Timer>;

pub fn build_timer_store(data_path: PathBuf) -> Result<TimerStore, Box<dyn std::error::Error>> {
    let timer_db_path = data_path.join("db");
    let timer_db = sled::open(timer_db_path)?;
    let store = pallet::Store::builder()
        .with_db(timer_db)
        .with_index_dir(data_path)
        .finish()?;
    Ok(store)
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
    let _ = store.create(entry)?;
    Ok(())
}

pub fn get_all_timer_entries(
    store: &TimerStore,
) -> Result<Vec<Document<Timer>>, Box<dyn std::error::Error>> {
    let result = store.search("*")?;
    Ok(map_results_to_timer_entries(result))
}

pub fn get_timer_by_id(
    store: &TimerStore,
    id: u64,
) -> Result<Option<Document<Timer>>, Box<dyn std::error::Error>> {
    let result = store.search(format!("id:\"{}\"", id).as_str())?;
    if let Some(hit) = result.hits.first() {
        Ok(Some(hit.doc.clone()))
    } else {
        Ok(None)
    }
}

pub fn get_timer_count(store: &TimerStore) -> Result<usize, Box<dyn std::error::Error>> {
    let result = store.all()?;
    Ok(result.len())
}

fn map_results_to_timer_entries(result: Results<Timer>) -> Vec<Document<Timer>> {
    result.hits.iter().map(|h| h.doc.clone()).collect()
}

pub fn delete_timer(store: &TimerStore, id: u64) -> Result<(), Box<dyn std::error::Error>> {
    store.delete(id)?;
    Ok(())
}
