use sqlx::{Pool, QueryBuilder, Sqlite};

use crate::{backend_sync::model::push::DeleteIds, data::{RunId, SessionId}, sync_worker::SyncCycleError};

pub async fn remove_pending_deleted(deleted_ids: DeleteIds, pool: &Pool<Sqlite>) -> Result<(), SyncCycleError> {
    remove_pending_deleted_sessions(deleted_ids.sessions, pool).await?;
    remove_pending_deleted_run_infos(deleted_ids.run_infos, pool).await?;
    
    Ok(())
}

async fn remove_pending_deleted_sessions(session_ids: Vec<SessionId>, pool: &Pool<Sqlite>) -> Result<(), SyncCycleError> {
    let mut query_bldr = QueryBuilder::new("
            DELETE FROM sessions
                WHERE id in (
        ");

    {
        let mut separated = query_bldr.separated(", ");
        for session_id in session_ids {
            separated.push_bind(session_id);
        }
    }
    query_bldr.push(")");
    
    query_bldr.build().execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(())
}

async fn remove_pending_deleted_run_infos(run_info_ids: Vec<RunId>, pool: &Pool<Sqlite>) -> Result<(), SyncCycleError> {
    let mut query_bldr = QueryBuilder::new("
            DELETE FROM run_infos
                WHERE id in (
        ");

    {
        let mut separated = query_bldr.separated(", ");
        for run_info_id in run_info_ids {
            separated.push_bind(run_info_id);
        }
    }
    query_bldr.push(")");
    
    query_bldr.build().execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(())
}