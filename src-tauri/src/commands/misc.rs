use std::sync::Mutex;

use uuid::Uuid;
use tauri::State;

use crate::data::CategoryMember::{AnotherCategory, Leaf};
use crate::data::{ExerciseId, LiftInfo, LiftSets, LiftUIInfo, LiftUIInfoInput, MenuItem, MenuKey, ResolveIdOnSource, SessionId, SessionType};

use crate::app_data::AppData;
use crate::sync::{SyncOperation, UpdateRunInfoBuilder};

#[tauri::command]
pub async fn pull_menu_from_key(menu_key: MenuKey, data: State<'_, Mutex<AppData>>) -> Result<Vec<MenuItem>, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    // use CategoryMember::*;
    let items: Vec<_> = menu_key.resolve(data_store).ok_or("Could not find given menu_key") ?
            .members.iter()
            .map(|member| {
                    match member {
                    AnotherCategory(cat_id) => 
                            MenuItem::NewMenu { 
                                name: cat_id.resolve(data_store).unwrap().name.clone(), 
                                menu_key: cat_id.clone(), 
                            },
                    Leaf(lift_type_id) => 
                            MenuItem::Action {
                                lift_name: lift_type_id.resolve(data_store).unwrap().name.clone(),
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
    let data_store = data.data_store.get_mut().expect("Store should be initialized");
    // data.add_lift(input.build(Uuid::now_v7()));

    let LiftUIInfoInput { lift_type_id } = input;
    let lift_type = lift_type_id.resolve(data_store).ok_or("Could not find lift_type with given id")?;
    let lift_instance = LiftInfo::from_lift_type(ExerciseId(Uuid::now_v7()), &lift_type);
    // data.add_lift(lift_instance, &session_id);
    data_store.add_lift(lift_instance, &session_id).or(Err("Could not add lift")) ?;

    // println!("Add lift: we got a uuid: {:?}", lift_type_id);
    Ok(())
}

#[tauri::command]
pub async fn remove_lift(exercise_id: ExerciseId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    let data_store = data.data_store.get_mut().expect("Store should be initialized");

    data_store.remove_exercise_id(&exercise_id).or(Err("Could not remove the given exercise_id".into()))
}

// --------------------- Running commands

#[tauri::command]
pub async fn update_distance(new_distance: f64, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let session_type = {
        let data = data.lock().unwrap();
        let data_store = data.data_store.get().expect("Store should be initialized");

        let session = session_id.resolve(data_store).ok_or("Could not find corresponding session id") ?;
        session.session_type.clone()
    };
    if let SessionType::Run { run_id } = session_type {
        if let Some(id) = run_id.clone() {
            let syncer = {
                let mut data = data.lock().unwrap();
                let data_store = data.data_store.get_mut().unwrap();
                let info = id.resolve_mut(data_store).expect("No run info with id??");
                info.distance = Some(new_distance);

                data_store.get_syncer().clone()
            };

            UpdateRunInfoBuilder::default()
                .distance(new_distance)
                .run_id(id)
                .build().unwrap()
                .execute(&syncer)
                .await?;
        } else {
            return Err("Run info should already be attached by this point".into());
        }
        Ok(())
    } else {
        Err("Session does not have a distance".into())
    }
}