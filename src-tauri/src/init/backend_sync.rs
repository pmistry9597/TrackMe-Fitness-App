use serde::Serialize;
use sqlx::SqlitePool;

use crate::backend_sync::{ApiClient, LiftingTypesResponse, error::ApiError};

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

pub async fn run_backend_sync(pool: &SqlitePool) -> Result<(), BackendSyncError> {
    // TODO:
    //      - Fill persistent storage with lifting types
    //      - Load ApiClient into app state
    log::info!("Creating backend client");
    let client = ApiClient::new("http://localhost:6000");

    log::info!("Retrieving all lift types");
    let response = client.get_all_lifting_types()
        .await
        .map_err(|e| BackendSyncError::ApiError(e))?;


    replace_local_data(pool, response).await?;

    Ok(())
}

async fn replace_local_data(
    pool: &SqlitePool,
    data: LiftingTypesResponse,
) -> Result<(), sqlx::Error> {
    log::info!("Replacing lifting types entries in local sqlite");
    let mut tx = pool.begin().await?;

    // Deleting all user data because of referencing
    //      - in future we shouldn't be doing this!

    sqlx::query("DELETE FROM lift_infos").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM lift_sets").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM run_infos").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM sessions").execute(&mut *tx).await?;

    sqlx::query("DELETE FROM lift_type_categories").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM lift_category_hierarchy").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM lift_types").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM lift_categories").execute(&mut *tx).await?;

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