use std::sync::Mutex;
use uuid::Uuid;

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::app_data::AppData;

// #[derive(Serialize)]
// #[serde(rename_all = "camelCase")]
// pub struct LiftSet {
//     reps: i32,
//     weight_lb: Option<i32>,
// }

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftInfo {
    pub exercise_id: Uuid,
    name: String,
    sets: LiftSets,
    active: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftInfoInput {
    name: String,
    sets: LiftSets,
    active: bool,
}

impl LiftInfoInput {
    pub fn build(self, exercise_id: Uuid) -> LiftInfo {
        LiftInfo { exercise_id, name: self.name, sets: self.sets, active: self.active }
    }
}

impl LiftInfo {
    pub fn add_sets(&mut self, new_sets: LiftSets) -> Result<(), ()> {
        use LiftSets::*;
        match (&mut self.sets, new_sets) {
            (Weighted(ref mut set_vec), Weighted(new_set_vec)) => {
                set_vec.extend(new_set_vec.into_iter());
                Ok(())
            },
            (UnWeighted(ref mut set_vec), UnWeighted(new_set_vec)) => {
                set_vec.extend(new_set_vec.into_iter());
                Ok(())
            },
            _ => Err(())
        }
    }

    pub fn update_sets(&mut self, updated_sets: LiftSets) -> Result<(), String> {
        use LiftSets::*;
        match (&mut self.sets, updated_sets) {
            (Weighted(ref mut set_vec), Weighted(updated_set_vec)) => {
                *set_vec = updated_set_vec;
                Ok(())
            },
            (UnWeighted(ref mut set_vec), UnWeighted(updated_set_vec)) => {
                *set_vec = updated_set_vec;
                Ok(())
            },
            _ => Err("Weighted lift set type does not match".into())
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum LiftSets {
    Weighted(Vec<LiftSetWeighted>),
    UnWeighted(Vec<LiftSetUnWeighted>),
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftSetWeighted {
    reps: i32,
    weight_lb: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftSetUnWeighted {
    reps: i32
}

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