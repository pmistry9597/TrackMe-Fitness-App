use std::{collections::HashMap, sync::Mutex, time::Duration};

use ::futures::{StreamExt, TryStreamExt, stream};
use serde::Serialize;
use sqlx::SqlitePool;
use tauri::State;

use crate::{app_data::AppData, backend_sync::{ApiClient, error::ApiError, model::lifting_types::LiftingTypesResponse}};

#[derive(Debug, Serialize)]
pub enum BackendSyncError {
    ApiError(ApiError, String),
    SQLxError(String),
}
impl From<sqlx::Error> for BackendSyncError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err.to_string())
    }
}

pub async fn init_backend_sync(pool: &SqlitePool, app_data: State<'_, Mutex<AppData>>) -> Result<(), BackendSyncError> {
    log::info!("Creating backend client");

    let client = ApiClient::new("http://192.168.1.14:6000");

    // let client = {
    //     let mut client = ApiClient::new("http://192.168.1.14:6000");
    //     // TODO: remove this when login added!
    //     //      => tho you probably want to reuse this retry for logins!
    //     let mut attempt_no = 1;
    //     loop {
    //         let token_result = client.get_new_token().await;
    //         if let Err(ApiError::Network(ref err)) = token_result {
    //             log::warn!("Failure on network for token retrieval on attempt {}: error {:?}", attempt_no, err);
    //         } else {
    //             break token_result.map_err(|err| {
    //                 let msg = err.to_string();
    //                 (err, msg)
    //             });
    //         }
    //         if attempt_no >= 5 {
    //             let err_msg = format!("Terminating attempts to connect to api - final result {:?}", token_result);
    //             log::error!("{}", err_msg);
    //             break token_result.map_err(|err| (err, err_msg));
    //         }
    //         attempt_no += 1;
    //         tokio::time::sleep(Duration::from_secs(2)).await;
    //     }.map_err(|(err, msg)| BackendSyncError::ApiError(err, msg)) ?;
        
    //     client
    // };
    
    // let table_state = check_existing_tables(&pool).await?;

    // // We replace everything if local sqlite appears to miss any tables
    // if let TableState::IncompleteSoReplace(existing_tables) = table_state {
    //     log::info!("Retrieving all lift types from backend");
    //     let response_result = client.get_all_lifting_types()
    //         .await;

    //     if let Ok(response) = response_result {
    //         replace_local_data(existing_tables, pool, response).await?;
    //     } else {
    //         log::warn!("Retrieval from backend failed: {:?}", response_result);
    //     }
    // }

    let data = app_data.lock().unwrap();
    data.api_client.set(client)
        .expect("Should not fail to set api client on app data");

    Ok(())
}

enum TableState {
    TypesExist, // No replacing of data required
    IncompleteSoReplace(Vec<String>), // All data to delete
}

async fn check_existing_tables(pool: &SqlitePool) -> Result<TableState, sqlx::Error> {
    let tables: Vec<String> = [ // This order is extremely critical! Allows to pass FK constraint.
        "sessions",
        "lift_infos",
        "lift_sets",
        "run_infos",

        "lift_category_hierarchy",
        "lift_type_categories",
        "lift_types",
        "lift_categories",
    ].into_iter().map(|s| s.to_string()).collect();
    let type_tables: Vec<String> = [
        "lift_category_hierarchy",
        "lift_type_categories",
        "lift_types",
        "lift_categories",
    ].into_iter().map(|s| s.to_string()).collect();
    
    let counts = stream::iter(tables.clone())
        // .map(|table_name| table_name.to_string())
        .map(|table_name| async move {
            let count_result: Result<i32, _> = sqlx::query_scalar(
                    &format!("SELECT COUNT(*) FROM {}", table_name)
                )
                .fetch_one(pool)
                .await;
            (table_name, count_result)
        })
        .buffer_unordered(5)
        .map(|(table_name, count_result)| {
            let count = count_result?;
            Ok::<_, sqlx::Error>((table_name, count))
        })
        .try_collect::<HashMap<String, i32>>()
        .await?;
    
    let nonzero_counts: HashMap<String, i32> = counts.into_iter()
        .filter_map(|(table_name, count)| {
            if count == 0 {
                None
            } else {
                Some((table_name, count))
            }
        })
        .collect();

    // println!("nonzero counts: {:?}", nonzero_counts);
    // println!("type tables: {:?}", type_tables);

    // Considered "complete" if all local lift type tables have data in them
    let type_tables_complete = !type_tables.iter()
        .map(|type_table_name| {
            // nonzero_counts.iter().all(|(table_name, _count)| *table_name != *type_table_name)
            !nonzero_counts.contains_key(type_table_name)
        })
        .any(|x| x);

    if type_tables_complete {
        Ok(TableState::TypesExist)
    } else {
        Ok(TableState::IncompleteSoReplace(nonzero_counts.into_iter().map(|(name, _count)| name).collect()))
    }
}

async fn replace_local_data(
        existing: Vec<String>,
        pool: &SqlitePool,
        data: LiftingTypesResponse,
    ) -> Result<(), sqlx::Error> 
{
    log::info!("Replacing lifting types entries in local sqlite");
    let mut tx = pool.begin().await?;

    // println!("Existing tables: {:?}", existing);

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