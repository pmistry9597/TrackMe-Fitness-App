use std::collections::HashMap;
use uuid::Uuid;

use crate::data::{AddIdOnSource, DataStore, DataStoreBuilder, ExerciseId, LiftInfo, LiftIsWeighted, LiftSets, LiftType, LiftTypeId, LiftUIInfo, ResolveIdOnSource};

// We will most likely turn this into a specific DataStore or LiftStore struct
// which will be a member of an AppData struct
pub struct AppData {
    // Replace lift_ui_infos with this.
    // lift_infos: HashMap<ExerciseId, LiftInfo>,

    // // lift_ui_infos: HashMap<ExerciseId, LiftUIInfo>, // Most likely key will be changed to a unique identifier e.g. UUID
    // order: Vec<ExerciseId>,

    // lift_types: HashMap<LiftTypeId, LiftType>, // Woohoo took a long time to get to storing data in a sophisticated way.
    // lift_type_from_name: HashMap<String, LiftTypeId>,

    pub data_store: DataStore,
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
        
        let data_store = DataStoreBuilder::default()
                .order(vec![])
                .lift_infos(HashMap::new())
                .lift_types(lift_types)
                .lift_type_from_name(lift_type_from_name)
                .build().expect("Couldn't build data store??");

        Self { data_store }
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn generate_all_lift_ui_infos(&self) -> Vec<LiftUIInfo> {
        self.data_store.get_order().iter()
            .map(|exercise_id| {
                    // self.generate_lift_ui_info(exercise_id)
                    //     .expect("Couldnt generate lift ui info during get all??")
                    let lift_info = exercise_id.resolve(&self.data_store)
                        .expect("Couldnt generate lift ui info during get all??");
                    LiftUIInfo::from_lift_info(lift_info, &self.data_store)            
                }        
            )
            .collect()
    }

    pub fn add_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
        // self.lift_infos.get_mut(exercise_id)
        exercise_id.resolve_mut(&mut self.data_store)
            .ok_or("Couldn't find lift_name") ?
            // .add_sets(lift_sets)
            .sets.add(lift_sets)
            .map_err(|_| "Mismatching lift type (weighted or unweighted)".into())
    }

    pub fn update_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
        //  self.lift_infos.get_mut(exercise_id)
        exercise_id.resolve_mut(&mut self.data_store)
            .ok_or("Could not find corresponding lift in records") ?
            .sets.update(lift_sets)
            .map_err(|_| "Weighted lift set type does not match".into())
    }

    pub fn add_lift(&mut self, info: LiftInfo) {
        let exercise_id = info.exercise_id;
        
        self.data_store.get_order_mut().push(exercise_id);
        // self.lift_ui_infos.insert(info.exercise_id, info);
        // ExerciseId::add(&mut self.data_store, info);
        // self.data_store.lift_infos.insert(info.exercise_id, info);
        exercise_id.add_to_source(info, &mut self.data_store);
    }
}