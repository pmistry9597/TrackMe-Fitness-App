use sqlx::{QueryBuilder, SqlitePool};

use crate::{data::{RunId, SessionId}, sync_worker::SyncCycleError};

pub async fn mark_run_infos_as_synced(modified_run_info_ids: Vec<RunId>, pool: &SqlitePool) -> Result<(), SyncCycleError> {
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

pub async fn mark_sessions_as_synced(modified_session_ids: Vec<SessionId>, pool: &SqlitePool) -> Result<(), SyncCycleError> {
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