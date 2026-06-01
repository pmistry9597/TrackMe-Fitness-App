use std::collections::HashMap;
use uuid::Uuid;

use crate::structs::{ExerciseId, LiftInfo, LiftInfoBuilder, LiftSetWeightedBuilder, LiftSets};

pub struct AppData {
    lift_infos: HashMap<ExerciseId, LiftInfo>, // Most likely key will be changed to a unique identifier e.g. UUID
    order: Vec<ExerciseId>,
}

impl AppData {
    pub fn dummy() -> Self {
        let lift_infos = vec![
            // (LiftInfoBuilder::default()
            //                     .exercise_id(Uuid::now_v7())
            //                     .name("Pull ups".into())
            //                     .active(false)
            //                     .sets(LiftSets::UnWeighted([
            //                         LiftSetUnWeightedBuilder::default()
            //                             .reps(9)
            //                             .build().expect("Couldn't build unweighted liftset??"),
            //                         LiftSetUnWeightedBuilder::default()
            //                             .reps(6)
            //                             .build().expect("Couldn't build unweighted liftset??"),
            //                     ].into()))
            //                     .build().expect("couldn't build liftinfo??")
            // ),
            (LiftInfoBuilder::default()
                                .exercise_id(Uuid::now_v7())
                                .name("Seated cable row".into())
                                .active(false)
                                .sets(LiftSets::Weighted([
                                    LiftSetWeightedBuilder::default()
                                        .reps(10)
                                        .weight_lb(135)
                                        .build().expect("Couldn't build unweighted liftset??"),
                                    LiftSetWeightedBuilder::default()
                                        .reps(8)
                                        .weight_lb(100)
                                        .build().expect("Couldn't build unweighted liftset??"),
                                ].into()))
                                .build().expect("couldn't build liftinfo??")
            ),
            // (LiftInfoBuilder::default()
            //                     .exercise_id(Uuid::now_v7())
            //                     .name("RDL".into())
            //                     .active(true)
            //                     .sets(LiftSets::Weighted([
            //                         LiftSetWeightedBuilder::default()
            //                             .reps(10)
            //                             .weight_lb(75)
            //                             .build().expect("Couldn't build unweighted liftset??"),
            //                         LiftSetWeightedBuilder::default()
            //                             .reps(9)
            //                             .weight_lb(60)
            //                             .build().expect("Couldn't build unweighted liftset??"),
            //                     ].into()))
            //                     .build().expect("couldn't build liftinfo??")
            // ),
        ];
        let order: Vec<_> = lift_infos.iter()
                .map(|info| info.exercise_id)
                .collect();

        let lift_infos = order.clone()
                .into_iter()
                .zip(lift_infos.into_iter())
                .collect();
        
        Self { lift_infos, order }
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn get_all_lift_infos(&self) -> Vec<LiftInfo> {
        // self.lift_infos.values().cloned().collect()
        self.order.iter().map(|key| self.lift_infos[key].clone()).collect()
    }

    pub fn add_set(&mut self, exercise_id: &Uuid, lift_sets: LiftSets) -> Result<(), String> {
        self.lift_infos.get_mut(exercise_id)
            .ok_or("Couldn't find lift_name")?
            .add_sets(lift_sets)
            .map_err(|_| "Mismatching lift type (weighted or unweighted)".into())
    }

    pub fn update_set(&mut self, exercise_id: &Uuid, lift_sets: LiftSets) -> Result<(), String> {
        let lift = self.lift_infos.get_mut(exercise_id)
            .ok_or("Could not find corresponding lift in records")?;
        lift.update_sets(lift_sets)
    }

    pub fn add_lift(&mut self, info: LiftInfo) {
        self.order.push(info.exercise_id);
        self.lift_infos.insert(info.exercise_id, info);
    }
}