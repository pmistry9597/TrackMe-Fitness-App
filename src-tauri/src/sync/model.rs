// This model file is specifically for local sqlite queries
// hence some code duplication may occur

use chrono::{DateTime, Utc};
use sqlx::prelude::FromRow;

use crate::data::{ExerciseId, LiftSetId, LiftTypeId, RunId, SessionId};

#[derive(Debug, FromRow)]
pub struct SessionLocalEntry {
    pub id: SessionId,
    pub notes: String,

    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,

    pub run_info_id: Option<RunId>,
    pub is_lift: bool,

    // pub sync_status: String,
}

#[derive(Debug, FromRow)]
pub struct RunInfoLocalEntry {
    pub id: RunId,
    pub distance: Option<f64>,
}

#[derive(Debug, FromRow)]
pub struct LiftInfoLocalEntry {
    pub id: ExerciseId,
    pub lift_type_id: LiftTypeId,
    pub session_id: SessionId,
}

#[derive(Debug, FromRow)]
pub struct LiftSetLocalEntry {
    pub id: LiftSetId,
    pub reps: i32,
    pub weight: Option<i32>,
    pub lift_info_id: ExerciseId,
    pub order_idx: i32,
}