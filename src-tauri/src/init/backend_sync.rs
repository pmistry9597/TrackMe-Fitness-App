use std::sync::Mutex;

use serde::Serialize;
use sqlx::SqlitePool;
use tauri::State;

use crate::{app_data::AppData, backend_sync::{ApiClient, LiftingTypesResponse, error::ApiError}};

#[derive(Debug, Serialize)]
pub enum BackendSyncError {
    ApiError(ApiError),
    SQLxError(String),
}
impl From<sqlx::Error> for BackendSyncError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err.to_string())
    }
}

pub async fn init_backend_sync(pool: &SqlitePool, app_data: State<'_, Mutex<AppData>>) -> Result<(), BackendSyncError> {
    log::info!("Creating backend client");
    let client = ApiClient::new("http://localhost:6000");

    log::info!("Retrieving all lift types");
    let response = client.get_all_lifting_types()
        .await
        .map_err(|e| BackendSyncError::ApiError(e))?;

    let table_state = check_existing_tables(&pool).await?;

    // We replace everything if local sqlite appears to miss any tables
    if let TableState::SomeExist(existing) = table_state {
        replace_local_data(existing, pool, response).await?;
    }

    let data = app_data.lock().unwrap();
    data.api_client.set(client)
        .expect("Should not fail to set api client on app data");

    Ok(())
}

enum TableState {
    AllExist, // Means no replacing required
    SomeExist(Vec<String>), // Must delete these tables and rewrite
}

async fn check_existing_tables(pool: &SqlitePool) -> Result<TableState, sqlx::Error> {
    let expected = [ // This order is extremely critical! Allows to pass FK constraint.
        "sessions",
        "lift_infos",
        "lift_sets",
        "run_infos",

        "lift_category_hierarchy",
        "lift_type_categories",
        "lift_types",
        "lift_categories",
    ];

    let existing: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table'"
    )
    .fetch_all(pool)
    .await?;

    // println!("Existing tables: {:?}", existing);

    // let existing: Vec<String> = expected
    //     .iter()
    //     .filter(|t| !existing.iter().any(|e| e == *t))
    //     .map(|t| t.to_string())
    //     .collect();

    let table_state = 
        if existing.len() == expected.len() {
            TableState::AllExist
        } else 
        {
            let existing_in_order = expected.iter()
                .filter(|e| existing.iter().any(|s| s == *e))
                .map(|s| s.to_string())
                .collect();
            TableState::SomeExist(existing_in_order)
        }
        ;

    Ok(table_state)
}

async fn replace_local_data(
    existing: Vec<String>,
    pool: &SqlitePool,
    data: LiftingTypesResponse,
) -> Result<(), sqlx::Error> {
    log::info!("Replacing lifting types entries in local sqlite");
    let mut tx = pool.begin().await?;

    for existing_table in existing.iter() {
        sqlx::query(&format!("DELETE FROM {existing_table}"))
            .execute(&mut *tx)
            .await?;
    }

    for entry in &data.lift_categories {
        sqlx::query(
            "INSERT INTO lift_categories (id, name) VALUES (?, ?)",
        )
        .bind(entry.id)
        .bind(&entry.name)
        .execute(&mut *tx)
        .await?;
    }

    for entry in &data.lift_types {
        sqlx::query(
            "INSERT INTO lift_types (id, name, is_weighted) VALUES (?, ?, ?)",
        )
        .bind(entry.id)
        .bind(&entry.name)
        .bind(entry.is_weighted)
        .execute(&mut *tx)
        .await?;
    }

    for entry in &data.lift_category_hierarchy {
        sqlx::query(
            "INSERT INTO lift_category_hierarchy (ancestor_id, descendant_id) VALUES (?, ?)",
        )
        .bind(entry.ancestor_id)
        .bind(entry.descendant_id)
        .execute(&mut *tx)
        .await?;
    }

    for entry in &data.lift_type_categories {
        sqlx::query(
            "INSERT INTO lift_type_categories (lift_type_id, lift_category_id) VALUES (?, ?)",
        )
        .bind(entry.lift_type_id)
        .bind(entry.lift_category_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}