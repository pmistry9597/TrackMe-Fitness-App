use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{ DateTime, TimeDelta, Utc };

use crate::data::{LiftSets};
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug, sqlx::prelude::Type, sqlx::prelude::FromRow)]
#[sqlx(transparent)]
pub struct ExerciseId(pub Uuid);
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug, sqlx::prelude::Type, sqlx::prelude::FromRow)]
#[sqlx(transparent)]
pub struct RunId(pub Uuid);
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug, sqlx::prelude::Type)]
#[sqlx(transparent)]
pub struct LiftTypeId(pub Uuid);
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug, sqlx::prelude::Type, sqlx::prelude::FromRow)]
#[sqlx(transparent)]
pub struct SessionId(pub Uuid);

// Only relevant for sql syncing purposes
#[derive(Debug, Serialize, Deserialize, sqlx::prelude::Type, sqlx::prelude::FromRow)]
#[sqlx(transparent)]
pub struct LiftSetId(pub Uuid);

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Duration {
    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,
}
impl Duration {
    pub fn generate_timedelta(&self) -> Option<TimeDelta> {
        match (self.start, self.end) {
            (None, None) | (None, Some(_)) | (Some(_), None) => None,
            (Some(start_time), Some(end_time)) => {
                Some(end_time - start_time)
            },
        }
    }
}

// Categories section
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct LiftCategoryId(pub Uuid);

#[derive(Debug, Clone)]
pub enum CategoryMember<L> {
    AnotherCategory(LiftCategoryId),
    Leaf(L),
}

#[derive(Debug, Clone)]
pub struct Category<L> {
    pub category_id: LiftCategoryId,
    // pub member_ofs: Vec<LiftCategoryId>,
    pub members: Vec<CategoryMember<L>>,
    pub name: String,
}

pub type LiftCategory = Category<LiftTypeId>;
// End of Categories section

#[derive(Clone, Debug)]
pub struct LiftType {
    pub lift_type_id: LiftTypeId,
    pub name: String,
    pub is_weighted: LiftIsWeighted,
    pub categories: Vec<LiftCategoryId>,
}

#[derive(Clone, Debug)]
pub enum LiftIsWeighted {
    Weighted,
    UnWeighted,
}

#[derive(Clone, Debug)]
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