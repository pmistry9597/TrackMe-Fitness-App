use std::sync::Mutex;

use tauri::State;

use crate::app_data::{AppData, LoadedState};

#[tauri::command]
pub async fn is_app_loaded(data: State<'_, Mutex<AppData>>) -> Result<bool, String> {
    let data = data.lock().unwrap();

    // May change to give more nuanced data, like Starting vs Loading vs Login vs Normal app readiness

    let is_loaded = *data.loaded_rx.borrow() == LoadedState::Ready;

    Ok(is_loaded)
}