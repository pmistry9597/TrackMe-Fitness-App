use uuid::Uuid;

use crate::{lift_sets::LiftSets, ui_structs::{LiftInfo, LiftInfoBuilder}};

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
    // Building to LiftInfo will likely change to a non UI form that doesn't store the name
    pub fn make_instance(&self, new_uuid: Uuid) -> LiftInfo {
        let lift_sets: LiftSets = match self.is_weighted {
            LiftIsWeighted::Weighted => LiftSets::Weighted(vec![]),
            LiftIsWeighted::UnWeighted => LiftSets::UnWeighted(vec![]),
        };
        LiftInfoBuilder::default()
            .name(self.name.clone())
            .sets(lift_sets)
            .exercise_id(new_uuid)
            .active(false)
            .build().unwrap()
    }
}