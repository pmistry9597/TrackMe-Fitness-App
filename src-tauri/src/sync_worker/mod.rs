use std::{sync::Mutex, time};

use tauri::{AppHandle, Manager, State};
use tokio::sync::watch;

use crate::{app_data::{AppData, LoadedState}, backend_sync::model::{pull::PullRequest, push::PushResponse}, init::load_sessions, sync_worker::{aggregate::aggregate_pending_into_request, error::SyncCycleError, hash::perform_checksum_ops, sqlite::{mark_synced_items, remove_pending_deleted, replace_sessions}, track::track_anomalies}};

mod sqlite;
mod aggregate;
mod track;
mod error;
pub mod hash;

pub async fn run(app_handle: AppHandle, mut loaded_rx: watch::Receiver<LoadedState>) {
    while *loaded_rx.borrow() != LoadedState::Ready {
        if loaded_rx.changed().await.is_err() {
            log::warn!("Terminated background sync due to failure to wait on loaded state");
            return;
        }
    }

    log::info!("Initiating background syncing routine");

    let mut interval = tokio::time::interval(time::Duration::from_secs(10));
    loop {
        interval.tick().await;

        // run_sync_cycle(&app_handle).await;
        if let Err(err) = run_sync_cycle(&app_handle).await {
            err.log();
        }     
    }
}

async fn run_sync_cycle(app_handle: &AppHandle) -> Result<(), SyncCycleError> {
    // log::info!("New background sync cycle");
    let (pool, api_client) = {
        let app_data: State<Mutex<AppData>> = app_handle.state();
        let data = app_data.lock().unwrap();

        let pool = data.data_store.get().expect("Could not retrieve data store").get_syncer().get_sqlx_pool().clone();
        let api_client = data.api_client.get().expect("Could not get api client??").clone();

        (pool, api_client)
    };

    let Some(push_request) = aggregate_pending_into_request(&pool).await? else { return Ok(()) };

    let push_response = api_client.push(&push_request)
        .await
        .map_err(|err| SyncCycleError::ApiError(err))?;

    track_anomalies(&push_request, &push_response).await;

    let PushResponse {
            upserted_ids,
            deleted_ids,
            failed_ids,
            checksum: backend_checksum,
        } = push_response;

    mark_synced_items(upserted_ids, &pool).await?;
    remove_pending_deleted(deleted_ids, &pool).await?;
    
    // -------------- Checksum + pulling code
    // Perform checksum comparsion and later - pull tables from backend that mismatch
    let checksum = perform_checksum_ops(&pool).await?;

    fn check_table_checksum(local: &str, backend: &str, table_name: &str) -> bool {
        let result = local == backend;
        if result {
            log::info!("Checksum on {table_name} match: {} {}", local, backend);
        } else {
            log::info!("Checksum on {table_name} do NOT match: {} {}", local, backend);
        }
        result
    }

    let sessions_mismatches = !check_table_checksum(&checksum.sessions, &backend_checksum.sessions, "sessions");
    let run_infos_mismatches = !check_table_checksum(&checksum.run_infos, &backend_checksum.run_infos, "run_infos");
    let lift_infos_mismatches = !check_table_checksum(&checksum.lift_infos, &backend_checksum.lift_infos, "lift_infos");
    let lift_sets_mismatches = !check_table_checksum(&checksum.lift_sets, &backend_checksum.lift_sets, "lift_sets");

    let tables_requiring_resync: Vec<_> = [
            sessions_mismatches.then(|| "sessions"),
            run_infos_mismatches.then(|| "run_infos"),
            lift_infos_mismatches.then(|| "lift_infos"),
            lift_sets_mismatches.then(|| "lift_sets"),
        ]
        .into_iter()
        .flatten()
        .collect()
        ;

    let requires_resync = !tables_requiring_resync.is_empty();
    
    if requires_resync {
        let pull_request = PullRequest {
        table_names: tables_requiring_resync.into_iter()
            .map(|s| s.to_string())
            .collect(),
        };

        let pull_response = api_client.pull(&pull_request)
            .await
            .map_err(|err| SyncCycleError::ApiError(err))?;

        // Template for other tables
        if sessions_mismatches {
            match pull_response.sessions {
                Some(session_entries) => {
                    replace_sessions(session_entries, &pool).await ?;
                },
                None => log::error!("Mismatch in sessions checksum but backend did not send sessions"),
            } 
        }

        // This separation of locks and cloning of lift_types is to keep the resulting Future from this function thread safe.
        // One alternative was fine-grained locking for the DataStore to avoid the cloning but oh well \_O_/
        let lift_types = {
            let app_data: State<Mutex<AppData>> = app_handle.state();
            let data = app_data.lock().unwrap();
            let store = data.data_store.get().expect("Could not retrieve data_store?");
            store.get_lift_types().clone()
        };

        let user_data = load_sessions(&lift_types, &pool)
                .await
                .map_err(|err| SyncCycleError::ReplaceDataFromSQLError(err)) ?;

        {
            let app_data: State<Mutex<AppData>> = app_handle.state();
            let mut data = app_data.lock().unwrap();
            let store = data.data_store.get_mut().expect("Could not retrieve data_store?");
            store.replace_user_data(user_data);
        };
    }

    // Match bools required for above results:
    // - need to aggregate table_names for pull_request
    // - need to make right calls to call replaces on SQL 
    //      ==> cannot solely rely on response because we need to flag inconsistency from server
    // -------------- Checksum + pulling code

    Ok(())
}