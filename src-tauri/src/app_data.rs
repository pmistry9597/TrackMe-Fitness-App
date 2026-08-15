use std::collections::{BTreeMap, HashMap};
use chrono::DateTime;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::data::{CategoryMember, DataStore, DataStoreBuilder, Duration, ExerciseId, ExerciseIdToSessionMap, LiftCategory, LiftCategoryId, LiftCategoryMap, LiftInfo, LiftInfoMap, LiftIsWeighted, LiftSetUnWeightedBuilder, LiftSets, LiftType, LiftTypeId, LiftTypeMap, LiftUIInfo, RemoveIdOnSource, ResolveIdOnSource, RunInfoMap, SessionDateTime, SessionId, SessionInfo, SessionInfoMap, SessionType, TimeToSessionMap};

pub struct AppData {
    pub data_store: DataStore,

    pub active_session_id: Option<SessionId>,
    pub calendar_session_id: Option<SessionId>, // If a session is being viewed within the calendar

    pub loaded: bool, // If app in useable state or splash
}

impl AppData {
    pub fn default_empty() -> Self {
        let data_store = DataStoreBuilder::default()
                .exercise_id_to_session(HashMap::new())
                .time_to_session(BTreeMap::new())
                .session_infos(HashMap::new())
                .lift_infos(HashMap::new())
                .run_infos(HashMap::new())
                .lift_types(HashMap::new())
                .lift_categories(HashMap::new())
                .build().expect("Couldn't build data store??");

        Self { data_store, active_session_id: None, calendar_session_id: None, loaded: false, }
    }

    pub fn insert_data_store_entries(&mut self, session_infos: SessionInfoMap, exercise_id_to_session: ExerciseIdToSessionMap, time_to_session: TimeToSessionMap, lift_infos: LiftInfoMap, run_infos: RunInfoMap, lift_types: LiftTypeMap, lift_categories: LiftCategoryMap) {
        let data_store = DataStoreBuilder::default()
                .exercise_id_to_session(exercise_id_to_session)
                .time_to_session(time_to_session)
                .session_infos(session_infos)
                .lift_infos(lift_infos)
                .run_infos(run_infos)
                .lift_types(lift_types)
                .lift_categories(lift_categories)
                .build().expect("Couldn't build data store??");
        
        self.data_store = data_store;
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn generate_all_lift_infos_for_session(&self, session_id: &SessionId) -> Vec<LiftUIInfo> {
        let session = session_id.resolve(&self.data_store).expect("Can't find session id?");
        use SessionType::*;
        match &session.session_type {
            Lift { lift_info_ids } => {
                lift_info_ids.iter()
                .map(|exercise_id| {
                        // self.generate_lift_ui_info(exercise_id)
                        //     .expect("Couldnt generate lift ui info during get all??")
                        let lift_info = exercise_id.resolve(&self.data_store)
                            .expect("Couldnt generate lift ui info during get all??");
                        LiftUIInfo::from_lift_info(lift_info, &self.data_store)            
                    }        
                )
                .collect()
            },
            Run { run_id: _ } => { panic!("Why is run session being asked for lift infos?") },
        }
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

    pub fn replace_active_session(&mut self, session_id: Option<SessionId>, app: &AppHandle) {
        if let Some(active_session_id) = self.active_session_id {
            let session = active_session_id.resolve(&self.data_store).expect("Cannot find session id??");   
            let incomplete = {
                session.duration.start.is_none() || session.duration.end.is_none()
            };
            if incomplete {
                log::info!("Deleting active session due to incomplete session data");
                // if let Some(old_start_time) = session.duration.start {
                //     log::info!("Removing time_to_session entry");
                //     SessionDateTime(old_start_time).remove_from_source(&mut self.data_store)
                //             .expect("Session should have time_to_session entry if start is not None");
                // }
                active_session_id.remove_from_source(&mut self.data_store).expect("Cannot remove session id??");
            }
        }
        self.active_session_id = session_id;
        app.emit("active_session_was_set", session_id).expect("Could not emit event??");
    }
}