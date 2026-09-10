// This model file is specifically for local sqlite queries
// hence some code duplication may occur

use chrono::{DateTime, Utc};
use sqlx::prelude::FromRow;
use uuid::Uuid;

use crate::data::RunId;

#[derive(Debug, FromRow)]
pub struct SessionLocalEntry {
    id: Uuid,
    notes: String,

    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,

    run_info_id: Option<Uuid>,
    is_lift: bool,

    sync_status: String,
}

#[derive(Debug, FromRow)]
pub struct RunInfoLocalEntry {
    pub id: RunId,
    pub distance: Option<f64>,
}