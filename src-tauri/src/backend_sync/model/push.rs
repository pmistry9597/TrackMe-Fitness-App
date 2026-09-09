use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct PushResponse {
    pub upserted_ids: UpsertedIds,
}

#[derive(Deserialize)]
pub struct UpsertedIds {
    pub run_infos: Vec<Uuid>,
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
    pub id: Uuid,
    pub distance: Option<f64>,
}