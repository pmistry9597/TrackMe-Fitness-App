use sqlx::{Pool, Sqlite};

use crate::{backend_sync::model::push::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow}, sync_worker::hash::{ResultType, common::common_table_hash}};

pub async fn session_hash(pool: &Pool<Sqlite>) -> ResultType<String> {
    common_table_hash::<SessionRow>("sessions", pool).await
}

pub async fn run_infos_hash(pool: &Pool<Sqlite>) -> ResultType<String> {
    common_table_hash::<RunInfoRow>("run_infos", pool).await
}

pub async fn lift_infos_hash(pool: &Pool<Sqlite>) -> ResultType<String> {
    common_table_hash::<LiftInfoRow>("lift_infos", pool).await
}

pub async fn lift_sets_hash(pool: &Pool<Sqlite>) -> ResultType<String> {
    common_table_hash::<LiftSetRow>("lift_sets", pool).await
}