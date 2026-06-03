use derive_builder::Builder;
use serde::{Deserialize, Serialize};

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