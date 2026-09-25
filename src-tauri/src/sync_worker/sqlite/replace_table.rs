use sqlx::{Pool, QueryBuilder, Sqlite};

use crate::{backend_sync::model::push::SessionRow, sync_worker::error::{SyncCycleError, SyncCycleResult}};

pub async fn replace_sessions(sessions: Vec<SessionRow>, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    let table_name = "sessions";
    log::info!("Executing replace on {table_name} table");

    sqlx::query(&format!("DELETE FROM {table_name}"))
        .execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string())) ?;

    let query_str = format!("INSERT INTO {table_name} (id, notes, start, end, run_info_id, is_lift, sync_status) ");
    let mut query_bldr = QueryBuilder::new(query_str);

    query_bldr.push_values(sessions, |mut b, single_session| {
        b
            .push_bind(single_session.id)
            .push_bind(single_session.notes)
            .push_bind(single_session.start)
            .push_bind(single_session.end)
            .push_bind(single_session.run_info_id)
            .push_bind(single_session.is_lift)
            .push_bind("synced")
        ;
    });

    query_bldr.build()
        .execute(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string())) ?;

    Ok(())
}