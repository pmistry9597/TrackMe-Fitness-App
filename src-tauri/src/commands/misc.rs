use std::sync::Mutex;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use tauri::{AppHandle, Emitter, State};

use crate::data::CategoryMember::{AnotherCategory, Leaf};
use crate::data::{AddIdOnSource, AddSessionUIType, DataStore, Duration, DurationUpdate, ExerciseId, LiftInfo, LiftSets, LiftUIInfo, LiftUIInfoInput, MenuItem, MenuKey, RemoveIdOnSource, ResolveIdOnSource, SessionDateTime, SessionEventInfo, SessionId, SessionInfo, SessionType, SessionUIInfo};

use crate::app_data::AppData;

#[tauri::command]
pub async fn pull_menu_from_key(menu_key: MenuKey, data: State<'_, Mutex<AppData>>) -> Result<Vec<MenuItem>, String> {
    let data = data.lock().unwrap();
    // use CategoryMember::*;
    let items: Vec<_> = menu_key.resolve(&data.data_store).ok_or("Could not find given menu_key") ?
            .members.iter()
            .map(|member| {
                    match member {
                    AnotherCategory(cat_id) => 
                            MenuItem::NewMenu { 
                                name: cat_id.resolve(&data.data_store).unwrap().name.clone(), 
                                menu_key: cat_id.clone(), 
                            },
                    Leaf(lift_type_id) => 
                            MenuItem::Action {
                                lift_name: lift_type_id.resolve(&data.data_store).unwrap().name.clone(),
                                lift_type_id: lift_type_id.clone(),
                            }
                }
                // MenuItem::NewMenu { name, menu_key }
            })
            .collect();
    Ok(items)
}

