use std::sync::Mutex;

use tauri::State;

use crate::app_data::AppData;

#[tauri::command]
pub async fn get_username(data: State<'_, Mutex<AppData>>) -> Result<Option<String>, String> {
    let data = data.lock().unwrap();

    Ok(data.data_store.get().expect("No data store??").get_username().clone())
}