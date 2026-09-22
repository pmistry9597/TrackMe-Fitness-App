use sqlx::{Pool, Sqlite};

use crate::sync_worker::{error::SyncCycleResult, hash::session::session_table_hash};

mod session;
mod common;

// This is so transferring this code to client is not cumbersome as error type is different;
type ResultType<T> = SyncCycleResult<T>;

#[derive()]
pub struct CheckSum {
    sessions: String,
}

pub async fn perform_checksum_ops(pool: &Pool<Sqlite>) -> ResultType<CheckSum>{
    let sessions = session_table_hash(pool).await ?;

    // TODO: either return hashes or compare them with server response
    //          ==> during a mismatch, we assume there must have been other data synced
    //              so we pull entire user dataset again (in future modify it to be per row basis based on
    //                  some hashing key structure)
    log::info!("Current hash of sessions table: {:?}", sessions);

    let checksum = CheckSum {
        sessions,
    };
    Ok(checksum)
}