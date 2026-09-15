use sqlx::{Pool, QueryBuilder, Sqlite, SqlitePool};

use crate::{backend_sync::model::push::UpsertedIds, data::{RunId, SessionId}, sync_worker::{SyncCycleError, SyncCycleResult}};

pub async fn mark_synced_items(upserted_ids: UpsertedIds, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    mark_run_infos_as_synced(upserted_ids.run_infos, &pool).await?;
    mark_sessions_as_synced(upserted_ids.sessions, &pool).await?;

    Ok(())
}

async fn mark_run_infos_as_synced(modified_run_info_ids: Vec<RunId>, pool: &SqlitePool) -> SyncCycleResult<()> {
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

async fn mark_sessions_as_synced(modified_session_ids: Vec<SessionId>, pool: &SqlitePool) -> SyncCycleResult<()> {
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