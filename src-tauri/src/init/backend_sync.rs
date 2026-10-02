use std::sync::Mutex;

use serde::Serialize;
use tauri::State;

use crate::{app_data::AppData, backend_sync::ApiClient};

#[derive(Debug, Serialize)]
pub enum BackendSyncError {
    // ApiError(ApiError, String),
    SQLxError(String),
}
impl From<sqlx::Error> for BackendSyncError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err.to_string())
    }
}

pub async fn init_backend_sync(app_data: State<'_, Mutex<AppData>>) -> Result<(), BackendSyncError> {
    log::info!("Creating backend client");

    let client = ApiClient::new("https://trackme-backend.preetmistry.ca");

    let data = app_data.lock().unwrap();
    data.api_client.set(client)
        .expect("Should not fail to set api client on app data");

    Ok(())
}