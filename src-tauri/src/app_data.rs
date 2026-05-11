use std::collections::HashMap;

use crate::commands::{LiftInfo, LiftInfoBuilder, LiftSetUnWeightedBuilder, LiftSetWeightedBuilder, LiftSets};

pub struct AppData {
    lift_infos: HashMap<String, LiftInfo>, // Most likely key will be changed to a unique identifier e.g. UUID
    order: Vec<String>,
}

impl AppData {
    pub fn dummy() -> Self {
        let lift_infos = HashMap::<String, LiftInfo>::from([
            ("Pull up".into(), LiftInfoBuilder::default()
                                .name("Pull up".into())
                                .active(false)
                                .sets(LiftSets::UnWeighted([
                                    LiftSetUnWeightedBuilder::default()
                                        .reps(9)
                                        .build().expect("Couldn't build unweighted liftset??"),
                                    LiftSetUnWeightedBuilder::default()
                                        .reps(6)
                                        .build().expect("Couldn't build unweighted liftset??"),
                                ].into()))
                                .build().expect("couldn't build liftinfo??")
            ),
            ("Seated cable row".into(), LiftInfoBuilder::default()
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
            ("RDL".into(), LiftInfoBuilder::default()
                                .name("RDL".into())
                                .active(true)
                                .sets(LiftSets::Weighted([
                                    LiftSetWeightedBuilder::default()
                                        .reps(10)
                                        .weight_lb(75)
                                        .build().expect("Couldn't build unweighted liftset??"),
                                    LiftSetWeightedBuilder::default()
                                        .reps(9)
                                        .weight_lb(60)
                                        .build().expect("Couldn't build unweighted liftset??"),
                                ].into()))
                                .build().expect("couldn't build liftinfo??")
            ),
        ]);
        
        Self { lift_infos, order: vec!["Pull up".into(), "Seated cable row".into(), "RDL".into()] }
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn get_all_lift_infos(&self) -> Vec<LiftInfo> {
        // self.lift_infos.values().cloned().collect()
        self.order.iter().map(|key| self.lift_infos[key].clone()).collect()
    }

    pub fn add_set(&mut self, lift_name: &str, lift_sets: LiftSets) -> Result<(), String> {
        self.lift_infos.get_mut(lift_name)
            .ok_or("Couldn't find lift_name")?
            .add_sets(lift_sets)
            .map_err(|_| "Mismatching lift type (weighted or unweighted)".into())
    }

    pub fn update_set(&mut self, name: &str, lift_sets: LiftSets) -> Result<(), String> {
        let lift = self.lift_infos.get_mut(name)
            .ok_or("Could not find corresponding lift in records")?;
        lift.update_sets(lift_sets)
        // lift.lift
        // use std::collections::HashSet;
        // let tupled = new_lift_infos.iter()
        //     .map(|info| (info.name.clone(), info.clone()) );
        // let names: HashSet<String> = new_lift_infos.iter()
        //     .map(|info| info.name.clone())
        //     .collect();
        // self.lift_infos = tupled.collect();
        // let ordering = std::mem::take(&mut self.order);
        // self.order = ordering.into_iter()
        //     .filter(|name| names.contains(name))
        //     .collect();
        // Ok(())
    }
}