use std::sync::Mutex;
use uuid::Uuid;
use tauri::State;

use crate::structs::{LiftInfo, LiftInfoInput, LiftSets};

use crate::app_data::AppData;

#[tauri::command]
pub async fn get_all_lift_infos(data: State<'_, Mutex<AppData>>) -> Result<Vec<LiftInfo>, ()> {
    let data = data.lock().unwrap();
    Ok(data.get_all_lift_infos())
}

#[tauri::command]
pub async fn add_set(exercise_id: Uuid, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.add_set(&exercise_id, lift_sets)
    // let result = data.add_set(&lift_name, lift_sets);
    // data.print_contents();
    // result
}

#[tauri::command]
pub async fn update_set(exercise_id: Uuid, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result <(), String> {
    let mut data = data.lock().unwrap();
    data.update_set(&exercise_id, lift_sets)
}

#[tauri::command]
pub async fn add_lift(input: LiftInfoInput, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.add_lift(input.build(Uuid::now_v7()));
    Ok(())
}