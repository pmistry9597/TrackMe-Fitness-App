use derive_builder::Builder;

use crate::{data::SessionId, sync::{sync_op::{SyncError, SyncOperation}, syncer::Syncer}};

#[derive(Builder)]
pub struct SetNotes {
    notes: String,
    session_id: SessionId,
}

impl SyncOperation for SetNotes {
    async  fn logging_msg(&self) -> &str {
        "Updating notes"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        let SessionId(session_id_inner) = self.session_id;
        sqlx::query(
                "UPDATE sessions 
                SET
                    notes = ?,
                    sync_status = 'pending'
                WHERE id = ?"
            )
            .bind(&self.notes)
            .bind(session_id_inner)
            .execute(syncer.get_sqlx_pool())
            .await?;
        
        Ok(())
    }
}