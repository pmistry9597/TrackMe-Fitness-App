use crate::backend_sync::error::ApiError;

#[derive(Debug)]
pub enum SyncCycleError {
    SQLxError(String),
    ApiError(ApiError),
    HashError(String),
}

impl SyncCycleError {
    pub fn log(self: Self) {
        let log_msg = match self {
            Self::ApiError(err) => {
                format!("Api Error during sync cycle: {:?}", err)
            },
            Self::SQLxError(err_msg) => {
                format!("SQLx Error during sync cycle: {err_msg}")
            },
            Self::HashError(err_msg) => {
                format!("Hash Error during sync cycle: {err_msg}")
            },
        };
        log::error!("{log_msg}");
    }
}

pub type SyncCycleResult<T> = Result<T, SyncCycleError>;