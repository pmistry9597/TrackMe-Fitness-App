use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

use crate::{data::{ExerciseId, LiftSetId, LiftTypeId, RunId, SessionId}, sync_worker::hash::CheckSum};

// This file should follow the backend's model module for push quite closely
//  - main differences are in the derive macro -> ie. what is serialized by backend is transmitted and needs to be deserialized here

#[derive(Deserialize)]
pub struct PushResponse {
    pub upserted_ids: UpsertedIds,
    pub deleted_ids: DeleteIds,
    pub failed_ids: FailedIds,

    pub checksum: CheckSum,
}

#[derive(Deserialize)]
pub struct UpsertedIds {
    pub lift_sets: Vec<LiftSetId>,
    pub lift_infos: Vec<ExerciseId>,
    pub run_infos: Vec<RunId>,
    pub sessions: Vec<SessionId>,
}

#[derive(Serialize)]
pub struct PushRequest {
    pub upserts: Upserts,
    pub delete_ids: DeleteIds,
}

#[derive(Serialize)]
pub struct Upserts { // Upserts for each table to make
    pub lift_sets: Vec<SingleLiftSetUpsert>,
    pub lift_infos: Vec<SingleLiftInfoUpsert>,
    pub run_infos: Vec<SingleRunInfoUpsert>,
    pub sessions: Vec<SingleSessionUpsert>,
}

#[derive(Serialize, Deserialize)]
pub struct DeleteIds { // Upserts for each table to make
    pub lift_sets: Vec<LiftSetId>,
    pub lift_infos: Vec<ExerciseId>,
    pub run_infos: Vec<RunId>,
    pub sessions: Vec<SessionId>,
}

#[derive(Deserialize)]
pub struct FailedIds {
    pub run_infos: Vec<RunId>,
    pub sessions: Vec<SessionId>,
    pub lift_sets: Vec<LiftSetId>,
    pub lift_infos: Vec<ExerciseId>,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct RunInfoRow {
    pub id: RunId,
    pub distance: Option<f64>,
}
pub type SingleRunInfoUpsert = RunInfoRow;

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct SessionRow {
    pub id: SessionId,
    pub notes: String,

    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,

    pub run_info_id: Option<RunId>,
    pub is_lift: bool,
}
pub type SingleSessionUpsert = SessionRow;

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct LiftInfoRow {
    pub id: ExerciseId,
    pub lift_type_id: LiftTypeId,
    pub session_id: SessionId,
}

pub type SingleLiftInfoUpsert = LiftInfoRow;

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct LiftSetRow {
    pub id: LiftSetId,
    pub reps: i32,
    pub weight: Option<i32>,
    pub lift_info_id: ExerciseId,
    pub order_idx: i32,
}

pub type SingleLiftSetUpsert = LiftSetRow;

// pub type LiftSetByInfoIdOrder = (ExerciseId, i32);