use serde::Serialize;

use crate::data::{SessionDateTime};

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiftTrendUIInfo {
    pub name: String,
    // pub lift_instance_meta_info: Option<LiftInstanceMetaInfo>,
}

// #[derive(Debug, Serialize, Clone)]
// #[serde(rename_all = "camelCase")]
// pub struct LiftInstanceMetaInfo {
//     pub exercise_id: ExerciseId,
//     pub session_datetime: SessionDateTime,
// }

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiftInstanceInfo {
    pub content: Option<LiftInstanceContent>,

    pub has_prev: bool,
    pub has_next: bool,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiftInstanceContent {
    pub lift_sets: Vec<GenericLiftSetUI>,
    pub weighted: bool,
    pub session_datetime: SessionDateTime,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GenericLiftSetUI {
    pub reps: i32,
    pub weight_lb: Option<i32>,
}