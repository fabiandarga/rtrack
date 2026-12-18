use std::path::PathBuf;

use crate::models::TimeEntry;
use crate::store::kv;

pub type TimeEntryStore = kv::Store;
pub type TimeEntriesResult = Result<Vec<TimeEntry>, Box<dyn std::error::Error>>;

pub fn build_time_entry_store(data_path: PathBuf) -> Result<TimeEntryStore, Box<dyn std::error::Error>> {
    let db_path = data_path.join("db");
    kv::Store::open(&db_path, "time_entries")
}

pub fn add_time_entry(store: &TimeEntryStore, entry: &TimeEntry) -> Result<(), Box<dyn std::error::Error>> {
    store.create(entry)?;
    Ok(())
}

pub fn get_all_time_entries(store: &TimeEntryStore) -> Result<Vec<TimeEntry>, Box<dyn std::error::Error>> {
    let docs = store.all::<TimeEntry>()?;
    let mut entries: Vec<TimeEntry> = docs.into_iter().map(|d| d.inner).collect();
    entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(entries)
}

pub fn get_last_n_time_entries(store: &TimeEntryStore, limit: usize) -> TimeEntriesResult {
   let entries = get_all_time_entries(store)?;
   let last_n = entries.into_iter().take(limit).collect();
   Ok(last_n)
}

pub fn search_time_entries(store: &TimeEntryStore, query: &str) -> Result<Vec<TimeEntry>, Box<dyn std::error::Error>> {
    let docs = store.all::<TimeEntry>()?;
    let mut results: Vec<TimeEntry> = docs
        .into_iter()
        .map(|d| d.inner)
        .filter(|e| e.matches(query))
        .collect();
    results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(results)
}
