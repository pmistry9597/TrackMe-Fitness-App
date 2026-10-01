use derive_builder::Builder;
use sqlx::SqlitePool;

// This is a strange object, I had assumed "syncing" would be more complicated that storing a pool
//  Classic case of overengineering too early, eh?
#[derive(Clone, Debug, Builder)]
pub struct Syncer {
    pool: SqlitePool,
}

impl Syncer {
    pub fn get_sqlx_pool(&self) -> &SqlitePool { &self.pool }
}