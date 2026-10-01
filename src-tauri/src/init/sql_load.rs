mod lift_types_and_categories;
mod session;

pub use session::load_sessions;

use serde::Serialize;
use tauri::State;
use sqlx::{ SqlitePool };

use std::{path::PathBuf, sync::Mutex};
use crate::{app_data::AppData, data::DataStoreBuilder, init::sql_load::{lift_types_and_categories::{lift_categories_load, lift_types_load, link_lift_types_under_categories}}, sync::SyncerBuilder};

#[derive(Debug, Serialize, Clone)]
pub enum SQLLoadError {
    SQLxError(String),
    MissingEntry(String),
}
impl From<sqlx::Error> for SQLLoadError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err.to_string())
    }
}

pub async fn init_local_sql(storage_db_path: PathBuf) -> Result<SqlitePool, SQLLoadError> {
    log::info!("Connecting to local SQL db");
    let storage_db_path_url = format!("sqlite:{}?mode=rwc", storage_db_path.to_string_lossy());
    let pool = SqlitePool::connect(&storage_db_path_url).await?;
    Ok(pool)
}

pub async fn local_sql_load(pool: SqlitePool, app_data: State<'_, Mutex<AppData>>) -> Result<(), SQLLoadError> {
    log::info!("Loading from local SQL db");

    let (lift_types, lift_categories) = 
            tokio::try_join!(lift_types_load(&pool), lift_categories_load(&pool))?;

    let (lift_categories, lift_types) = 
        tokio::task::spawn_blocking(|| link_lift_types_under_categories(lift_categories, lift_types))
            .await.expect("Tokio should not fail here")?;

    let (session_infos, exercise_id_to_session, time_to_session, lift_infos, run_infos) = load_sessions(&lift_types, &pool).await?;

    let data = app_data.lock().unwrap();
    let data_store = DataStoreBuilder::default()
                .exercise_id_to_session(exercise_id_to_session)
                .time_to_session(time_to_session)
                .session_infos(session_infos)
                .lift_infos(lift_infos)
                .run_infos(run_infos)
                .lift_types(lift_types)
                .lift_categories(lift_categories)
                .username(None)
                .syncer(SyncerBuilder::default()
                    .pool(pool)
                    .build()
                    .unwrap())
                .build().expect("Couldn't build data store??");
    data.data_store.set(data_store).expect("Datastore should not fail to load structs already successfully created");
    // data.insert_data_store_entries(pool, session_infos, exercise_id_to_session, time_to_session, lift_infos, run_infos, lift_types, lift_categories);

    Ok(())
}