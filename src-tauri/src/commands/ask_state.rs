use std::sync::Mutex;

use tauri::State;

use crate::app_data::AppData;

#[tauri::command]
pub async fn is_app_loaded(data: State<'_, Mutex<AppData>>) -> Result<bool, String> {
    let data = data.lock().unwrap();

    Ok(data.loaded)
}