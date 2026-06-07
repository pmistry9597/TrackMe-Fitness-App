use std::sync::Mutex;
use uuid::Uuid;
use tauri::State;

use crate::data::CategoryMember::{AnotherCategory, Leaf};
use crate::data::{ExerciseId, LiftInfo, LiftSets, LiftUIInfo, LiftUIInfoInput, MenuItem, MenuKey, ResolveIdOnSource};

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
    // Err("Fuck".into())

    // use MakeMyLifeEasier::*;
    // let menu_map: HashMap<String, Vec<MakeMyLifeEasier>> = HashMap::from([
    //     ("categories".into(), vec![
    //         NewMenu { menu_key: "Upper body".into() }, 
    //         NewMenu { menu_key: "Lower body".into() },
    //         NewMenu { menu_key: "Core".into() },
    //     ]),

    //     ("Upper body".into(), vec![
    //         NewMenu { menu_key: "Lats".into() }, 
    //         NewMenu { menu_key: "Chest".into() },
    //     ]),

    //     ("Lower body".into(), vec![
    //         Action { lift_name: "RDL".into() }, 
    //         Action { lift_name: "Front Squat".into() },
    //         Action { lift_name: "Loaded Calf Raises".into() },
    //     ]),

    //     ("Lats".into(), vec![
    //         Action { lift_name: "Pull Ups".into() }, 
    //         Action { lift_name: "Lat Pulldown".into() },
    //         Action { lift_name: "Seated cable row".into() },
    //     ]),
    //     ("Chest".into(), vec![
    //         Action { lift_name: "Incline DB Press".into() }, 
    //         Action { lift_name: "Dips".into() }, 
    //         Action { lift_name: "Pectoral Flies".into() }, 
    //     ]),
    //     ("Core".into(), vec![
    //         Action { lift_name: "Hanging Leg Raises".into() }, 
    //         Action { lift_name: "Pull Ups".into() }, 
    //         Action { lift_name: "L-Sit Pull Ups".into() }, 
    //     ]),
    // ]);
    // let menu_response = 
    //     menu_map
    //         .get(&menu_key)
    //         // .remove(&menu_key)
    //         .ok_or("Could not find the menu key given") ?
    //         .clone();
    
    // Ok(menu_response.into_iter().map(|v|v.convert(&data)).collect())
}