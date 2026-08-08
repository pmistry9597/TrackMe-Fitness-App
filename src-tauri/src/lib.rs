mod commands;
mod app_data;
mod data;
mod util;

use std::{sync::Mutex, time::Duration};

use commands::*;
use app_data::AppData;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::time::sleep;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            app.manage(Mutex::new(AppData::dummy()));
            
            set_load_timer(app.handle().clone());

            Ok(())
        })
        .invoke_handler(generate_tauri_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn set_load_timer(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        sleep(Duration::from_secs(2)).await;

        let app_data: State<Mutex<AppData>> = app_handle.state();
        let mut data = app_data.lock().unwrap();
        data.loaded = true;
        
        app_handle.emit("loaded_updated", data.loaded).expect("Could not emit loaded event??");
    });
}
