use super::*;

pub fn generate_tauri_handler() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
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
                set_session_notes,

                get_calendar_session_id,
                set_calendar_session_id,
                generate_session_event_info,
                get_calendar_review,
                
                pull_menu_from_key,

                get_dash_ui_info,

                get_lift_trend_info,
                get_lift_instance_before_time,
                get_lift_instance_after_time,
                get_chart_data,

                is_app_loaded,

                get_username,
                try_login,
                signout,
            ]
}