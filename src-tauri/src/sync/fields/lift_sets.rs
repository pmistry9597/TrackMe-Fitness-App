use derive_builder::Builder;
use uuid::Uuid;

use crate::{data::{ExerciseId, LiftSetId, LiftSets}, sync::{SyncOperation, Syncer, sync_op::SyncError}};

struct SqlEntryLiftSet {
    reps: i32,
    weight: Option<i32>,

    // lift_info_id: Uuid,
    order_idx: i32, 

    id: LiftSetId, // This is only relevant for: - keeping deletions as dirty flag until: - pushed to backend, where ids still matter
}

#[derive(Builder)]
pub struct AddSets {
    lift_sets: LiftSets,
    prior_lift_set_len: Option<usize>,
    lift_info_id: ExerciseId,
}

impl SyncOperation for AddSets {
    async  fn logging_msg(&self) -> &str {
        "Adding lift set"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        let prior_lift_set_len = self.prior_lift_set_len.unwrap_or_else(|| 0);

        let entries: Vec<SqlEntryLiftSet> = match &self.lift_sets {
            LiftSets::UnWeighted(sets) => {
                sets.iter().enumerate().map(|(idx, set)| {
                    SqlEntryLiftSet {
                        reps: set.reps,
                        weight: None,
                        // lift_info_id: lift_info_id,
                        order_idx: (idx + prior_lift_set_len) as i32,

                        id: LiftSetId(Uuid::now_v7()),
                    }
                }).collect()
            },
            LiftSets::Weighted(sets) => {
                sets.iter().enumerate().map(|(idx, set)| {
                    SqlEntryLiftSet {
                        reps: set.reps,
                        weight: Some(set.weight_lb),
                        // lift_info_id: lift_info_id,
                        order_idx: (idx + prior_lift_set_len) as i32,

                        id: LiftSetId(Uuid::now_v7()),
                    }
                }).collect()
            },
        };

        if entries.is_empty() {
            return Ok(())
        }

        let rows_operator = std::iter::repeat("(?, ?, ?, ?, ?, 'pending')".into())
            .take(entries.len())
            .collect::<Vec<String>>()
            .join(", ");
        let query_str = format!("INSERT INTO lift_sets (id, reps, weight, lift_info_id, order_idx, sync_status) VALUES {}", rows_operator);

        let mut query = sqlx::query(&query_str);
        // .bind(lift_info_id)
        for single_entry in entries {
            query = query
                .bind(single_entry.id)
                .bind(single_entry.reps)
                .bind(single_entry.weight)
                .bind(self.lift_info_id.0)
                .bind(single_entry.order_idx);
        }
        
        query.execute(syncer.get_sqlx_pool())
            .await?;

        Ok(())
    }
}

#[derive(Builder)]
pub struct DeleteSets {
    lift_info_id: ExerciseId,
}

impl SyncOperation for DeleteSets {
    async fn logging_msg(&self) -> &str {
        "Deleting sets"
    }

    async fn execute_local(&self, syncer: &Syncer) -> Result<(), SyncError> {
        sqlx::query(
                r#"
                DELETE FROM lift_sets
                WHERE
                    lift_info_id = $1
                    AND sync_status = 'pending'
                "#
            )
            .bind(self.lift_info_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        sqlx::query(
                r#"
                UPDATE
                    lift_sets
                SET
                    sync_status = 'pending_delete'
                WHERE
                    lift_info_id = $1
                "#
            )
            .bind(self.lift_info_id.0)
            .execute(syncer.get_sqlx_pool())
            .await?;

        Ok(())
    }
}