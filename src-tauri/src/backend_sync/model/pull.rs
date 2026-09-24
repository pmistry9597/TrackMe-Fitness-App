use serde::{Deserialize, Serialize};

use crate::backend_sync::model::push::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow};

#[derive(Serialize)]
pub struct PullRequest {
    pub table_names: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct PullResponse {
    pub sessions: Option<Vec<SessionRow>>,
    pub run_infos: Option<Vec<RunInfoRow>>,
    pub lift_infos: Option<Vec<LiftInfoRow>>,
    pub lift_sets: Option<Vec<LiftSetRow>>,
}