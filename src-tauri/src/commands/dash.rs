use std::sync::Mutex;
use serde::Serialize;
use tauri::{State};

use crate::{app_data::AppData, data::{IterateOverRangeOnSource, ResolveIdOnSource, SessionDateTime, SessionType}, util::{begin_week_datetime_from, end_week_datetime_from}};

#[tauri::command]
pub async fn get_dash_ui_info(data: State<'_, Mutex<AppData>>) -> Result<DashUIInfo, String> {
    let data = data.lock().unwrap();

    let now = chrono::Local::now().to_utc();
    let week_start = SessionDateTime(begin_week_datetime_from(&now));
    let week_end = SessionDateTime(end_week_datetime_from(&now));

    let sessions_this_week = (week_start..week_end).iterate_over(&data.data_store).expect("Cannot iterate over week??")
            .map(|(_datetime, session_id)| session_id.resolve(&data.data_store).unwrap());

    let init_dash_info = DashUIInfo { run_count: 0, lift_count: 0 };

    let dash_ui_info: DashUIInfo = sessions_this_week.fold(init_dash_info, 
        |mut dash_ui_info, session| {
            match session.session_type {
                SessionType::Run { distance: _ } => dash_ui_info.run_count += 1,
                SessionType::Lift { lift_info_ids: _ } => dash_ui_info.lift_count += 1,
            };
            dash_ui_info
        });
    Ok(dash_ui_info)
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DashUIInfo {
    run_count: i32,
    lift_count: i32,
}