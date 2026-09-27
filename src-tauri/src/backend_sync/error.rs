use serde::Serialize;

#[derive(Debug, thiserror::Error, Serialize)]
pub enum ApiError {
    #[error("Network error: {0}")]
    Network(#[serde(skip)] reqwest::Error) ,
    #[error("Server returned {status}: {body}")]
    Http { status: u16, body: String },

    #[error("Not authed")]
    NoToken,
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        ApiError::Network(e)
    }
}

pub type ApiResult<T> = Result<T, ApiError>;