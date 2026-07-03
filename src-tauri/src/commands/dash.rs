use std::sync::Mutex;
use serde::Serialize;
use tauri::{State};

use crate::app_data::AppData;

#[tauri::command]
pub async fn get_dash_info(data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    Ok(())
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DashUIInfo {
    run_count: i32,
    lift_count: i32,
}