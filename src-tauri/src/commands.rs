use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;
use tauri::State;

use crate::data::{ExerciseId, LiftInfo, LiftSets, LiftTypeId, LiftUIInfo, LiftUIInfoInput, MenuItem, ResolveIdOnSource};

use crate::app_data::AppData;

// --------------------- Modifying existing workout commands:

#[tauri::command]
pub async fn get_all_lift_infos(data: State<'_, Mutex<AppData>>) -> Result<Vec<LiftUIInfo>, ()> {
    let data = data.lock().unwrap();
    Ok(data.generate_all_lift_ui_infos())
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

// --------------------- Adding lifts:

#[tauri::command]
pub async fn add_lift(input: LiftUIInfoInput, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    // data.add_lift(input.build(Uuid::now_v7()));

    let LiftUIInfoInput { lift_type_id } = input;
    let lift_type = lift_type_id.resolve(&data.data_store).ok_or("Could not find lift_type with given id")?;
    let lift_instance = LiftInfo::from_lift_type(ExerciseId(Uuid::now_v7()), &lift_type);
    data.add_lift(lift_instance);

    println!("Add lift: we got a uuid: {:?}", lift_type_id);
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

#[derive(Clone)]
enum MakeMyLifeEasier {
    NewMenu { menu_key: String },
    Action { lift_name: String },
    // NewAction { lift_name: String };
}
impl MakeMyLifeEasier {
    fn convert(self, app_data: &AppData) -> MenuItem {
        use MakeMyLifeEasier::*;
        match self {
            NewMenu { menu_key } => 
                    MenuItem::NewMenu { name: menu_key.clone().into(), menu_key: menu_key.into() },
            Action { lift_name } => {
                match app_data.data_store.get_lift_type_from_name(&lift_name) {
                    Some(lift_type) => MenuItem::Action { lift_name: lift_name.clone().into(), lift_type_id: lift_type.lift_type_id },
                    None => MenuItem::Action { lift_name: lift_name.clone().into(), lift_type_id: LiftTypeId(Uuid::nil()) },
                }
            }
        }
    }
}

#[tauri::command]
pub async fn pull_menu_from_key(menu_key: String, data: State<'_, Mutex<AppData>>) -> Result<Vec<MenuItem>, String> {
    let data = data.lock().unwrap();

    use MakeMyLifeEasier::*;
    let menu_map: HashMap<String, Vec<MakeMyLifeEasier>> = HashMap::from([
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
            // .remove(&menu_key)
            .ok_or("Could not find the menu key given") ?
            .clone();
    
    Ok(menu_response.into_iter().map(|v|v.convert(&data)).collect())
}