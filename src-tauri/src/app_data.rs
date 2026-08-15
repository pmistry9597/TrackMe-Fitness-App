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
    pub fn dummy() -> Self {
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

    pub fn test_data_store_new_entries(&mut self, session_infos: SessionInfoMap, exercise_id_to_session: ExerciseIdToSessionMap, time_to_session: TimeToSessionMap, lift_infos: LiftInfoMap, run_infos: RunInfoMap, lift_types: LiftTypeMap, lift_categories: LiftCategoryMap) {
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

    pub fn dummy_data_store(&mut self) {
        use CategoryMember::*;
        let lats_id = LiftCategoryId(Uuid::now_v7());
        let chest_id = LiftCategoryId(Uuid::now_v7());
        let upper_body_id = LiftCategoryId(Uuid::now_v7());

        let core_id = LiftCategoryId(Uuid::now_v7());

        let lower_body_id = LiftCategoryId(Uuid::now_v7());

        // Create lift types.
        let pull_up_id = LiftTypeId(Uuid::now_v7());
        let seated_row_id = LiftTypeId(Uuid::now_v7());
        let dips_id = LiftTypeId(Uuid::now_v7());
        let incline_id = LiftTypeId(Uuid::now_v7());
        let hanging_id = LiftTypeId(Uuid::now_v7());
        let rdl_id = LiftTypeId(Uuid::now_v7());
        let calf_raises_id = LiftTypeId(Uuid::now_v7());

        let mut lift_types: HashMap<LiftTypeId, LiftType> = {
            let types = vec![
                LiftType { 
                    lift_type_id: pull_up_id, name: "Pull Ups".into(), 
                    is_weighted: LiftIsWeighted::UnWeighted,
                    categories: vec![],
                },
                LiftType {
                    lift_type_id: seated_row_id, name: "Seated Cable Row".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![],
                },
                LiftType { 
                    lift_type_id: dips_id, name: "Dips".into(), 
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![],
                },
                LiftType {
                    lift_type_id: incline_id, name: "Incline DB Press".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![],
                },

                LiftType {
                    lift_type_id: hanging_id, name: "Hanging Leg Raises".into(),
                    is_weighted: LiftIsWeighted::UnWeighted,
                    categories: vec![],
                },

                LiftType {
                    lift_type_id: rdl_id, name: "RDL".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![],
                },
                LiftType {
                    lift_type_id: calf_raises_id, name: "Loaded Calf Raises".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![],
                },
            ];
            types.into_iter()
                    .map(|t| (t.lift_type_id, t))
                    .collect()
        };
        
        // Create categories.
        let lift_categories: HashMap<LiftCategoryId, LiftCategory> = {
            // categories.into_iter()
            //         .map(|c| (c.category_id, c))
            //         .collect()
            let categories = vec![
                LiftCategory {
                    category_id: lats_id,
                    name: "Lats".into(),
                    members: vec![Leaf(pull_up_id), Leaf(seated_row_id)],
                },
                LiftCategory {
                    category_id: chest_id,
                    name: "Chest".into(),
                    members: vec![Leaf(incline_id), Leaf(dips_id)],
                },
                LiftCategory {
                    category_id: upper_body_id,
                    name: "Upper Body".into(),
                    members: vec![AnotherCategory(chest_id), AnotherCategory(lats_id)],
                },

                LiftCategory {
                    category_id: core_id,
                    name: "Core".into(),
                    members: vec![Leaf(hanging_id), Leaf(pull_up_id)],
                },
                LiftCategory {
                    category_id: lower_body_id,
                    name: "Lower Body".into(),
                    members: vec![Leaf(rdl_id), Leaf(calf_raises_id)],
                },

                // Top level category, all categories lead from this
                LiftCategory {
                    category_id: LiftCategoryId(Uuid::nil()),
                    name: "root category".into(),
                    members: vec![
                        AnotherCategory(upper_body_id), 
                        AnotherCategory(core_id),
                        AnotherCategory(lower_body_id),
                    ],
                },
            ];
            categories.into_iter()
                    .map(|c| (c.category_id, c))
                    .collect()
        };
        // Populate lift_type link to parent in category hierarchy
        for (cat_id, cat) in lift_categories.iter() {
            for member_id in cat.members.iter() {
                if let Leaf(lift_type_id) = member_id {
                    lift_types.get_mut(lift_type_id).expect("Cat_id from lift categories should already be in lift types")
                        .categories.push(*cat_id);
                }
            }
        }

        let single_pull_up_info = LiftInfo {
                        exercise_id: ExerciseId(Uuid::now_v7()),
                        lift_type_id: pull_up_id,
                        sets: LiftSets::UnWeighted(vec![
                            LiftSetUnWeightedBuilder::default()
                                .reps(3)
                                .build().unwrap()
                        ])
                    };
        
        let second_pull_up_info = LiftInfo {
                        exercise_id: ExerciseId(Uuid::now_v7()),
                        lift_type_id: pull_up_id,
                        sets: LiftSets::UnWeighted(vec![
                            LiftSetUnWeightedBuilder::default()
                                .reps(4)
                                .build().unwrap(),
                            LiftSetUnWeightedBuilder::default()
                                .reps(4)
                                .build().unwrap()
                        ])
                    };

        let third_pull_up_info = LiftInfo {
                        exercise_id: ExerciseId(Uuid::now_v7()),
                        lift_type_id: pull_up_id,
                        sets: LiftSets::UnWeighted(vec![
                            LiftSetUnWeightedBuilder::default()
                                .reps(5)
                                .build().unwrap(),
                            LiftSetUnWeightedBuilder::default()
                                .reps(5)
                                .build().unwrap(),
                            LiftSetUnWeightedBuilder::default()
                                .reps(5)
                                .build().unwrap(),
                        ])
                    };

        let session_infos = vec![
            // Lifts
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                session_type: SessionType::Lift { 
                    lift_info_ids: vec![
                        single_pull_up_info.exercise_id
                    ],
                },
                notes: "".into(),
                duration: Duration {
                    start: Some(DateTime::parse_from_rfc3339("2026-07-03T10:00:00Z").expect("Cannot parse start time?").into()),
                    end: Some(DateTime::parse_from_rfc3339("2026-07-03T13:00:00Z").expect("Cannot parse end time?").into()),
                },
            },
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                session_type: SessionType::Lift{
                    lift_info_ids: vec![second_pull_up_info.exercise_id],
                },
                notes: "".into(),
                duration: Duration {
                    start: Some(DateTime::parse_from_rfc3339("2026-07-04T12:00:00Z").expect("Cannot parse start time?").into()),
                    end: Some(DateTime::parse_from_rfc3339("2026-07-04T16:00:00Z").expect("Cannot parse end time?").into()),
                },
            },
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                session_type: SessionType::Lift{
                    lift_info_ids: vec![third_pull_up_info.exercise_id],
                },
                notes: "".into(),
                duration: Duration {
                    start: Some(DateTime::parse_from_rfc3339("2026-07-06T12:00:00Z").expect("Cannot parse start time?").into()),
                    end: Some(DateTime::parse_from_rfc3339("2026-07-06T16:00:00Z").expect("Cannot parse end time?").into()),
                },
            },

            // Runs
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                session_type: SessionType::Run { run_id: None, },
                notes: "".into(),
                duration: Duration {
                    start: Some(DateTime::parse_from_rfc3339("2026-06-30T10:00:00Z").expect("Cannot parse start time?").into()),
                    end: Some(DateTime::parse_from_rfc3339("2026-06-30T10:30:00Z").expect("Cannot parse end time?").into()),
                },
            },
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                session_type: SessionType::Run { run_id: None },
                notes: "".into(),
                duration: Duration {
                    start: Some(DateTime::parse_from_rfc3339("2026-06-28T10:00:00Z").expect("Cannot parse start time?").into()),
                    end: Some(DateTime::parse_from_rfc3339("2026-06-28T10:30:00Z").expect("Cannot parse end time?").into()),
                },
            },
        ];
        let lift_infos = HashMap::from([
            (single_pull_up_info.exercise_id, single_pull_up_info),
            (second_pull_up_info.exercise_id, second_pull_up_info),
            (third_pull_up_info.exercise_id, third_pull_up_info),
        ]);
        let session_infos: HashMap<SessionId, SessionInfo> = session_infos.into_iter().map(
            |info| (info.session_id, info)
        ).collect();

        let exercise_id_to_session = session_infos
            .iter()
            .filter_map(|(session_id, info)| 
                {
                    match info.session_type {
                        SessionType::Lift { ref lift_info_ids } => {
                            Some(lift_info_ids.iter().map(|exercise_id| (exercise_id.clone(), session_id.clone())))
                        },
                        SessionType::Run { run_id: _ } => {
                            None
                        },
                    }
                }
                
            )
            .flatten()
            .collect();
    
        let time_to_session = session_infos
            .iter()
            .filter_map(|(session_id, session)| {
                session.duration.start.map(|start_time| {
                    (SessionDateTime(start_time), session_id.clone())
                })
            })
            .collect();
        
        let data_store = DataStoreBuilder::default()
                .exercise_id_to_session(exercise_id_to_session)
                .time_to_session(time_to_session)
                .session_infos(session_infos)
                .lift_infos(lift_infos)
                .lift_types(lift_types)
                .lift_categories(lift_categories)
                .build().expect("Couldn't build data store??");

        self.data_store = data_store;
        // Self { data_store, active_session_id: None, calendar_session_id: None, loaded: false, }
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