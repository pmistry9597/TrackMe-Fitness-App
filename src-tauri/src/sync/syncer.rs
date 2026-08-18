use derive_builder::Builder;
use sqlx::SqlitePool;

#[derive(Clone, Debug, Builder)]
pub struct Syncer {
    pool: SqlitePool,
}

impl Syncer {
    pub fn get_sqlx_pool(&self) -> &SqlitePool { &self.pool }
}