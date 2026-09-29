use std::sync::Mutex;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{app_data::AppData, data::{IterateOverRangeOnSource, ResolveIdOnSource, SessionDateTime, SessionType}, util::compute::{day::{begin_day_datetime_from, end_day_datetime_from}, month::{begin_month_datetime_from, end_month_datetime_from}, week::{begin_week_datetime_from, end_week_datetime_from}}};

#[tauri::command]
pub async fn get_calendar_review(calendar_view: CalendarView, selected_date_3339: String, data: State<'_, Mutex<AppData>>) -> Result<CalendarReviewInfo, String> {
    let data = data.lock().unwrap();

    let selected_date: DateTime<Utc> = DateTime::parse_from_rfc3339(&selected_date_3339)
        .or::<String>(Err("Could not parse given selected date rfc3339".into())) ?
        .into();

    let (period_start, period_end) = match calendar_view {
        CalendarView::Month => {
            let month_start = SessionDateTime(begin_month_datetime_from(&selected_date));
            let month_end = SessionDateTime(end_month_datetime_from(&selected_date));
            (month_start, month_end)
        },
        CalendarView::Week => {
            let week_start = SessionDateTime(begin_week_datetime_from(&selected_date));
            let week_end = SessionDateTime(end_week_datetime_from(&selected_date));
            (week_start, week_end)
        },
        CalendarView::Day => {
            
            let day_start = SessionDateTime(begin_day_datetime_from(&selected_date));
            let day_end = SessionDateTime(end_day_datetime_from(&selected_date));
            (day_start, day_end)
        },
    };

    let init_info = CalendarReviewInfo {
        run_distance: 0.0,
        run_sessions: 0,

        total_lifts: 0,
        lift_sessions: 0,
    };

    let data_store = data.data_store.get().expect("Store should be initialized");

    let review_info = (period_start..period_end)
        .iterate_over(data_store)
        .expect("Can not iterate over range??")
        .fold(init_info, |mut acc, (_session_datetime, session_id)| {
            let session = session_id.resolve(data_store).expect("session id should be valid");
            
            match &session.session_type {
                SessionType::Run { run_id } => {
                    let distance = run_id.map(|id| id.resolve(data_store).expect("Cannot resolve id??").distance).flatten();
                    acc.run_distance += distance.unwrap_or(0.0);
                    acc.run_sessions += 1;
                },
                SessionType::Lift { lift_info_ids } => {
                    acc.total_lifts += lift_info_ids.len() as i32;
                    acc.lift_sessions += 1;
                },
            }

            acc
        });
    
    Ok(review_info)
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CalendarReviewInfo {
    run_distance: f64,
    run_sessions: i32,

    total_lifts: i32,
    lift_sessions: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum CalendarView {
    #[serde(rename_all = "camelCase")]
    Month,
    #[serde(rename_all = "camelCase")]
    Week,
    #[serde(rename_all = "camelCase")]
    Day,
}