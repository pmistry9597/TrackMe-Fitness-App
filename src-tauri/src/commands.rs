use std::sync::Mutex;

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::app_data::AppData;

#[tauri::command]
pub async fn my_first_command(frontend_message: &str) -> Result<String, String> {
    println!("The first time I've used Rust from JS!!! :)))");
    Ok(format!("Response from the rust core! Here's your message: {}", frontend_message))
    // Err("First error from Rust :((( Boo!".into())

}

// #[derive(Serialize)]
// #[serde(rename_all = "camelCase")]
// pub struct LiftSet {
//     reps: i32,
//     weight_lb: Option<i32>,
// }

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftInfo {
    name: String,
    sets: LiftSets,
    active: bool,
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
pub async fn add_set(lift_name: String, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.add_set(&lift_name, lift_sets)
    // let result = data.add_set(&lift_name, lift_sets);
    // data.print_contents();
    // result
}

#[tauri::command]
pub async fn update_set(name: &str, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result <(), String> {
    let mut data = data.lock().unwrap();
    data.update_set(name, lift_sets)
}