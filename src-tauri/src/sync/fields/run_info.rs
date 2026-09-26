use derive_builder::Builder;

use crate::{data::{RunId, RunInfo}, sync::{SyncOperation, Syncer, sync_op::SyncError}};

#[derive(Builder)]
pub struct AddRunInfo<'r> {
    run_id: RunId,
    run_info: &'r RunInfo,
}

impl<'r> SyncOperation for AddRunInfo<'r> {
    async  fn logging_msg(&self) -> &str {
        "Adding run info"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        let RunId(id) = self.run_id;
        let distance = self.run_info.distance;
        sqlx::query(
                "INSERT INTO run_infos (id, distance, sync_status) VALUES(?, ?, 'pending')"
            )
            .bind(id).bind(distance)
            .execute(syncer.get_sqlx_pool())
            .await?;

        Ok(())
    }
}

#[derive(Builder)]
pub struct UpdateRunInfo {
    run_id: RunId,
    distance: f64,
}

impl SyncOperation for UpdateRunInfo {
    async fn logging_msg(&self) -> &str {
        "Updating run info"
    }

    async  fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        sqlx::query(
                "UPDATE run_infos 
                SET 
                    distance = ?,
                    sync_status = 'pending'
                WHERE id = ?"
            )
            .bind(self.distance)
            .bind(self.run_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;
        
        Ok(())
    }
}