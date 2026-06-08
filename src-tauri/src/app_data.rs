use std::collections::HashMap;
use uuid::Uuid;

use crate::data::{AddIdOnSource, CategoryMember::{self, AnotherCategory}, DataStore, DataStoreBuilder, ExerciseId, LiftCategory, LiftCategoryId, LiftInfo, LiftIsWeighted, LiftSets, LiftType, LiftTypeId, LiftUIInfo, ResolveIdOnSource};

pub struct AppData {
    pub data_store: DataStore,
}

impl AppData {
    pub fn dummy() -> Self {
        let lats_id = LiftCategoryId(Uuid::now_v7());
        let chest_id = LiftCategoryId(Uuid::now_v7());
        let upper_body_id = LiftCategoryId(Uuid::now_v7());

        let core_id = LiftCategoryId(Uuid::now_v7());

        let lower_body_id = LiftCategoryId(Uuid::now_v7());

        // Create lift types.
        let pull_up_id = LiftTypeId(Uuid::now_v7());
        let dips_id = LiftTypeId(Uuid::now_v7());
        let incline_id = LiftTypeId(Uuid::now_v7());
        let hanging_id = LiftTypeId(Uuid::now_v7());
        let rdl_id = LiftTypeId(Uuid::now_v7());
        let calf_raises_id = LiftTypeId(Uuid::now_v7());

        let lift_types: HashMap<LiftTypeId, LiftType> = {
            let types = vec![
                LiftType { 
                    lift_type_id: pull_up_id, name: "Pull Ups".into(), 
                    is_weighted: LiftIsWeighted::UnWeighted,
                    categories: vec![lats_id, core_id],
                },
                LiftType { 
                    lift_type_id: dips_id, name: "Dips".into(), 
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![chest_id],
                },
                LiftType {
                    lift_type_id: incline_id, name: "Incline DB Press".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![chest_id],
                },

                LiftType {
                    lift_type_id: hanging_id, name: "Hanging Leg Raises".into(),
                    is_weighted: LiftIsWeighted::UnWeighted,
                    categories: vec![core_id],
                },

                LiftType {
                    lift_type_id: rdl_id, name: "RDL".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![lower_body_id],
                },
                LiftType {
                    lift_type_id: calf_raises_id, name: "Loaded Calf Raises".into(),
                    is_weighted: LiftIsWeighted::Weighted,
                    categories: vec![lower_body_id],
                },
            ];
            types.into_iter()
                    .map(|t| (t.lift_type_id, t))
                    .collect()
        };
        let lift_type_from_name: HashMap<String, LiftTypeId> = 
            lift_types.iter()
                    .map(|(uuid, lift_type)| (lift_type.name.clone(), uuid.clone()))
                    .collect();
        
        // Create categories.
        let mut lift_categories: HashMap<LiftCategoryId, LiftCategory> = {
            // categories.into_iter()
            //         .map(|c| (c.category_id, c))
            //         .collect()
            let categories = vec![
                LiftCategory {
                    category_id: lats_id,
                    name: "Lats".into(),
                    member_ofs: vec![upper_body_id],
                    members: vec![],
                },
                LiftCategory {
                    category_id: chest_id,
                    name: "Chest".into(),
                    member_ofs: vec![upper_body_id],
                    members: vec![],
                },
                LiftCategory {
                    category_id: upper_body_id,
                    name: "Upper Body".into(),
                    member_ofs: vec![],
                    members: vec![],
                },

                LiftCategory {
                    category_id: core_id,
                    name: "Core".into(),
                    member_ofs: vec![],
                    members: vec![],
                },
                LiftCategory {
                    category_id: lower_body_id,
                    name: "Lower Body".into(),
                    member_ofs: vec![],
                    members: vec![],
                },

                // Top level category, all categories lead from this
                LiftCategory {
                    category_id: LiftCategoryId(Uuid::nil()),
                    name: "root category".into(),
                    member_ofs: vec![],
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
        // Establish category hierarchy tree.
        let hierarchy = {
            let mut _map = HashMap::<LiftCategoryId, Vec<LiftCategoryId>>
                    ::from([
                        (LiftCategoryId(Uuid::nil()), vec![]),
                    ]);
            lift_categories.iter()
                .for_each(|(id, cat)| {
                    match cat.member_ofs.len() {
                        0 => {
                                let LiftCategoryId(inner_id) = id;
                                if *inner_id != Uuid::nil() {
                                    _map.get_mut(&LiftCategoryId(Uuid::nil())).unwrap()
                                    .push(id.clone())
                                }
                            },

                        _ => cat.member_ofs.iter().for_each(|of_id| {
                            if !_map.contains_key(of_id) {
                                _map.insert(*of_id, vec![]);
                            }
                            _map.get_mut(of_id).unwrap()
                                .push(id.clone());
                        }),
                    };
                });
            _map
        };
        // println!("All lift categories: {:?}\n\n Len: {:?} \n\n", lift_categories, lift_categories.len());
        for (cat_id, members) in hierarchy {
            use CategoryMember::{AnotherCategory};
            // println!("Category id tried: {:?}, category: {:?}", cat_id, members);
            if lift_categories[&cat_id].members.is_empty() {
                lift_categories.get_mut(&cat_id).unwrap()
                .members.extend(members.into_iter()
                    .map(|m_id| AnotherCategory(m_id)));
            }
        }
        for (lift_type_id, lift_type) in lift_types.iter() {
            use CategoryMember::Leaf;
            for cat_id in lift_type.categories.iter() {
                lift_categories.get_mut(cat_id).unwrap()
                    .members.push(Leaf(*lift_type_id));
            }
        }
        // End of establish hierarchy tree.
        
        let data_store = DataStoreBuilder::default()
                .order(vec![])
                .lift_infos(HashMap::new())
                .lift_types(lift_types)
                .lift_type_from_name(lift_type_from_name)
                .lift_categories(lift_categories)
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