#[tauri::command]
pub async fn get_all_lift_infos_for_session(session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<Vec<LiftUIInfo>, ()> {
    let data = data.lock().unwrap();
    Ok(data.generate_all_lift_infos_for_session(&session_id))
}

// --------------------- Modifying sets:

#[tauri::command]
pub async fn add_set(exercise_id: ExerciseId, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.add_set(&exercise_id, lift_sets)
}

#[tauri::command]
pub async fn update_set(exercise_id: ExerciseId, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result <(), String> {
    let mut data = data.lock().unwrap();
    data.update_set(&exercise_id, lift_sets)
}

// --------------------- Add/Remove Lifts:

#[tauri::command]
pub async fn add_lift(input: LiftUIInfoInput, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    // data.add_lift(input.build(Uuid::now_v7()));

    let LiftUIInfoInput { lift_type_id } = input;
    let lift_type = lift_type_id.resolve(&data.data_store).ok_or("Could not find lift_type with given id")?;
    let lift_instance = LiftInfo::from_lift_type(ExerciseId(Uuid::now_v7()), &lift_type);
    // data.add_lift(lift_instance, &session_id);
    data.data_store.add_lift(lift_instance, &session_id).or(Err("Could not add lift")) ?;

    // println!("Add lift: we got a uuid: {:?}", lift_type_id);
    Ok(())
}

#[tauri::command]
pub async fn remove_lift(exercise_id: ExerciseId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();

    data.data_store.remove_exercise_id(&exercise_id).or(Err("Could not remove the given exercise_id".into()))
}

// --------------------- Running commands

#[tauri::command]
pub async fn update_distance(new_distance: f64, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();

    let session = session_id.resolve_mut(&mut data.data_store).ok_or("Could not find corresponding session id") ?;
    if let SessionType::Run { ref mut distance } = session.session_type {
        *distance = Some(new_distance);
        Ok(())
    } else {
        Err("Session does not have a distance".into())
    }
}

// --------------------- Session info commands

#[tauri::command]
pub async fn get_all_session_ids(data: State<'_, Mutex<AppData>>) -> Result<Vec<SessionId>, String> {
    let data = data.lock().unwrap();
    Ok(data.data_store.get_all_session_ids())
}

#[tauri::command]
pub async fn get_session_ui_info(session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<SessionUIInfo, String> {
    let data = data.lock().unwrap();
    let session_id = session_id.resolve(&data.data_store)
            .ok_or("Could not find corresponding session id") ?;
    Ok(SessionUIInfo::from_session_info(session_id, &data.data_store))
}

#[tauri::command]
pub async fn add_session(add_session_type: AddSessionUIType, data: State<'_, Mutex<AppData>>) -> Result<SessionId, String> {
    let mut data = data.lock().unwrap();

    let new_session_id = SessionId( Uuid::now_v7() );
    let session_info = SessionInfo {
        session_id: new_session_id,
        session_type: add_session_type.build_blank_session_type(),
        duration: Duration{
            start: None,
            end: None,
        },
    };
    new_session_id.add_to_source(session_info, &mut data.data_store);

    Ok(new_session_id)
}

#[tauri::command]
pub async fn set_active_session(session_id: Option<SessionId>, data: State<'_, Mutex<AppData>>, app: AppHandle) -> Result<(), String> {
    let mut data = data.lock().unwrap();

    data.replace_active_session(session_id.clone());

    // data.active_session_id = session_id;
    app.emit("active_session_was_set", session_id).expect("Could not emit event??");

    Ok(())
}

#[tauri::command]
pub async fn get_active_session(data: State<'_, Mutex<AppData>>) -> Result<Option<SessionId>, String> {
    let data = data.lock().unwrap();
    Ok(data.active_session_id)
}

#[tauri::command]
pub async fn set_session_time(duration: DurationUpdate, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    fn parse_time(rfc3339: &Option<String>) -> Result<Option<DateTime<Utc>>, String> {
        match &rfc3339 {
            None => Ok(None),
            Some(rfc3339) => Ok(Some(DateTime::parse_from_rfc3339(&rfc3339)
                    .or::<String>(Err("Could not parse start time".into())) ?.into())),
        }
    }
    let start_time = parse_time(&duration.start_rfc3339) ?;
    let end_time = parse_time(&duration.end_rfc3339) ?;

    fn update_time_to_session_entry_if_new(session_id: SessionId, old_start_time: Option<DateTime<Utc>>, new_start_time: Option<DateTime<Utc>>, source: &mut DataStore) {
        if let Some(new_start_time) = new_start_time {
            if let Some(old_start_time) = old_start_time {
                log::info!("Removing time_to_session entry");
                SessionDateTime(old_start_time).remove_from_source(source)
                        .expect("Session should have time_to_session entry if start is not None");
            }
            log::info!("Adding time_to_session entry");
            SessionDateTime(new_start_time).add_to_source(session_id, source);
        }
    }

    match (start_time, end_time) {
        (None, None) => {},
        (start_time, end_time) => {
            let mut data = data.lock().unwrap();           

            let session = session_id.resolve(&data.data_store).expect("Could not find session id??");
            let old_start_time = session.duration.start;
            update_time_to_session_entry_if_new(session_id, old_start_time, start_time, &mut data.data_store);
            
            let session = session_id.resolve_mut(&mut data.data_store).expect("Could not find session id??");

            if let Some(_) = start_time {
                session.duration.start = start_time;
            }
            if let Some(_) = end_time {
                session.duration.end = end_time;
            }
        },
    };

    Ok(())
}

#[tauri::command]
pub async fn generate_session_event_info(session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<Option<SessionEventInfo>, String> {
    let data = data.lock().unwrap();

    let session = session_id.resolve(&data.data_store).expect("Could not find session id??");

    Ok(SessionEventInfo::from_session_info(session, &data.data_store))
}

#[tauri::command]
pub async fn get_calendar_session_id(data: State<'_, Mutex<AppData>>) -> Result<Option<SessionId>, String> {
    let data = data.lock().unwrap();
    Ok(data.calendar_session_id)
}
#[tauri::command]
pub async fn set_calendar_session_id(session_id: Option<SessionId>, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.calendar_session_id = session_id;
    Ok(())
}