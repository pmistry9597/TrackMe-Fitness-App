use std::sync::Mutex;
use chrono::{Datelike, Local};
use serde::Serialize;
use tauri::{State};

use crate::{app_data::AppData, data::{IterateOverRangeOnSource, ResolveIdOnSource, SessionDateTime, SessionType}, util::compute::week::{begin_week_datetime_from, end_week_datetime_from, week_day_iterator}};

#[tauri::command]
pub async fn get_dash_ui_info(data: State<'_, Mutex<AppData>>) -> Result<DashUIInfo, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    let now = chrono::Local::now().to_utc();
    let week_start = SessionDateTime(begin_week_datetime_from(&now));
    let week_end = SessionDateTime(end_week_datetime_from(&now));

    // println!("week bounds: {:?} {:?}", week_start, week_end);

    let sessions_this_week: Vec<_> = (week_start..week_end).iterate_over(data_store).expect("Cannot iterate over week??")
            .map(|(_datetime, session_id)| session_id.resolve(data_store).unwrap())
            .collect();

    let (runs_per_week_day, lifts_per_week_day): (Vec<_>, Vec<_>) = week_day_iterator()
        .map(|week_day| {
            sessions_this_week.iter().fold((0, 0), 
                |(mut run_count, mut lift_count), session| {
                    if let Some(start_time) = session.duration.start {
                        let local_start_time = start_time.with_timezone(&Local);
                        if local_start_time.date_naive().weekday() == week_day {
                            match session.session_type {
                                SessionType::Run { run_id: _ } => run_count += 1,
                                SessionType::Lift { lift_info_ids: _ } => lift_count += 1,
                            };
                        }
                    }
                    (run_count, lift_count)
                })
        })
        .unzip();
    let runs_per_week_day: [i32; 7] = runs_per_week_day.try_into().unwrap();
    let lifts_per_week_day: [i32; 7] = lifts_per_week_day.try_into().unwrap();

    let resting_days = runs_per_week_day.clone().into_iter()
        .zip(lifts_per_week_day.clone())
        .filter(|(runs_on_day, lifts_on_day)| *runs_on_day == 0 && *lifts_on_day == 0)
        .count()
        .try_into().unwrap();
    let exercise_days = 7 - resting_days;

    let run_count = runs_per_week_day.iter().sum();
    let lift_count = lifts_per_week_day.iter().sum();
    Ok(DashUIInfo { 
        run_count, 
        lift_count, 

        runs_per_week_day, 
        lifts_per_week_day,

        exercise_days,
        resting_days,
    })
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DashUIInfo {
    run_count: i32,
    lift_count: i32,

    runs_per_week_day: [i32; 7],
    lifts_per_week_day: [i32; 7],

    exercise_days: i32,
    resting_days: i32,
}