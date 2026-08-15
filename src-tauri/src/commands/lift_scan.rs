use std::sync::Mutex;

use chrono::{DateTime, Utc};
use tauri::State;

use crate::{app_data::AppData, data::{DataStore, ExerciseId, IterateOverRangeOnSource, LiftSetUnWeighted, LiftSetWeighted, LiftSets, LiftTypeId, ResolveIdOnSource, SessionDateTime, SessionId, SessionType, lift_scan::{GenericLiftSetUI, LiftInstanceContent, LiftInstanceInfo, LiftTrendUIInfo}}};

#[tauri::command]
pub async fn get_lift_instance_before_time(lift_type_id: LiftTypeId, time_3339: String, data: State<'_, Mutex<AppData>>) -> Result<LiftInstanceInfo, String> {
    get_lift_instance_from_scanning_fn(last_exercise_id_with_type_id, lift_type_id, time_3339, data)
}

#[tauri::command]
pub async fn get_lift_instance_after_time(lift_type_id: LiftTypeId, time_3339: String, data: State<'_, Mutex<AppData>>) -> Result<LiftInstanceInfo, String> {
    get_lift_instance_from_scanning_fn(next_exercise_id_with_type_id, lift_type_id, time_3339, data)
}

type ScanningFn = fn(&SessionDateTime, &LiftTypeId, &DataStore) -> Option<(SessionDateTime, ExerciseId)>;
// type ScanningFn = impl Fn(&SessionDateTime, &LiftTypeId, &DataStore) -> Option<(SessionDateTime, ExerciseId)>;
fn get_lift_instance_from_scanning_fn(scanning_fn: ScanningFn, lift_type_id: LiftTypeId, time_3339: String, data: State<'_, Mutex<AppData>>) -> Result<LiftInstanceInfo, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    let time: DateTime<Utc> = DateTime::parse_from_rfc3339(&time_3339).or::<String>(Err("Could not parse given time".into())) ?.into();
    let time = SessionDateTime(time);
    let lift_instance = scanning_fn(&time, &lift_type_id, data_store);

    let instance_info = if let Some((session_datetime, exercise_id)) = lift_instance {
        let (weighted, lift_sets) = {
            let lift_sets = exercise_id.resolve(data_store).ok_or("Could not resolve exercise id") ?
                .sets.clone();
            match lift_sets {
                LiftSets::Weighted(sets) => {
                    (true, sets.into_iter()
                        .map(|LiftSetWeighted {reps, weight_lb}| GenericLiftSetUI { reps, weight_lb: Some(weight_lb) })
                        .collect())
                },
                LiftSets::UnWeighted(sets) => {
                    (false, sets.into_iter()
                        .map(|LiftSetUnWeighted {reps}| GenericLiftSetUI { reps, weight_lb: None })
                        .collect())
                },
            }
        };

        let has_prev = last_exercise_id_with_type_id(&session_datetime, &lift_type_id, data_store).is_some();
        let has_next = next_exercise_id_with_type_id(&session_datetime, &lift_type_id, data_store).is_some();
        LiftInstanceInfo {
            content: Some(LiftInstanceContent{
                lift_sets,
                weighted,
                session_datetime,
            }),
            has_prev,
            has_next,
        }
    } else { 
        let has_prev = last_exercise_id_with_type_id(&time, &lift_type_id, data_store).is_some();
        let has_next = next_exercise_id_with_type_id(&time, &lift_type_id, data_store).is_some();
        LiftInstanceInfo {
            content: None,
            has_prev,
            has_next,
        }
    };
    Ok(instance_info)
}

#[tauri::command]
pub async fn get_lift_trend_info(lift_type_id: LiftTypeId, data: State<'_, Mutex<AppData>>) -> Result<LiftTrendUIInfo, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    let name = lift_type_id.resolve(data_store).ok_or("Could not resolve with given lift type id") ?
        .name.clone();

    Ok(LiftTrendUIInfo {
        name,
    })
}

fn last_exercise_id_with_type_id(time: &SessionDateTime, lift_type_id: &LiftTypeId, store: &DataStore) -> Option<(SessionDateTime, ExerciseId)> {
    // store.rev_chrono_session_iter()
    (..time).iterate_over(store)?.rev().find_map(|(datetime, session_id)| {
        check_session_by_datetime_matches_lift_type(lift_type_id, datetime, session_id, store)
    })
}
fn next_exercise_id_with_type_id(time: &SessionDateTime, lift_type_id: &LiftTypeId, store: &DataStore) -> Option<(SessionDateTime, ExerciseId)> {
    // store.rev_chrono_session_iter()
    (time..).iterate_over(store)?.skip(1) // Skip is because (time..) is inclusive and we don't want current session
        .find_map(|(datetime, session_id)| {
        check_session_by_datetime_matches_lift_type(lift_type_id, datetime, session_id, store)
    })
}

pub fn check_session_by_datetime_matches_lift_type(lift_type_id: &LiftTypeId, datetime: &SessionDateTime, session_id: &SessionId, store: &DataStore) -> Option<(SessionDateTime, ExerciseId)> {
    if let SessionType::Lift { ref lift_info_ids } = 
        session_id.resolve(store).expect("Session id should be valid here")
        .session_type 
    {
        lift_info_ids.iter().find(|&exercise_id| {
            exercise_id.resolve(store).expect("Exercise id should be valid in a session")
                .lift_type_id == *lift_type_id
        })
        .map(|exercise_id| {
            (datetime.clone(), exercise_id.clone())
        })
    } else { None }
}