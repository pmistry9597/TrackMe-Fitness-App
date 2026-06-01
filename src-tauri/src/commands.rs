use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;
use tauri::State;

use crate::structs::{LiftInfo, LiftInfoInput, LiftSets, MenuItem};

use crate::app_data::AppData;

// --------------------- Modifying existing workout commands:

#[tauri::command]
pub async fn get_all_lift_infos(data: State<'_, Mutex<AppData>>) -> Result<Vec<LiftInfo>, ()> {
    let data = data.lock().unwrap();
    Ok(data.get_all_lift_infos())
}

#[tauri::command]
pub async fn add_set(exercise_id: Uuid, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.add_set(&exercise_id, lift_sets)
}

#[tauri::command]
pub async fn update_set(exercise_id: Uuid, lift_sets: LiftSets, data: State<'_, Mutex<AppData>>) -> Result <(), String> {
    let mut data = data.lock().unwrap();
    data.update_set(&exercise_id, lift_sets)
}

// --------------------- Adding lifts:

#[tauri::command]
pub async fn add_lift(input: LiftInfoInput, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.add_lift(input.build(Uuid::now_v7()));
    Ok(())
}

// impl MenuItem {
//     fn build_new_menu<'r, T>(menu_keys: &'r Vec<T>) -> Self 
//     where
//         // String : From<&'r T>
//         &'r T : Into<String>
//     {
//         let menu_keys = menu_keys.iter()
//                 .map(|key| key.into()).collect();
//         Self::NewMenu { menu_keys }
//     }
// }

#[tauri::command]
pub async fn pull_menu_from_key(menu_key: String) -> Result<Vec<MenuItem>, String> {
    use MenuItem::*;
    let menu_map: HashMap<String, Vec<MenuItem>> = HashMap::from([
        ("categories".into(), vec![
            NewMenu { menu_key: "Upper body".into() }, 
            NewMenu { menu_key: "Lower body".into() },
            NewMenu { menu_key: "Core".into() },
        ]),

        ("Upper body".into(), vec![
            NewMenu { menu_key: "Lats".into() }, 
            NewMenu { menu_key: "Chest".into() },
        ]),

        ("Lower body".into(), vec![
            Action { lift_name: "RDL".into() }, 
            Action { lift_name: "Front Squat".into() },
            Action { lift_name: "Loaded Calf Raises".into() },
        ]),

        ("Lats".into(), vec![
            Action { lift_name: "Pull Ups".into() }, 
            Action { lift_name: "Lat Pulldown".into() },
            Action { lift_name: "Seated cable row".into() },
        ]),
        ("Chest".into(), vec![
            Action { lift_name: "Incline DB Press".into() }, 
            Action { lift_name: "Dips".into() }, 
            Action { lift_name: "Pectoral Flies".into() }, 
        ]),
        ("Core".into(), vec![
            Action { lift_name: "Hanging Leg Raises".into() }, 
            Action { lift_name: "Pull Ups".into() }, 
            Action { lift_name: "L-Sit Pull Ups".into() }, 
        ]),
    ]);
    let menu_response = 
        menu_map
            .get(&menu_key)
            .ok_or("Could not find the menu key given") ?;
    
    Ok(menu_response.clone())
}