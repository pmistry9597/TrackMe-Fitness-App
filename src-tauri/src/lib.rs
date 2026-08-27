mod commands;
mod app_data;
mod data;
mod util;
mod init;
mod sync;
mod backend_sync;

use std::{sync::Mutex};

use commands::*;
use app_data::AppData;
use tauri::{ Manager };

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            app.manage(Mutex::new(AppData::uninitialized()));
            
            tauri::async_runtime::spawn(init::initialize_app(app.handle().clone()));

            Ok(())
        })
        .invoke_handler(generate_tauri_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}