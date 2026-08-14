mod lift_types_and_categories;

use tauri::State;
use sqlx::{ SqlitePool };

use std::{path::PathBuf, sync::Mutex};
use crate::{app_data::AppData, init::sql_load::lift_types_and_categories::{lift_categories_load, lift_types_load, link_lift_types_under_categories}};

#[derive(Debug)]
pub enum SQLLoadError {
    SQLxError(sqlx::Error),
    MissingEntry(String),
}
impl From<sqlx::Error> for SQLLoadError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err)
    }
}

pub async fn local_sql_load(app_data: State<'_, Mutex<AppData>>, storage_db_path: PathBuf) -> Result<(), SQLLoadError> {
    log::info!("Loading from local SQL db");
    let storage_db_path_url = format!("sqlite:{}?mode=rw", storage_db_path.to_string_lossy());
    let pool = SqlitePool::connect(&storage_db_path_url).await?;
    // let pool = SqlitePool::connect("sqlite:storage.db?mode=rw").await?;

    let (lift_types, lift_categories) = 
            tokio::try_join!(lift_types_load(&pool), lift_categories_load(&pool))?;

    let (lift_categories, lift_types) = 
        tokio::task::spawn_blocking(|| link_lift_types_under_categories(lift_categories, lift_types))
            .await.expect("Tokio should not fail here")?;

    // NOTE: load above two maps here
    let mut data = app_data.lock().unwrap();
    data.test_data_store_new_entries(lift_types, lift_categories);
    // data.dummy_data_store();

    Ok(())
}