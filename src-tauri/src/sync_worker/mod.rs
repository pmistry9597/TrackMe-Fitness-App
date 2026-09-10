use std::{sync::Mutex, time};

use sqlx::{QueryBuilder, SqlitePool};
use tauri::{AppHandle, Manager, State};
use tokio::sync::watch;

use crate::{app_data::{AppData, LoadedState}, backend_sync::{error::ApiError, model::push::{PushRequest, PushResponse, SingleRunInfoUpsert, SingleSessionUpsert, Upserts}}, data::{RunId, SessionId}, sync::model::{RunInfoLocalEntry, SessionLocalEntry}};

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

    let total_modified = pending_run_infos.len() + pending_sessions.len();
    
    if total_modified == 0 {
        // log::info!("No entities pending update - skipping sync cycle");
        return Ok(())
    }

    log::info!("Total entity count pending update: {}, run info count: {}, session info count: {}", 
        total_modified,
        pending_run_infos.len(),
        pending_sessions.len(),
    );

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
        }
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

    let upsert_run_infos_len = request_upserts.run_infos.len();
    let response_upserted_run_infos_len = response_upserted.run_infos.len();

    if upsert_run_infos_len != response_upserted_run_infos_len {
        log::warn!("Requested upserts: {upsert_run_infos_len} and reported upserted: {response_upserted_run_infos_len} are different lengths!");
    }
}

#[derive(Debug)]
enum SyncCycleError {
    SQLxError(String),
    ApiError(ApiError),
}

async fn mark_run_infos_as_synced(modified_run_info_ids: Vec<RunId>, pool: &SqlitePool) -> Result<(), SyncCycleError> {
    let mut query_bldr = QueryBuilder::new("
            UPDATE
                run_infos
            SET
                sync_status = 'synced'
            WHERE
                id IN (
        ");

    {
        let mut separated = query_bldr.separated(", ");
        for run_id in modified_run_info_ids {
            separated.push_bind(run_id);
        }
    }
    query_bldr.push(")");
    
    query_bldr.build().execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(())
}

async fn mark_sessions_as_synced(modified_session_ids: Vec<SessionId>, pool: &SqlitePool) -> Result<(), SyncCycleError> {
    let mut query_bldr = QueryBuilder::new("
            UPDATE
                sessions
            SET
                sync_status = 'synced'
            WHERE
                id IN (
        ");

    {
        let mut separated = query_bldr.separated(", ");
        for session_id in modified_session_ids {
            separated.push_bind(session_id);
        }
    }

    query_bldr.push(")");
    
    query_bldr.build().execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(())
}

async fn pull_pending_sessions(pool: &SqlitePool) -> Result<Vec<SessionLocalEntry>, SyncCycleError> {
    let sessions: Vec<SessionLocalEntry> = sqlx::query_as( // TODO: perhaps change this to be a SyncOp?
            "SELECT * FROM sessions
                WHERE sync_status = 'pending'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    // log::info!("All pending sessions: {:?}", sessions);
    Ok(sessions)
}

async fn pull_pending_run_infos(pool: &SqlitePool) -> Result<Vec<RunInfoLocalEntry>, SyncCycleError> {
    let run_infos: Vec<RunInfoLocalEntry> = sqlx::query_as(
            "SELECT * FROM run_infos
                WHERE sync_status = 'pending'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    // log::info!("All pending run infos: {:?}", run_infos);
    Ok(run_infos)
}