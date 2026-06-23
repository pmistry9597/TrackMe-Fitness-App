use std::sync::Mutex;
use uuid::Uuid;
use tauri::State;

use crate::data::CategoryMember::{AnotherCategory, Leaf};
use crate::data::{ExerciseId, LiftInfo, LiftSets, LiftUIInfo, LiftUIInfoInput, MenuItem, MenuKey, RemoveIdOnSource, ResolveIdOnSource, SessionId, SessionUIInfo};

use crate::app_data::AppData;

// --------------------- Modifying existing lifts commands:

#[tauri::command]
pub async fn get_all_lift_infos_for_session(session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<Vec<LiftUIInfo>, ()> {
    let data = data.lock().unwrap();
    Ok(data.generate_all_lift_infos_for_session(&session_id))
}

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

// --------------------- Lifts:

#[tauri::command]
pub async fn add_lift(input: LiftUIInfoInput, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    // data.add_lift(input.build(Uuid::now_v7()));

    let LiftUIInfoInput { lift_type_id } = input;
    let lift_type = lift_type_id.resolve(&data.data_store).ok_or("Could not find lift_type with given id")?;
    let lift_instance = LiftInfo::from_lift_type(ExerciseId(Uuid::now_v7()), &lift_type);
    data.add_lift(lift_instance, &session_id);

    // println!("Add lift: we got a uuid: {:?}", lift_type_id);
    Ok(())
}

#[tauri::command]
pub async fn remove_lift(exercise_id: ExerciseId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();

    exercise_id.remove_from_source(&mut data.data_store).or(Err("Could not remove the given exercise_id".into()))
}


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
    Ok(SessionUIInfo::from_session_info(session_id))
}

// TODO: remove 
#[tauri::command]
pub async fn remove_this_get_default_session(data: State<'_, Mutex<AppData>>) -> Result<SessionId, String> {
    let data = data.lock().unwrap();
    Ok(data.data_store.remove_this_get_default_session())
}