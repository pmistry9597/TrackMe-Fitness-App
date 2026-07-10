use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::data::{DataStore, ExerciseId, LiftInfo, LiftSets, LiftTypeId, ResolveIdOnSource};

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftUIInfo {
    exercise_id: ExerciseId,
    name: String,
    sets: LiftSets,
    active: bool,
    lift_type_id: LiftTypeId,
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
            .lift_type_id(lift_info.lift_type_id)
            .build().unwrap()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftUIInfoInput { pub lift_type_id: LiftTypeId } // It begins....