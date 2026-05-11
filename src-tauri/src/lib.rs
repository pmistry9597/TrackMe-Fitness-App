mod commands;
mod app_data;

use std::sync::Mutex;

use commands::*;
use app_data::AppData;
use tauri::Manager;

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
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
                my_first_command, 
                get_all_lift_infos, 
                add_set,
                update_set,
            ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
