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
    let menu_map: HashMap<String, Vec<MenuItem>> = HashMap::from([
        ("categories".into(), vec![
            MenuItem::NewMenu { menu_key: "Jun ho".into() }, 
            MenuItem::Action { lift_name: "jun wow".into() }, 
            MenuItem::NewMenu { menu_key: "David".into() },
        ]),
        ("Jun ho".into(), vec![
            MenuItem::NewMenu { menu_key: "Jun we".into() }, 
            MenuItem::Action { lift_name: "Jun wow".into() }, 
            MenuItem::Action { lift_name: "David".into() },
        ]),
        ("Jun we".into(), vec![
            MenuItem::Action { lift_name: "Wow".into() }, 
            MenuItem::Action { lift_name: "jun wow".into() }, 
            MenuItem::Action { lift_name: "david".into() },
        ]),

        ("David".into(), vec![
            MenuItem::Action { lift_name: "Ur not even real".into() },
            MenuItem::Action { lift_name: "Korea".into() },
            MenuItem::Action { lift_name: "Japan".into() },
            MenuItem::Action { lift_name: "Uzbekistan".into() },
            MenuItem::Action { lift_name: "Iroquois Confederation".into() },
        ]),
    ]);
    let menu_response = 
        menu_map
            .get(&menu_key)
            .ok_or("Could not find the menu key given") ?;
    
    Ok(menu_response.clone())
}