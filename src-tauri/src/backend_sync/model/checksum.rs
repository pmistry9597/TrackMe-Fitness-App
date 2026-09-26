use serde::Deserialize;

use crate::sync_worker::hash::CheckSum;

#[derive(Debug, Deserialize)]
pub struct CheckSumResponse {
    pub checksum: CheckSum,
}