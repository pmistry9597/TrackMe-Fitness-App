mod sql_load;

use std::{sync::Mutex, time::Duration};

use tokio::time::sleep;
use tauri::{ State, AppHandle, Emitter, Manager };

use crate::app_data::AppData;

pub async fn initialize_app(app_handle: AppHandle) {
    let delayed = tokio::spawn(sleep(Duration::from_secs(2))); // We keep the loading screen on for a minimum amount of time

    let app_data: State<Mutex<AppData>> = app_handle.state();
    sql_load::local_sql_load(app_data).await.expect("Sql loading failed??");

    let _ = delayed.await;

    let app_data: State<Mutex<AppData>> = app_handle.state();
    let mut data = app_data.lock().unwrap();
    data.loaded = true;
    app_handle.emit("loaded_updated", data.loaded).expect("Could not emit loaded event??");
}