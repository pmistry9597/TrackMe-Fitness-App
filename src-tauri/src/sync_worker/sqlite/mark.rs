use sqlx::{Pool, QueryBuilder, Sqlite, SqlitePool};

use crate::{backend_sync::model::push::{LiftSetByInfoIdOrder, UpsertedIds}, data::{ExerciseId, RunId, SessionId}, sync_worker::{SyncCycleError, SyncCycleResult}};

pub async fn mark_synced_items(upserted_ids: UpsertedIds, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    mark_lift_sets_as_synced(upserted_ids.lift_sets, &pool).await?;
    mark_lift_infos_as_synced(upserted_ids.lift_infos, &pool).await?;
    mark_run_infos_as_synced(upserted_ids.run_infos, &pool).await?;
    mark_sessions_as_synced(upserted_ids.sessions, &pool).await?;

    Ok(())
}

async fn mark_lift_sets_as_synced(modified_lift_sets: Vec<LiftSetByInfoIdOrder>, pool: &SqlitePool) -> SyncCycleResult<()> {
    let table_name = "lift_sets";
    let query_str = format!("
            UPDATE
                {table_name}
            SET
                sync_status = 'synced'
            WHERE
                (lift_info_id, order_idx) IN ");
    let mut query_bldr = QueryBuilder::new(query_str);

    query_bldr.push_tuples(modified_lift_sets, |mut b, (lift_info_id, order_idx)| {
        b.push_bind(lift_info_id);
        b.push_bind(order_idx);
    });
    
    query_bldr.build().execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(())
}

async fn mark_lift_infos_as_synced(modified_lift_info_ids: Vec<ExerciseId>, pool: &SqlitePool) -> SyncCycleResult<()> {
    mark_table_entries_as_synced(modified_lift_info_ids, "lift_infos", pool).await
}

async fn mark_run_infos_as_synced(modified_run_info_ids: Vec<RunId>, pool: &SqlitePool) -> SyncCycleResult<()> {
    mark_table_entries_as_synced(modified_run_info_ids, "run_infos", pool).await
}

async fn mark_sessions_as_synced(modified_session_ids: Vec<SessionId>, pool: &SqlitePool) -> SyncCycleResult<()> {
    mark_table_entries_as_synced(modified_session_ids, "sessions", pool).await
}

async fn mark_table_entries_as_synced<'q, I>(modified_ids: Vec<I>, table_name: &'static str, pool: &SqlitePool) -> SyncCycleResult<()> 
where
    I: sqlx::Type<Sqlite> + sqlx::Encode<'q, Sqlite> + 'q
{
    let query_str = format!("
            UPDATE
                {table_name}
            SET
                sync_status = 'synced'
            WHERE
                id IN (");
    let mut query_bldr = QueryBuilder::new(query_str);

    {
        let mut separated = query_bldr.separated(", ");
        for id in modified_ids {
            separated.push_bind(id);
        }
    }
    query_bldr.push(")");
    
    query_bldr.build().execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    Ok(())
}