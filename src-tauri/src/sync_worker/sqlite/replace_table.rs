use sqlx::{Pool, QueryBuilder, Sqlite, query_builder::Separated};

use crate::{backend_sync::model::push::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow}, sync_worker::error::{SyncCycleError, SyncCycleResult}};

pub async fn replace_sessions(sessions: Vec<SessionRow>, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    replace_table("sessions", 
        sessions, 
        "(id, notes, start, end, run_info_id, is_lift, sync_status)", 
        |mut b, single_session| {
            b
                .push_bind(single_session.id)
                .push_bind(single_session.notes)
                .push_bind(single_session.start)
                .push_bind(single_session.end)
                .push_bind(single_session.run_info_id)
                .push_bind(single_session.is_lift)
                .push_bind("synced");
        }, 
        pool,
    ).await
}

pub async fn replace_run_infos(run_infos: Vec<RunInfoRow>, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    replace_table("run_infos", 
        run_infos, 
        "(id, distance, sync_status)", 
        |mut b, single_run_info| {
            b
                .push_bind(single_run_info.id)
                .push_bind(single_run_info.distance)
                .push_bind("synced");
        }, 
        pool,
    ).await
}

pub async fn replace_lift_infos(lift_infos: Vec<LiftInfoRow>, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    replace_table("lift_infos", 
        lift_infos, 
        "(id, lift_type_id, session_id, sync_status)", 
        |mut b, single_lift_info| {
            b
                .push_bind(single_lift_info.id)
                .push_bind(single_lift_info.lift_type_id)
                .push_bind(single_lift_info.session_id)
                .push_bind("synced");
        }, 
        pool,
    ).await
}

pub async fn replace_lift_sets(lift_sets: Vec<LiftSetRow>, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    replace_table("lift_sets", 
        lift_sets, 
        "(id, reps, weight, lift_info_id, order_idx, sync_status)", 
        |mut b, single_lift_set| {
            b
                .push_bind(single_lift_set.id)
                .push_bind(single_lift_set.reps)
                .push_bind(single_lift_set.weight)
                .push_bind(single_lift_set.lift_info_id)
                .push_bind(single_lift_set.order_idx)
                .push_bind("synced");
        }, 
        pool,
    ).await
}


async fn replace_table<E, F>(table_name: &str, entries: Vec<E>, column_specifier: &str, arg_binder: F, pool: &Pool<Sqlite>) -> SyncCycleResult<()> 
where 
    F : Fn(Separated<'_, '_, Sqlite, &'static str>, E)
{
    log::info!("Executing replace on {table_name} table");

    let mut tx = pool.begin()
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string())) ?;

    sqlx::query(&format!("DELETE FROM {table_name}"))
        .execute(&mut *tx)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string())) ?;
    
    if !entries.is_empty() {
        let query_str = format!("INSERT INTO {table_name} {column_specifier} ");
        let mut query_bldr = QueryBuilder::new(query_str);

        query_bldr.push_values(entries, |b, single_entry| arg_binder(b, single_entry));

        query_bldr.build()
            .execute(&mut *tx)
            .await
            .map_err(|err| SyncCycleError::SQLxError(err.to_string())) ?;
    }

    tx.commit().await.map_err(|err| SyncCycleError::SQLxError(err.to_string())) ?;

    Ok(())
}