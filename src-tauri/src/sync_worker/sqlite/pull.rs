use sqlx::{SqlitePool};

use crate::{data::{ExerciseId, LiftSetId, RunId, SessionId}, sync::model::{LiftInfoLocalEntry, LiftSetLocalEntry, RunInfoLocalEntry, SessionLocalEntry}, sync_worker::error::{SyncCycleError, SyncCycleResult}};

pub async fn pull_pending_sessions(pool: &SqlitePool) -> SyncCycleResult<Vec<SessionLocalEntry>> {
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

pub async fn pull_delete_pending_sessions(pool: &SqlitePool) -> SyncCycleResult<Vec<SessionId>> {
    let session_ids: Vec<SessionId> = sqlx::query_as(
            "SELECT id FROM sessions
                WHERE sync_status = 'pending_delete'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(session_ids)
}

pub async fn pull_pending_run_infos(pool: &SqlitePool) -> SyncCycleResult<Vec<RunInfoLocalEntry>> {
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

pub async fn pull_delete_pending_run_infos(pool: &SqlitePool) -> SyncCycleResult<Vec<RunId>> {
    let run_info_ids: Vec<RunId> = sqlx::query_as(
            "SELECT * FROM run_infos
                WHERE sync_status = 'pending_delete'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(run_info_ids)
}

pub async fn pull_pending_lift_infos(pool: &SqlitePool) -> SyncCycleResult<Vec<LiftInfoLocalEntry>> {
    let lift_infos: Vec<LiftInfoLocalEntry> = sqlx::query_as(
            "SELECT * FROM lift_infos
                WHERE sync_status = 'pending'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(lift_infos)
}

pub async fn pull_pending_lift_sets(pool: &SqlitePool) -> SyncCycleResult<Vec<LiftSetLocalEntry>> {
    let lift_sets: Vec<LiftSetLocalEntry> = sqlx::query_as(
            "SELECT * FROM lift_sets
                WHERE sync_status = 'pending'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(lift_sets)
}

pub async fn pull_delete_pending_lift_infos(pool: &SqlitePool) -> SyncCycleResult<Vec<ExerciseId>> {
    let lift_info_ids: Vec<ExerciseId> = sqlx::query_as(
            "SELECT id FROM lift_infos
                WHERE sync_status = 'pending_delete'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(lift_info_ids)
}

pub async fn pull_delete_pending_lift_sets(pool: &SqlitePool) -> SyncCycleResult<Vec<LiftSetId>> {
    let lift_set_ids: Vec<LiftSetId> = sqlx::query_as(
            "SELECT id FROM lift_sets
                WHERE sync_status = 'pending_delete'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(lift_set_ids)
}