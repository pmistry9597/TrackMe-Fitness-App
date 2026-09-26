use serde::Deserialize;
use sqlx::{Pool, Sqlite};

use crate::sync_worker::{error::SyncCycleResult, hash::for_table::{lift_infos_hash, lift_sets_hash, run_infos_hash, session_hash}};

mod for_table;
mod common;

// This is so transferring this code to client is not cumbersome as error type is different;
type ResultType<T> = SyncCycleResult<T>;

#[derive(Debug, Deserialize)]
pub struct CheckSum {
    pub sessions: String,
    pub run_infos: String,
    pub lift_infos: String,
    pub lift_sets: String,
}

pub async fn perform_checksum_ops(pool: &Pool<Sqlite>) -> ResultType<CheckSum>{
    let sessions = session_hash(pool).await ?;
    let run_infos = run_infos_hash(pool).await ?;
    let lift_infos = lift_infos_hash(pool).await ?;
    let lift_sets = lift_sets_hash(pool).await ?;

    log::info!("Current hash of sessions table: {:?}", sessions);
    log::info!("Current hash of run_infos table: {:?}", run_infos);
    log::info!("Current hash of lift_infos table: {:?}", lift_infos);
    log::info!("Current hash of lift_sets table: {:?}", lift_sets);

    let checksum = CheckSum {
        sessions,
        run_infos,
        lift_infos,
        lift_sets,
    };
    Ok(checksum)
}