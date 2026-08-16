use std::{ sync::OnceLock};
use tauri::{AppHandle, Emitter};

use crate::data::{DataStore, ExerciseId, LiftSets, LiftUIInfo, RemoveIdOnSource, ResolveIdOnSource, SessionId, SessionType};

pub struct AppData {
    pub data_store: OnceLock<DataStore>,

    pub active_session_id: Option<SessionId>,
    pub calendar_session_id: Option<SessionId>, // If a session is being viewed within the calendar

    pub loaded: bool, // If app in useable state or splash
}

impl AppData {
    pub fn uninitialized() -> Self {
        Self { data_store: OnceLock::new(), active_session_id: None, calendar_session_id: None, loaded: false, }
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

        log::info!("Adding new lift sets in SQLx");
        let handle = tokio::runtime::Handle::current();
        let pool = data_store.get_sqlx_pool().clone();
        let ExerciseId(lift_info_id) = *exercise_id;
        let lift_sets_cloned = lift_sets.clone();
        struct SqlEntryLiftSet {
            reps: i32,
            weight: Option<i32>,

            // lift_info_id: Uuid,
            order_idx: i32, 
        }
        let prior_lift_set_len = exercise_id.resolve(data_store).ok_or("Couldn't find lift_name") ?
            .sets.len();
            
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                let entries: Vec<SqlEntryLiftSet> = match lift_sets {
                    LiftSets::UnWeighted(sets) => {
                        sets.iter().enumerate().map(|(idx, set)| {
                            SqlEntryLiftSet {
                                reps: set.reps,
                                weight: None,
                                // lift_info_id: lift_info_id,
                                order_idx: (idx + prior_lift_set_len) as i32,
                            }
                        }).collect()
                    },
                    LiftSets::Weighted(sets) => {
                        sets.iter().enumerate().map(|(idx, set)| {
                            SqlEntryLiftSet {
                                reps: set.reps,
                                weight: Some(set.weight_lb),
                                // lift_info_id: lift_info_id,
                                order_idx: (idx + prior_lift_set_len) as i32,
                            }
                        }).collect()
                    },
                };
                let rows_operator = std::iter::repeat("(?, ?, ?, ?)".into())
                    .take(entries.len())
                    .collect::<Vec<String>>()
                    .join(", ");
                let query_str = format!("INSERT INTO lift_sets (reps, weight, lift_info_id, order_idx) VALUES {}", rows_operator);

                let mut query = sqlx::query(&query_str);
                // .bind(lift_info_id)
                for single_entry in entries {
                    query = query
                        .bind(single_entry.reps)
                        .bind(single_entry.weight)
                        .bind(lift_info_id)
                        .bind(single_entry.order_idx);
                }
                
                query.execute(&pool)
                    .await
                // .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL add of new lift sets should not fail");

        // self.lift_infos.get_mut(exercise_id)
        exercise_id.resolve_mut(data_store)
            .ok_or("Couldn't find lift_name") ?
            // .add_sets(lift_sets)
            .sets.add(lift_sets_cloned)
            .map_err(|_| "Mismatching lift type (weighted or unweighted)".into())
    }

    pub fn update_set(&mut self, exercise_id: &ExerciseId, lift_sets: LiftSets) -> Result<(), String> {
        let data_store = self.data_store.get_mut().expect("Store should be initialized");

        log::info!("Deleting lift sets in SQLx");
        let handle = tokio::runtime::Handle::current();
        let pool = data_store.get_sqlx_pool().clone();
        let ExerciseId(lift_info_id) = *exercise_id;
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                sqlx::query(
                    "DELETE FROM lift_sets WHERE lift_info_id = ?"
                )
                .bind(lift_info_id)
                .execute(&pool)
                .await
                // .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL delete of lift sets should not fail");

        log::info!("Adding lift sets in SQLx");
        let handle = tokio::runtime::Handle::current();
        let pool = data_store.get_sqlx_pool().clone();
        let ExerciseId(lift_info_id) = *exercise_id;
        let lift_sets_cloned = lift_sets.clone();
        struct SqlEntryLiftSet {
            reps: i32,
            weight: Option<i32>,

            // lift_info_id: Uuid,
            order_idx: i32, 
        }
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                let entries: Vec<SqlEntryLiftSet> = match lift_sets {
                    LiftSets::UnWeighted(sets) => {
                        sets.iter().enumerate().map(|(idx, set)| {
                            SqlEntryLiftSet {
                                reps: set.reps,
                                weight: None,
                                // lift_info_id: lift_info_id,
                                order_idx: idx as i32,
                            }
                        }).collect()
                    },
                    LiftSets::Weighted(sets) => {
                        sets.iter().enumerate().map(|(idx, set)| {
                            SqlEntryLiftSet {
                                reps: set.reps,
                                weight: Some(set.weight_lb),
                                // lift_info_id: lift_info_id,
                                order_idx: idx as i32,
                            }
                        }).collect()
                    },
                };
                let rows_operator = std::iter::repeat("(?, ?, ?, ?)".into())
                    .take(entries.len())
                    .collect::<Vec<String>>()
                    .join(", ");
                let query_str = format!("INSERT INTO lift_sets (reps, weight, lift_info_id, order_idx) VALUES {}", rows_operator);

                let mut query = sqlx::query(&query_str);
                // .bind(lift_info_id)
                for single_entry in entries {
                    query = query
                        .bind(single_entry.reps)
                        .bind(single_entry.weight)
                        .bind(lift_info_id)
                        .bind(single_entry.order_idx);
                }
                
                query.execute(&pool)
                    .await
                // .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL add of lift sets should not fail");

        //  self.lift_infos.get_mut(exercise_id)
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