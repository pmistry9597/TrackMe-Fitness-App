use std::collections::HashSet;

use chrono::{DateTime, TimeDelta, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::data::{DataStore, ExerciseId, LiftCategoryId, LiftInfo, LiftSets, LiftTypeId, ResolveIdOnSource, SessionId, SessionInfo};

pub type MenuKey = LiftCategoryId;

// Each menu item has data which the UI uses to either: fetch another menu or execute an action.
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum MenuItem {
    #[serde(rename_all = "camelCase")]
    NewMenu{ name: String, menu_key: MenuKey },
    #[serde(rename_all = "camelCase")]
    Action{ lift_name: String, lift_type_id: LiftTypeId }, // Like leaf in a menu hierarchy, menu selection is done here and an action is executed.
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct DurationUpdate {
    pub start_rfc3339: Option<String>,
    pub end_rfc3339: Option<String>,
}

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct SessionUIInfo {
    session_id: SessionId,
    lift_info_ids: Vec<ExerciseId>,

    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,

    lift_count: i32,
    set_count: i32,
    category_names: Vec<String>,
    time_delta_ms: i64,
}

impl SessionUIInfo {
    pub fn from_session_info(session_info: &SessionInfo, source: &DataStore) -> Self {
        let lift_count = session_info.lift_info_ids
                .len()
                .try_into().unwrap();
        
        let lift_infos = session_info.lift_info_ids.iter()
                .map(|exercise_id| exercise_id.resolve(source).expect("Cannot find exercise id?"));

        let set_count = lift_infos.clone()
                .map(|lift_info| -> i32 {
                    use LiftSets::*;
                    match &lift_info.sets {
                        Weighted(sets) => sets.len(),
                        UnWeighted(sets) => sets.len(),
                    }
                    .try_into().unwrap()
                })
                .sum();
        let category_names: Vec<_> = {
            let names: HashSet<_> = lift_infos
                .flat_map(|lift_info| {
                    lift_info.lift_type_id.resolve(source).expect("Cannot find lift type id")
                        .categories.iter()
                        .map(|cat_id| 
                            cat_id.resolve(source).expect("Cannot find category")
                                .name.clone()
                        )
                })
                .collect();
            names.into_iter().collect()
        };

        Self {
            session_id: session_info.session_id.clone(),
            lift_info_ids: session_info.lift_info_ids.clone(),
            start: session_info.duration.start,
            end: session_info.duration.end,
            lift_count,
            set_count,
            category_names,
            time_delta_ms: session_info.duration.generate_duration().or(Some(TimeDelta::zero())).unwrap().num_milliseconds(),
        }
    }
}

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftUIInfo {
    exercise_id: ExerciseId,
    name: String,
    sets: LiftSets,
    active: bool,
}

impl LiftUIInfo {
    pub fn from_lift_info(lift_info: &LiftInfo, data_store: &DataStore) -> Self {
        let lift_type = lift_info.lift_type_id.resolve(data_store)
                .expect("Could not find lift type from lift type id during generation");
        // let lift_type =

        LiftUIInfoBuilder::default()
            .name(lift_type.name.clone())
            .sets(lift_info.sets.clone())
            .exercise_id(lift_info.exercise_id.clone())
            .active(false)
            .build().unwrap()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftUIInfoInput { pub lift_type_id: LiftTypeId } // It begins....