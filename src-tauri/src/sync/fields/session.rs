use derive_builder::Builder;

use crate::{data::{SessionId, SessionInfo, SessionType}, sync::{sync_op::{SyncError, SyncOperation}, syncer::Syncer}};

#[derive(Builder)]
pub struct AddSession<'s> {
    session_id: SessionId,
    session: &'s SessionInfo,
}

impl<'s> SyncOperation for AddSession<'s> {
    async  fn logging_msg(&self) -> &str {
        "Adding session"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        let session = self.session;
        let is_lift = matches!(session.session_type, SessionType::Lift { .. });
        let run_info_id = if let 
                SessionType::Run { run_id } = session.session_type 
                { run_id.map(|id| id.0) } else { None };
        let SessionId(id) = self.session_id;
        sqlx::query(
                    "INSERT INTO sessions (id, notes, start, end, run_info_id, is_lift) VALUES(?, ?, ?, ?, ?, ?)"
                )
                .bind(id).bind(&session.notes).bind(session.duration.start)
                .bind(session.duration.end).bind(run_info_id).bind(is_lift)
                .execute(syncer.get_sqlx_pool())
                .await ?;

        Ok(())
    }
}