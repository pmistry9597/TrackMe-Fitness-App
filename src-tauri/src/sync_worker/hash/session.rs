use sqlx::{Pool, Sqlite};

use crate::{backend_sync::model::push::SessionRow, sync_worker::hash::{ResultType, common::common_table_hash}};

pub async fn session_table_hash(pool: &Pool<Sqlite>) -> ResultType<String> {
    common_table_hash::<SessionRow>("sessions", pool).await
}