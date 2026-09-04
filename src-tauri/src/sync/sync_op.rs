use crate::sync::Syncer;

pub trait SyncOperation : Sized {
    async fn logging_msg(&self) -> &str;

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError>;

    async fn execute(self, syncer: &Syncer) -> Result<(), SyncError> { // This is what will actually be called downstream
        log::info!("Sync operation: {}", self.logging_msg().await);

        let result = self.execute_local(syncer).await;

        if let Err(ref err) = result {
            log::error!("Error during sync operation: {:?}", err);
        }
        result
        // we may put network syncing here
    }
}

#[derive(Debug)]
pub enum SyncError {
    SQLxError(String),
}
impl From<sqlx::Error> for SyncError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err.to_string())
    }
}
impl From<SyncError> for String {
    fn from(value: SyncError) -> Self {
        use SyncError::*;
        match value {
            SQLxError(msg) => format!("SyncError: SQLxError: {}", msg),
        }
    }
}