use chrono::{DateTime, Utc};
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
                    "INSERT INTO sessions (id, notes, start, end, run_info_id, is_lift, sync_status) VALUES(?, ?, ?, ?, ?, ?, 'pending')"
                )
                .bind(id).bind(&session.notes).bind(session.duration.start)
                .bind(session.duration.end).bind(run_info_id).bind(is_lift)
                .execute(syncer.get_sqlx_pool())
                .await ?;

        Ok(())
    }
}

#[derive(Builder)]
pub struct UpdateSessionTime {
    new_start_time: Option<DateTime<Utc>>,
    new_end_time: Option<DateTime<Utc>>,
    session_id: SessionId,
}

impl SyncOperation for UpdateSessionTime {
    async fn logging_msg(&self) -> &str {
        "Updating session time"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        sqlx::query(
                "UPDATE sessions 
                    SET 
                        start = $1, 
                        end = $2,
                        sync_status = 'pending'
                WHERE id = $3"
            )
            .bind(self.new_start_time).bind(self.new_end_time)
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;
        
        Ok(())
    }
}

#[derive(Builder)]
pub struct DeleteSession {
    session_id: SessionId,
}

impl SyncOperation for DeleteSession {
    async fn logging_msg(&self) -> &str {
        "Deleting session"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        // Delete lift_infos's associated lift sets that are pending
        sqlx::query("
            DELETE FROM
                lift_sets
            WHERE
                lift_info_id = (SELECT id
                                FROM lift_infos WHERE session_id = $1)
                AND sync_status = 'pending'
        ")
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        sqlx::query("
            DELETE FROM
                lift_infos
            WHERE
                session_id = $1
                AND sync_status = 'pending'
        ")
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        sqlx::query("
            DELETE FROM
                run_infos
            WHERE
                id = (SELECT run_info_id
                        FROM sessions)
                AND sync_status = 'pending'
        ")
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        sqlx::query("
            DELETE FROM
                sessions
            WHERE
                id = $1
                AND sync_status = 'pending'
        ")
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        // sqlx::query("DELETE FROM sessions WHERE id = $1")
        sqlx::query(
                "UPDATE
                        sessions
                    SET
                        sync_status = 'pending_delete'
                    WHERE 
                        id = $1
                    ;"
            )
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        // Downstream updating of pending flag - we do this here because:
                        // - run_info is not directly deleted on session delete, auto-done by SQL delete cascade
                        // - lift_info may not be directly deleted by session delete
                        // => so decided to explicitly add this flag and explicitly tell server to delete
        sqlx::query(
                "UPDATE
                        run_infos
                    SET
                        sync_status = 'pending_delete'
                    WHERE 
                        id = (SELECT 
                            run_info_id FROM sessions WHERE id = $1)
                    ;"
            )
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;
        sqlx::query(
                "UPDATE
                        lift_infos
                    SET
                        sync_status = 'pending_delete'
                    WHERE 
                        session_id = $1
                    ;"
            )
            .bind(self.session_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        Ok(())
    }
}