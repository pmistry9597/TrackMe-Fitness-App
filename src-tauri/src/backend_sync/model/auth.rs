use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct TokenIssueResponse {
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct TokenIssueRequest {
    pub user_id: Uuid,
}