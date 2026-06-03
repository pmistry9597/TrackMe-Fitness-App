use uuid::Uuid;

use crate::data::{LiftUIInfo, LiftUIInfoBuilder, LiftSets};

pub type LiftTypeId = Uuid;

pub struct LiftType {
    pub lift_type_id: LiftTypeId,
    pub name: String,
    pub is_weighted: LiftIsWeighted,
}

pub enum LiftIsWeighted {
    Weighted,
    UnWeighted,
}

impl LiftType {
    // Building to LiftUIInfo will likely change to a non UI form that doesn't store the name
    pub fn make_instance(&self, new_uuid: Uuid) -> LiftUIInfo {
        let lift_sets: LiftSets = match self.is_weighted {
            LiftIsWeighted::Weighted => LiftSets::Weighted(vec![]),
            LiftIsWeighted::UnWeighted => LiftSets::UnWeighted(vec![]),
        };
        LiftUIInfoBuilder::default()
            .name(self.name.clone())
            .sets(lift_sets)
            .exercise_id(new_uuid)
            .active(false)
            .build().unwrap()
    }
}