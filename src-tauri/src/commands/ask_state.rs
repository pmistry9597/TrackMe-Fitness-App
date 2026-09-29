use std::sync::Mutex;

use tauri::State;

use crate::app_data::{AppData, LoadedState};

#[tauri::command]
pub async fn is_app_loaded(data: State<'_, Mutex<AppData>>) -> Result<LoadedState, String> {
    let data = data.lock().unwrap();

    let loaded_state = data.loaded_rx.borrow().clone();

    Ok(loaded_state)
}