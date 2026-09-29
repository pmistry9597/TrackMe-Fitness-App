use std::sync::Mutex;

use tauri::State;

use crate::app_data::AppData;

#[tauri::command]
pub async fn try_login(username: String, password: String, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    Err(format!("Bruh what happened to my login??? {username} {password}"))
}