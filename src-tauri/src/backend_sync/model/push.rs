use serde::{Deserialize, Serialize};

use crate::data::RunId;

#[derive(Deserialize)]
pub struct PushResponse {
    pub upserted_ids: UpsertedIds,
}

#[derive(Deserialize)]
pub struct UpsertedIds {
    pub run_infos: Vec<RunId>,
}

#[derive(Serialize)]
pub struct PushRequest {
    pub upserts: Upserts,
}
#[derive(Serialize)]
pub struct Upserts { // Upserts for each table to make
    // sessions: Vec<SingleSessionUpsert>,
    pub run_infos: Vec<SingleRunInfoUpsert>,
}

#[derive(Serialize)]
pub struct SingleRunInfoUpsert {
    pub id: RunId,
    pub distance: Option<f64>,
}