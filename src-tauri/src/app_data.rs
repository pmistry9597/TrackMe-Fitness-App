use std::collections::HashMap;
use uuid::Uuid;

use crate::data::{ExerciseId, LiftInfo, LiftIsWeighted, LiftSets, LiftType, LiftTypeId, LiftUIInfo, LiftUIInfoBuilder};

// We will most likely turn this into a specific DataStore or LiftStore struct
// which will be a member of an AppData struct
pub struct AppData {
    // Replace lift_ui_infos with this.
    lift_infos: HashMap<ExerciseId, LiftInfo>,

    // lift_ui_infos: HashMap<ExerciseId, LiftUIInfo>, // Most likely key will be changed to a unique identifier e.g. UUID
    order: Vec<ExerciseId>,

    lift_types: HashMap<LiftTypeId, LiftType>, // Woohoo took a long time to get to storing data in a sophisticated way.
    lift_type_from_name: HashMap<String, LiftTypeId>,
}

impl AppData {
    pub fn dummy() -> Self {
        let lift_types: HashMap<LiftTypeId, LiftType> = {
            let types = vec![
                LiftType { 
                    lift_type_id: LiftTypeId(Uuid::now_v7()), name: "Pull Ups".into(), 
                    is_weighted: LiftIsWeighted::UnWeighted },
                LiftType { 
                    lift_type_id: LiftTypeId(Uuid::now_v7()), name: "Dips".into(), 
                    is_weighted: LiftIsWeighted::Weighted },
            ];
            types.into_iter()
                    .map(|t| (t.lift_type_id, t))
                    .collect()
        };
        let lift_type_from_name: HashMap<String, LiftTypeId> = 
            lift_types.iter()
                    .map(|(uuid, lift_type)| (lift_type.name.clone(), uuid.clone()))
                    .collect();
        
        Self { 
            order: vec![], 
            lift_types, 
            lift_type_from_name, 
            lift_infos: HashMap::new() 
        }
    }

    pub fn generate_lift_ui_info(&self, exercise_id: &ExerciseId) -> Result<LiftUIInfo, String> {
        let lift_info = self.lift_infos.get(exercise_id)
                .ok_or("Could not find lift info with given id") ?;

        let lift_type = self.lift_types.get(&lift_info.lift_type_id)
                .ok_or("Could not find lift type from lift type id during generation") ?;
        // let lift_type =

        Ok(
            LiftUIInfoBuilder::default()
                .name(lift_type.name.clone())
                .sets(lift_info.sets.clone())
                .exercise_id(exercise_id.clone())
                .active(false)
                .build().unwrap()
        )
    }

    pub fn get_lift_type_from_name(&self, name: &str) -> Option<&LiftType> {
        let uuid = self.lift_type_from_name.get(name) ?;
        self.lift_types.get(uuid)
    }
    pub fn get_lift_type_from_id(&self, uuid: &LiftTypeId) -> Option<&LiftType> {
        // let uuid = self.lift_type_from_name.get(name) ?;
        self.lift_types.get(uuid)
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn generate_all_lift_ui_infos(&self) -> Vec<LiftUIInfo> {
        self.order.iter()
            .map(|exercise_id| 
                self.generate_lift_ui_info(exercise_id)
                    .expect("Couldnt generate lift ui info during get all??")
            )
            .collect()
    }

    pub fn add_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
        self.lift_infos.get_mut(exercise_id)
            .ok_or("Couldn't find lift_name") ?
            // .add_sets(lift_sets)
            .sets.add(lift_sets)
            .map_err(|_| "Mismatching lift type (weighted or unweighted)".into())
    }

    pub fn update_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
         self.lift_infos.get_mut(exercise_id)
            .ok_or("Could not find corresponding lift in records") ?
            .sets.update(lift_sets)
            .map_err(|_| "Weighted lift set type does not match".into())
    }

    pub fn add_lift(&mut self, info: LiftInfo) {
        self.order.push(info.exercise_id);
        // self.lift_ui_infos.insert(info.exercise_id, info);
        self.lift_infos.insert(info.exercise_id, info);
    }
}