use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type ExerciseId = Uuid;

// Each menu item has data which the UI uses to either: fetch another menu or execute an action.
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum MenuItem {
    #[serde(rename_all = "camelCase")]
    NewMenu{ menu_key: String },
    #[serde(rename_all = "camelCase")]
    Action{ lift_name: String }, // Like leaf in a menu hierarchy, menu selection is done here and an action is executed.
}

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftInfo {
    pub exercise_id: Uuid,
    name: String,
    sets: LiftSets,
    active: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftInfoInput {
    name: String,
    sets: LiftSets,
    active: bool,
}

impl LiftInfoInput {
    pub fn build(self, exercise_id: Uuid) -> LiftInfo {
        LiftInfo { exercise_id, name: self.name, sets: self.sets, active: self.active }
    }
}

impl LiftInfo {
    pub fn add_sets(&mut self, new_sets: LiftSets) -> Result<(), ()> {
        use LiftSets::*;
        match (&mut self.sets, new_sets) {
            (Weighted(ref mut set_vec), Weighted(new_set_vec)) => {
                set_vec.extend(new_set_vec.into_iter());
                Ok(())
            },
            (UnWeighted(ref mut set_vec), UnWeighted(new_set_vec)) => {
                set_vec.extend(new_set_vec.into_iter());
                Ok(())
            },
            _ => Err(())
        }
    }

    pub fn update_sets(&mut self, updated_sets: LiftSets) -> Result<(), String> {
        use LiftSets::*;
        match (&mut self.sets, updated_sets) {
            (Weighted(ref mut set_vec), Weighted(updated_set_vec)) => {
                *set_vec = updated_set_vec;
                Ok(())
            },
            (UnWeighted(ref mut set_vec), UnWeighted(updated_set_vec)) => {
                *set_vec = updated_set_vec;
                Ok(())
            },
            _ => Err("Weighted lift set type does not match".into())
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum LiftSets {
    Weighted(Vec<LiftSetWeighted>),
    UnWeighted(Vec<LiftSetUnWeighted>),
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftSetWeighted {
    reps: i32,
    weight_lb: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftSetUnWeighted {
    reps: i32
}