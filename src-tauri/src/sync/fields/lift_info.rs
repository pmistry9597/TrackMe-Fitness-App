use derive_builder::Builder;

use crate::{data::{ExerciseId, LiftInfo, LiftTypeId, SessionId}, sync::{SyncOperation, Syncer, sync_op::SyncError}};

// use derive_builder::Builder;

// use crate::sync::{SyncOperation, Syncer, sync_op::SyncError};

#[derive(Builder)]
pub struct RemoveLiftInfo {
    exercise_id: ExerciseId,
}

impl SyncOperation for RemoveLiftInfo {
    async  fn logging_msg(&self) -> &str {
        "Removing lift info"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        let ExerciseId(exercise_id_inner) = self.exercise_id;
        // sqlx::query("DELETE FROM lift_infos WHERE id = $1")

        sqlx::query("
            DELETE FROM
                lift_infos
            WHERE
                id = $1
                AND sync_status = 'pending'
        ")
            .bind(&exercise_id_inner)
            .execute(syncer.get_sqlx_pool())
            .await?;

        sqlx::query("
            UPDATE
                lift_infos
            SET
                sync_status = 'pending_delete'
            WHERE
                id = $1
                AND sync_status = 'synced'
        ")
            .bind(&exercise_id_inner)
            .execute(syncer.get_sqlx_pool())
            .await?;

        // Delete associated lift sets that are pending
        sqlx::query("
            DELETE FROM
                lift_sets
            WHERE
                lift_info_id = $1
                AND sync_status = 'pending'
        ")
            .bind(&exercise_id_inner)
            .execute(syncer.get_sqlx_pool())
            .await?;

        Ok(())
    }
}

#[derive(Builder)]
pub struct AddLiftInfo<'l> {
    lift_info: &'l LiftInfo,
    session_id: SessionId,
}

impl<'l> SyncOperation for AddLiftInfo<'l> {
    async  fn logging_msg(&self) -> &str {
        "Adding lift info"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        let ExerciseId(lift_info_id) = self.lift_info.exercise_id;
        let LiftTypeId(lift_type_id_inner) = self.lift_info.lift_type_id;
        let SessionId(session_id_inner) = self.session_id;
        sqlx::query(
                "INSERT INTO lift_infos 
                    (id, lift_type_id, session_id, sync_status) VALUES(?, ?, ?, 'pending')"
            )
            .bind(lift_info_id)
            .bind(lift_type_id_inner)
            .bind(session_id_inner)
            .execute(syncer.get_sqlx_pool())
            .await?;

        Ok(())
    }
}