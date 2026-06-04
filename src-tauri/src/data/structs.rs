use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::data::{LiftSets};
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct ExerciseId(pub Uuid);
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct LiftTypeId(pub Uuid);

#[derive(Clone)]
pub struct LiftType {
    pub lift_type_id: LiftTypeId,
    pub name: String,
    pub is_weighted: LiftIsWeighted,
}

#[derive(Clone)]
pub enum LiftIsWeighted {
    Weighted,
    UnWeighted,
}

#[derive(Clone)]
pub struct LiftInfo {
    pub exercise_id: ExerciseId,
    pub lift_type_id: LiftTypeId,
    pub sets: LiftSets,
}

impl LiftInfo {
    // May move this to wherever data is stored, as may need to pull information from other structs based on Uuid.
    pub fn from_lift_type(new_exercise_id: ExerciseId, lift_type: &LiftType) -> LiftInfo {
        let lift_sets: LiftSets = match lift_type.is_weighted {
            LiftIsWeighted::Weighted => LiftSets::Weighted(vec![]),
            LiftIsWeighted::UnWeighted => LiftSets::UnWeighted(vec![]),
        };

        Self { 
            exercise_id: new_exercise_id, 
            lift_type_id: lift_type.lift_type_id, 
            sets: lift_sets,
        }
    }
}