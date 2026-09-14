use std::{sync::Mutex, time};

use tauri::{AppHandle, Manager, State};
use tokio::sync::watch;

use crate::{app_data::{AppData, LoadedState}, backend_sync::{error::ApiError, model::push::{DeleteIds, PushRequest, PushResponse, SingleRunInfoUpsert, SingleSessionUpsert, Upserts}}, sync_worker::sqlite::{mark_run_infos_as_synced, mark_sessions_as_synced, pull_delete_pending_run_infos, pull_delete_pending_sessions, pull_pending_run_infos, pull_pending_sessions}};

mod sqlite;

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
            log::error!("Error during sync cycle: {:?}", err);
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

    let pending_sessions = pull_pending_sessions(&pool).await?; 
    let pending_run_infos = pull_pending_run_infos(&pool).await?;

    let pending_delete_run_info_ids = pull_delete_pending_run_infos(&pool).await?;
    let pending_delete_session_ids = pull_delete_pending_sessions(&pool).await?;

    let total_deleted = pending_delete_run_info_ids.len() + pending_delete_session_ids.len();
    let total_updated = pending_run_infos.len() + pending_sessions.len();
    let total_modified = total_deleted + total_updated;
    
    if total_modified == 0 {
        // log::info!("No entities pending update - skipping sync cycle");
        return Ok(())
    }

    log::info!("Total entity count pending update: {}, run info count: {}, session info count: {}", 
        total_updated,
        pending_run_infos.len(),
        pending_sessions.len(),
    );
    log::info!("Total entity count pending delete: {}, run info count: {}, session info count: {}", 
        total_deleted,
        pending_delete_run_info_ids.len(),
        pending_delete_session_ids.len(),
    );
    log::info!("Total modified pending: {total_modified}");

    let push_request = PushRequest {
        upserts: Upserts {
            run_infos: pending_run_infos.into_iter()
                .map(|info| SingleRunInfoUpsert {
                    id: info.id,
                    distance: info.distance,
                })
                .collect(),
            sessions: pending_sessions.into_iter()
                .map(|session| SingleSessionUpsert {
                    id: session.id,
                    notes: session.notes,
                    start: session.start,
                    end: session.end,
                    run_info_id: session.run_info_id,
                    is_lift: session.is_lift,
                })
                .collect(),
        },
        delete_ids: DeleteIds {
            run_infos: pending_delete_run_info_ids,
            sessions: pending_delete_session_ids,
        },
    };

    let push_response = api_client.push(&push_request)
        .await
        .map_err(|err| SyncCycleError::ApiError(err))?;

    track_inconsistencies(&push_request, &push_response).await;

    mark_run_infos_as_synced(push_response.upserted_ids.run_infos, &pool).await?;
    mark_sessions_as_synced(push_response.upserted_ids.sessions, &pool).await?;

    // TODO: mark all successful ids in response as sync_status = 'synced' in sqlite

    Ok(())
}

async fn track_inconsistencies(push_request: &PushRequest, push_response: &PushResponse) {
    let request_upserts = &push_request.upserts;
    let response_upserted = &push_response.upserted_ids;

    fn compare_upsert_count_sent_vs_succeeded(sent_count: usize, succeed_count: usize, entity_name: &'static str) {
        if sent_count != succeed_count {
            log::warn!("Requested upserts for {entity_name}: {sent_count} and reported upserted: {succeed_count} are different lengths!");
        }
    }

    // if upsert_run_infos_len != response_upserted_run_infos_len {
    //     log::warn!("Requested upserts: {upsert_run_infos_len} and reported upserted: {response_upserted_run_infos_len} are different lengths!");
    // }

    compare_upsert_count_sent_vs_succeeded(
        request_upserts.run_infos.len(), 
        response_upserted.run_infos.len(),
    "run_infos",);

    compare_upsert_count_sent_vs_succeeded(
        request_upserts.sessions.len(), 
        response_upserted.sessions.len(),
    "sessions",);
}

#[derive(Debug)]
pub enum SyncCycleError {
    SQLxError(String),
    ApiError(ApiError),
}