use std::collections::HashMap;
use chrono::DateTime;
use uuid::Uuid;

use crate::data::{AddIdOnSource, CategoryMember, DataStore, DataStoreBuilder, ExerciseId, LiftCategory, LiftCategoryId, LiftInfo, LiftIsWeighted, LiftSetUnWeightedBuilder, LiftSets, LiftType, LiftTypeId, LiftUIInfo, ResolveIdOnSource, SessionId, SessionInfo};

pub struct AppData {
    pub data_store: DataStore,
}

impl AppData {
    pub fn dummy() -> Self {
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
        
        let default_session_id = SessionId(Uuid::now_v7());
        let session_infos = vec![
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                lift_info_ids: vec![
                    single_pull_up_info.exercise_id
                ],
                start: DateTime::parse_from_rfc3339("2026-06-09T10:00:00Z").expect("Cannot parse start time?").into(),
                end: DateTime::parse_from_rfc3339("2026-06-09T13:00:00Z").expect("Cannot parse end time?").into(),
            },
            SessionInfo {
                session_id: SessionId(Uuid::now_v7()),
                lift_info_ids: vec![],
                start: DateTime::parse_from_rfc3339("2026-06-12T12:00:00Z").expect("Cannot parse start time?").into(),
                end: DateTime::parse_from_rfc3339("2026-06-12T16:00:00Z").expect("Cannot parse end time?").into(),
            },

            // TODO: remove following "default" session
            SessionInfo {
                session_id: default_session_id,
                lift_info_ids: vec![],
                start: DateTime::parse_from_rfc3339("2026-06-04T12:00:00Z").expect("Cannot parse start time?").into(),
                end: DateTime::parse_from_rfc3339("2026-06-06T16:00:00Z").expect("Cannot parse end time?").into(),
            },
        ];
        let lift_infos = HashMap::from([
            (single_pull_up_info.exercise_id, single_pull_up_info)
        ]);
        let session_infos: HashMap<SessionId, SessionInfo> = session_infos.into_iter().map(
            |info| (info.session_id, info)
        ).collect();
        
        let data_store = DataStoreBuilder::default()
                // .order(vec![])
                .default_session_id(default_session_id)
                .session_infos(session_infos)
                .lift_infos(lift_infos)
                .lift_types(lift_types)
                .lift_categories(lift_categories)
                .build().expect("Couldn't build data store??");

        Self { data_store }
    }

    // pub fn print_contents(&self) {
    //     println!("{:?}", self.lift_infos);
    // }

    pub fn generate_all_lift_infos_for_session(&self, session_id: &SessionId) -> Vec<LiftUIInfo> {
        session_id.resolve(&self.data_store).expect("Can't find session id?")
            .lift_info_ids.iter()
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

    pub fn add_lift(&mut self, info: LiftInfo, session_id: &SessionId) {
        let exercise_id = info.exercise_id;

        exercise_id.add_to_source(info, &mut self.data_store);
        
        // self.data_store.get_order_mut().push(exercise_id);
        session_id.resolve_mut(&mut self.data_store).expect("Could not find session id?")
            .lift_info_ids.push(exercise_id);

        // self.lift_ui_infos.insert(info.exercise_id, info);
        // ExerciseId::add(&mut self.data_store, info);
        // self.data_store.lift_infos.insert(info.exercise_id, info);
    }
}