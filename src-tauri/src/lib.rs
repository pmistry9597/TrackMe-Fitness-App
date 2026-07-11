mod commands;
mod app_data;
mod data;
mod util;

use std::sync::Mutex;

use commands::*;
use app_data::AppData;
use tauri::{Manager};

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
                get_all_lift_infos_for_session, 
                add_set,
                update_set,

                add_lift,
                remove_lift,

                update_distance,
                
                get_all_session_ids,
                get_session_ui_info,
                add_session,
                remove_session,
                set_active_session,
                get_active_session,
                set_session_time,

                get_calendar_session_id,
                set_calendar_session_id,
                generate_session_event_info,
                
                pull_menu_from_key,

                get_dash_ui_info,

                get_lift_trend_info,
                get_lift_instance_before_time,
                get_lift_instance_after_time,
            ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
