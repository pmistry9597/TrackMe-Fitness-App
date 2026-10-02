use std::{sync::Mutex, time};

use futures::FutureExt;
use tauri::{AppHandle, Manager, State};
use tokio::sync::watch;

use crate::{app_data::{AppData, LoadedState}, backend_sync::model::{checksum::CheckSumResponse, push::PushResponse}, sync_worker::{aggregate::aggregate_pending_into_request, error::SyncCycleError, guarding::{SyncCycleCompleted, SyncGuard, TriggerSyncCycle}, sqlite::{mark_synced_items, remove_pending_deleted}, sync_from_backend::pull_if_checksum_mismatch, track::track_anomalies}};

mod sqlite;
mod aggregate;
mod track;
mod error;
mod sync_from_backend;
pub mod guarding;
pub mod hash;

pub async fn run(app_handle: AppHandle, mut loaded_rx: watch::Receiver<LoadedState>) {
    while *loaded_rx.borrow() != LoadedState::Ready {
        if loaded_rx.changed().await.is_err() {
            log::warn!("Terminated background sync due to failure to wait on loaded state");
            return;
        }
    }

    log::info!("Initiating background syncing routine");

    let trigger_cycle = app_handle.state::<TriggerSyncCycle>();
    let mut interval = tokio::time::interval(time::Duration::from_secs(10));
    loop {
        if let Err(err) = run_sync_cycle(&app_handle).await {
            err.log();
        }

        futures::select! {
            _res = trigger_cycle.0.notified().fuse() => {
                interval.reset_immediately();
            }
            _res = interval.tick().fuse() => {}
            _res = loaded_rx.changed().fuse() => {
                while *loaded_rx.borrow() != LoadedState::Ready {
                    log::info!("Pausing background sync");
                    if loaded_rx.changed().await.is_err() {
                        log::warn!("Terminated background sync due to failure to wait on loaded state");
                        return;
                    }
                }
                log::info!("Resuming background sync");
                interval.reset_immediately();
            }
        }
    }
}

async fn run_sync_cycle(app_handle: &AppHandle) -> Result<(), SyncCycleError> {
    let trigger_cycle_completed = app_handle.state::<SyncCycleCompleted>();
    let _notif_guard = trigger_cycle_completed.notify_guard();

    let sync_guard = app_handle.state::<SyncGuard>().clone();
    let _guard = sync_guard.0.lock().await;

    // log::info!("New background sync cycle");
    let (pool, api_client) = {
        let app_data: State<Mutex<AppData>> = app_handle.state();
        let data = app_data.lock().unwrap();

        let pool = data.data_store.get().expect("Could not retrieve data store").get_syncer().get_sqlx_pool().clone();
        let api_client = data.api_client.get().expect("Could not get api client??").clone();

        (pool, api_client)
    };

    let Some(push_request) = aggregate_pending_into_request(&pool).await? else { 
        let CheckSumResponse { checksum: backend_checksum } = api_client.get_checksum()
            .await
            .map_err(|err| SyncCycleError::ApiError(err)) ?;
        pull_if_checksum_mismatch(&api_client, app_handle, backend_checksum, &pool).await ?;
        return Ok(())
    };

    let push_response = api_client.push(&push_request)
        .await
        .map_err(|err| SyncCycleError::ApiError(err)) ?;

    track_anomalies(&push_request, &push_response).await;

    let PushResponse {
            upserted_ids,
            deleted_ids,
            failed_ids: _,
            checksum: backend_checksum,
        } = push_response;
    
    mark_synced_items(upserted_ids, &pool).await ?;
    remove_pending_deleted(deleted_ids, &pool).await ?;
    
    pull_if_checksum_mismatch(&api_client, app_handle, backend_checksum, &pool).await ?;

    Ok(())
}