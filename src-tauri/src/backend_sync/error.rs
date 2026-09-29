use reqwest::StatusCode;
use serde::Serialize;

#[derive(Debug, thiserror::Error, Serialize)]
pub enum ApiError {
    #[error("Unknown error: {0}")]
    Unknown(String),

    #[error("Forbidden error: {0}")]
    Forbidden(String),

    #[error("Unauthorized error: {0}")]
    Unauthorized(String),

    #[error("Not found error: {0}")]
    NotFound(String),

    #[error("Timeout error: {0}")]
    Timeout(#[serde(skip)] reqwest::Error),

    #[error("Connection failed error: {0}")]
    ConnectionFailed(#[serde(skip)] reqwest::Error),

    #[error("Server returned {status}: {body}")]
    Http { status: u16, body: String },

    #[error("Not authed")]
    NoToken,
}

impl From<reqwest::Error> for ApiError {
    fn from(err: reqwest::Error) -> Self {
        // ApiError::Network(e)
        if let Some(status) = err.status() {
            match status {
                StatusCode::NOT_FOUND => Self::NotFound(err.to_string()),
                StatusCode::UNAUTHORIZED => Self::Unauthorized(err.to_string()),
                StatusCode::FORBIDDEN => Self::Forbidden(err.to_string()),
                _ => Self::Unknown(err.to_string()),
            }
        } else if err.is_timeout() {
            Self::Timeout(err)
        } else if err.is_connect() {
            Self::ConnectionFailed(err)
        } else {
            Self::Unknown(err.to_string())
        }
    }
}

pub type ApiResult<T> = Result<T, ApiError>;