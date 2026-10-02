use std::{sync::OnceLock};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::sync::{watch};

use crate::{backend_sync::ApiClient, data::{DataStore, ExerciseId, LiftSets, LiftUIInfo, RemoveIdOnSource, ResolveIdOnSource, SessionId, SessionType}, sync::{AddSetsBuilder, DeleteSetsBuilder, SyncOperation}};

pub struct AppData {
    pub data_store: OnceLock<DataStore>,

    pub api_client: OnceLock<ApiClient>,

    pub active_session_id: Option<SessionId>,
    pub calendar_session_id: Option<SessionId>, // If a session is being viewed within the calendar

    pub loaded_rx: watch::Receiver<LoadedState>,
    pub loaded_tx: watch::Sender<LoadedState>,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub enum LoadedState {
    Starting,
    Login,
    Ready,
}

impl AppData {
    pub fn uninitialized(loaded_tx: watch::Sender<LoadedState>, loaded_rx: watch::Receiver<LoadedState>) -> Self {
        Self { data_store: OnceLock::new(), api_client: OnceLock::new(), active_session_id: None, calendar_session_id: None, loaded_rx, loaded_tx }
    }

    pub fn reset_data(&mut self) {
        self.active_session_id = None;
        self.calendar_session_id = None;
        self.data_store.get_mut().expect("No data store??").reset_data();
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn generate_all_lift_infos_for_session(&self, session_id: &SessionId) -> Vec<LiftUIInfo> {
        let data_store = self.data_store.get().expect("Store should be initialized");

        let session = session_id.resolve(data_store).expect("Can't find session id?");
        use SessionType::*;
        match &session.session_type {
            Lift { lift_info_ids } => {
                lift_info_ids.iter()
                .map(|exercise_id| {
                        // self.generate_lift_ui_info(exercise_id)
                        //     .expect("Couldnt generate lift ui info during get all??")
                        let lift_info = exercise_id.resolve(data_store)
                            .expect("Couldnt generate lift ui info during get all??");
                        LiftUIInfo::from_lift_info(lift_info, data_store)            
                    }        
                )
                .collect()
            },
            Run { run_id: _ } => { panic!("Why is run session being asked for lift infos?") },
        }
    }

    pub fn add_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
        let data_store = self.data_store.get_mut().expect("Store should be initialized");

        let handle = tokio::runtime::Handle::current();
        let lift_sets_cloned = lift_sets.clone();
        let lift_info_id = exercise_id.clone();
        let syncer = data_store.get_syncer().clone();
        let prior_lift_set_len = exercise_id.resolve(data_store).ok_or("Couldn't find lift_name") ?
            .sets.len();
            
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                AddSetsBuilder::default()
                    .lift_info_id(lift_info_id)
                    .lift_sets(lift_sets)
                    .prior_lift_set_len(Some(prior_lift_set_len))
                    .build().unwrap()
                    .execute(&syncer)
                    .await
                    .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL add of new lift sets should not fail");


        exercise_id.resolve_mut(data_store)
            .ok_or("Couldn't find lift_name") ?
            // .add_sets(lift_sets)
            .sets.add(lift_sets_cloned)
            .map_err(|_| "Mismatching lift type (weighted or unweighted)".into())
    }

    pub fn update_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
        let data_store = self.data_store.get_mut().expect("Store should be initialized");

        let syncer = data_store.get_syncer().clone();
        let exercise_id = exercise_id.clone();
        let handle = tokio::runtime::Handle::current();
        let lift_sets_cloned = lift_sets.clone();
        let thread_handle = std::thread::spawn(move || -> Result<(), ()> {
            handle.block_on(async {
                DeleteSetsBuilder::default()
                    .lift_info_id(exercise_id)
                    .build().unwrap()
                    .execute(&syncer)
                    .await
                    .or::<()>(Err(()))?;

                AddSetsBuilder::default()
                    .lift_info_id(exercise_id)
                    .lift_sets(lift_sets)
                    .prior_lift_set_len(None)
                    .build().unwrap()
                    .execute(&syncer)
                    .await
                    .or::<()>(Err(()))?;

                Ok(())
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL delete of lift sets should not fail");

        exercise_id.resolve_mut(data_store)
            .ok_or("Could not find corresponding lift in records") ?
            .sets.update(lift_sets_cloned)
            .map_err(|_| "Weighted lift set type does not match".into())
    }

    pub fn replace_active_session(&mut self, session_id: Option<SessionId>, app: &AppHandle) {
        let data_store = self.data_store.get_mut().expect("Store should be initialized");
        
        if let Some(active_session_id) = self.active_session_id {
            let session = active_session_id.resolve(data_store).expect("Cannot find session id??");   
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
                active_session_id.remove_from_source(data_store).expect("Cannot remove session id??");
            }
        }
        self.active_session_id = session_id;
        app.emit("active_session_was_set", session_id).expect("Could not emit event??");
    }
}