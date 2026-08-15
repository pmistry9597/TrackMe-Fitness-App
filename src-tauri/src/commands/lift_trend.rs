use std::sync::Mutex;

use chrono::{DateTime, TimeDelta, Utc};
use tauri::State;

use crate::{app_data::AppData, commands::check_session_by_datetime_matches_lift_type, data::{IterateOverRangeOnSource, LiftIsWeighted, LiftSetUnWeighted, LiftSetWeighted, LiftSets, LiftTypeId, ResolveIdOnSource, SessionDateTime, lift_chart::LiftChartInfo}};

#[tauri::command]
pub async fn get_chart_data(lift_type_id: LiftTypeId, data: State<'_, Mutex<AppData>>) -> Result<LiftChartInfo, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    let delta = TimeDelta::days(30 * 6);
    let now: DateTime<Utc> = chrono::Local::now().into();
    
    let past_point = now - delta;
    let (reps_avgs, weight_lb_maxs): (Vec<_>, Vec<_>) = 
        SessionDateTime::from_range(past_point..now)
            .iterate_over(data_store).expect("Cannot produce an iterator over previous sessions??")
            .filter_map(|(session_datetime, session_id)| {
                check_session_by_datetime_matches_lift_type(&lift_type_id, session_datetime, session_id, data_store)
            })
            .map(|(_session_datetime, exercise_id)| {
                let sets = &exercise_id.resolve(data_store).expect("Exercise id should be valid here")
                    .sets;
                let (reps_avg, weight_lb_max) = match sets {
                    LiftSets::Weighted(sets) => {
                        let (reps_vec, weight_vec): (Vec<_>, Vec<_>) = sets.iter().map(|LiftSetWeighted{reps, weight_lb}| {
                            (*reps, *weight_lb)
                        })
                        .unzip();
                        let reps_avg = if reps_vec.is_empty() { 0.0 } else { reps_vec.iter().sum::<i32>() as f64 / reps_vec.len() as f64 };
                        let weight_lb_max = if weight_vec.is_empty() { 0.0 } else { *weight_vec.iter().max().expect("cannot find a max?") as f64 };
                        (reps_avg, Some(weight_lb_max))
                    },
                    LiftSets::UnWeighted(sets) => {
                        let reps_vec: Vec<_> = sets.iter().map(|LiftSetUnWeighted{reps}| *reps).collect();
                        let reps_avg = if reps_vec.is_empty() { 0.0 } else { reps_vec.iter().sum::<i32>() as f64 / reps_vec.len() as f64 };
                        (reps_avg, None)
                    }
                };
                (reps_avg, weight_lb_max)
            })
            .unzip();
    let session_datetimes: Vec<_> = 
        SessionDateTime::from_range(past_point..now)
            .iterate_over(data_store).expect("Cannot produce an iterator over previous sessions??")
            .map(|(SessionDateTime(datetime), _session_id)| *datetime)
            .collect();

    // let x_data = session_date
    let is_weighted = &lift_type_id.resolve(data_store).expect("Cannot resolve lift type at this point??")
            .is_weighted;
    let is_weighted = matches!(*is_weighted, LiftIsWeighted::Weighted);

    let weight_data = if is_weighted { 
        Some(weight_lb_maxs.iter().map(|weight_lb| weight_lb.unwrap()).collect()) 
    } else { None };

    let earliest = session_datetimes.iter().min();
    let min_rfc3339 = if let Some(earliest_time) = earliest {
        if *earliest_time > past_point { *earliest_time } else { past_point }
    } else { past_point };
    let latest = session_datetimes.iter().max();
    let max_rfc3339 = if let Some(latest_time) = latest {
        if *latest_time < now { *latest_time } else { now }
    } else { now };

    Ok(LiftChartInfo { 
        x_data: session_datetimes.iter().map(|datetime| datetime.to_rfc3339()).collect(), 
        reps_data: reps_avgs, 
        weight_data,

        min_rfc3339: min_rfc3339.to_rfc3339(),
        max_rfc3339: max_rfc3339.to_rfc3339(),
    })
}