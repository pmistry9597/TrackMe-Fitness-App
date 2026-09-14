use sqlx::{SqlitePool};

use crate::{data::{RunId, SessionId}, sync::model::{RunInfoLocalEntry, SessionLocalEntry}, sync_worker::SyncCycleError};

pub async fn pull_pending_sessions(pool: &SqlitePool) -> Result<Vec<SessionLocalEntry>, SyncCycleError> {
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

pub async fn pull_delete_pending_sessions(pool: &SqlitePool) -> Result<Vec<SessionId>, SyncCycleError> {
    let session_ids: Vec<SessionId> = sqlx::query_as(
            "SELECT id FROM sessions
                WHERE sync_status = 'pending_delete'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(session_ids)
}

pub async fn pull_pending_run_infos(pool: &SqlitePool) -> Result<Vec<RunInfoLocalEntry>, SyncCycleError> {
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

pub async fn pull_delete_pending_run_infos(pool: &SqlitePool) -> Result<Vec<RunId>, SyncCycleError> {
    let run_info_ids: Vec<RunId> = sqlx::query_as(
            "SELECT * FROM run_infos
                WHERE sync_status = 'pending_delete'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    // log::info!("All pending run infos: {:?}", run_infos);
    Ok(run_info_ids)
}