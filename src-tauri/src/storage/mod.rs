mod cache;
mod migrations;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

use cache::{CachedMessage, CacheDatabase};

#[derive(Default)]
pub struct CacheStore(Mutex<Option<CacheDatabase>>);

fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory.join("record.sqlite3"))
}

pub fn initialize_storage(app: &tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<CacheStore>();
    let database = CacheDatabase::open(database_path(app)?)?;
    *state.0.lock().map_err(|error| error.to_string())? = Some(database);
    Ok(())
}

#[tauri::command]
pub fn init_storage(app: tauri::AppHandle, state: tauri::State<'_, CacheStore>) -> Result<(), String> {
    let database = CacheDatabase::open(database_path(&app)?)?;
    *state.0.lock().map_err(|error| error.to_string())? = Some(database);
    Ok(())
}

#[tauri::command]
pub fn cache_message(message: CachedMessage, state: tauri::State<'_, CacheStore>) -> Result<(), String> {
    let guard = state.0.lock().map_err(|error| error.to_string())?;
    guard.as_ref().ok_or_else(|| "Storage is not initialized".to_string())?.put_message(&message)
}

#[tauri::command]
pub fn cached_messages(channel_id: String, state: tauri::State<'_, CacheStore>) -> Result<Vec<CachedMessage>, String> {
    let guard = state.0.lock().map_err(|error| error.to_string())?;
    guard.as_ref().ok_or_else(|| "Storage is not initialized".to_string())?.messages(&channel_id)
}

#[tauri::command]
pub fn clear_cache(state: tauri::State<'_, CacheStore>) -> Result<(), String> {
    let guard = state.0.lock().map_err(|error| error.to_string())?;
    guard.as_ref().ok_or_else(|| "Storage is not initialized".to_string())?.clear()
}
