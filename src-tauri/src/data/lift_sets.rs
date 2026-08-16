use derive_builder::Builder;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum LiftSets {
    Weighted(Vec<LiftSetWeighted>),
    UnWeighted(Vec<LiftSetUnWeighted>),
}

impl LiftSets {
    pub fn len(&self) -> usize {
        match self {
            Self::UnWeighted(sets) => { sets.len() },
            Self::Weighted(sets) => { sets.len() },
        }
    }

    // Checks if mismatching types from added sets.
    pub fn add(&mut self, new_sets: LiftSets) -> Result<(), ()> {
        use LiftSets::*;
        match (self, new_sets) {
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

    // Checks if mismatching types from updating sets (otherwise you could just reassign the variable).
    pub fn update(&mut self, replacing_sets: LiftSets) -> Result<(), ()> {
        use LiftSets::*;
        match (&self, &replacing_sets) {
            (Weighted(_), Weighted(_)) => {
                *self = replacing_sets;
                Ok(())
            },
            (UnWeighted(_), UnWeighted(_)) => {
                *self = replacing_sets;
                Ok(())
            },
            _ => Err(())
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftSetWeighted {
    pub reps: i32,
    pub weight_lb: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftSetUnWeighted {
    pub reps: i32
}