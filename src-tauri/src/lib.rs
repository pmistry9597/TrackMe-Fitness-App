mod commands;
mod app_data;
mod data;
mod util;
mod init;
mod sync;
mod backend_sync;
mod sync_worker;

use std::{sync::Mutex};

use commands::*;
use app_data::AppData;
use tauri::{ Manager };
use tokio::sync::watch;

use crate::{app_data::LoadedState, sync_worker::guarding::{SyncCycleCompleted, SyncGuard, TriggerSyncCycle}};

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

            app.manage(SyncGuard(tokio::sync::Mutex::new(())));
            app.manage(SyncCycleCompleted(tokio::sync::Notify::new()));
            app.manage(TriggerSyncCycle(tokio::sync::Notify::new()));

            let (loaded_tx, loaded_rx) = watch::channel(LoadedState::Starting);
            app.manage(Mutex::new(AppData::uninitialized(loaded_tx.clone(), loaded_rx.clone())));
            
            // Initialization procedures
            tauri::async_runtime::spawn(init::initialize_app(app.handle().clone(), loaded_tx));
            // Intermittent worker - currently solely for syncing with backend
            tauri::async_runtime::spawn(sync_worker::run(app.handle().clone(), loaded_rx));

            Ok(())
        })
        .invoke_handler(generate_tauri_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}