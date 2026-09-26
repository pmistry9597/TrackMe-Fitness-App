use sqlx::{Pool, Sqlite};

use crate::{backend_sync::model::push::{DeleteIds, PushRequest, SingleLiftInfoUpsert, SingleLiftSetUpsert, SingleRunInfoUpsert, SingleSessionUpsert, Upserts}, sync_worker::{SyncCycleError, sqlite::{pull_delete_pending_lift_infos, pull_delete_pending_lift_sets, pull_delete_pending_run_infos, pull_delete_pending_sessions, pull_pending_lift_infos, pull_pending_lift_sets, pull_pending_run_infos, pull_pending_sessions}}};

// Returns None if there's nothing to update!
pub async fn aggregate_pending_into_request(pool: &Pool<Sqlite>) -> Result<Option<PushRequest>, SyncCycleError> {
    let pending_sessions = pull_pending_sessions(pool).await?; 
    let pending_run_infos = pull_pending_run_infos(pool).await?;
    let pending_lift_infos = pull_pending_lift_infos(pool).await?;
    let pending_lift_sets = pull_pending_lift_sets(pool).await?;

    let pending_delete_lift_info_ids = pull_delete_pending_lift_infos(pool).await?;
    let pending_delete_lift_set_ids = pull_delete_pending_lift_sets(pool).await?;
    let pending_delete_run_info_ids = pull_delete_pending_run_infos(pool).await?;
    let pending_delete_session_ids = pull_delete_pending_sessions(pool).await?;

    let total_deleted = pending_delete_lift_set_ids.len() + pending_delete_lift_info_ids.len() + pending_delete_run_info_ids.len() + pending_delete_session_ids.len();
    let total_updated = pending_lift_sets.len() + pending_lift_infos.len() + pending_run_infos.len() + pending_sessions.len();
    let total_modified = total_deleted + total_updated;
    
    if total_modified == 0 {
        // log::info!("No entities pending update - skipping sync cycle");
        return Ok(None)
    }

    log::info!("Total entity count pending update: {total_updated}, lift_sets count: {}, lift_info count: {}, run info count: {}, session info count: {}", 
        pending_lift_sets.len(),
        pending_lift_infos.len(),
        pending_run_infos.len(),
        pending_sessions.len(),
    );
    log::info!("Total entity count pending delete: {total_deleted}, lift_sets count: {}, lift_info count: {}, run info count: {}, session info count: {}", 
        pending_delete_lift_set_ids.len(),
        pending_delete_lift_info_ids.len(),
        pending_delete_run_info_ids.len(),
        pending_delete_session_ids.len(),
    );
    log::info!("Total modified pending: {total_modified}");

    let request = PushRequest {
        upserts: Upserts {
            lift_sets: pending_lift_sets.into_iter()
                .map(|set| SingleLiftSetUpsert {
                    id: set.id,
                    reps: set.reps,
                    weight: set.weight,
                    lift_info_id: set.lift_info_id,
                    order_idx: set.order_idx,
                })
                .collect(),
            lift_infos: pending_lift_infos.into_iter()
                .map(|info| SingleLiftInfoUpsert {
                    id: info.id,
                    lift_type_id: info.lift_type_id,
                    session_id: info.session_id,
                })
                .collect(),
            run_infos: pending_run_infos.into_iter()
                .map(|info| SingleRunInfoUpsert {
                    id: info.id,
                    distance: info.distance,
                })
                .collect(),
            sessions: pending_sessions.into_iter()
                .map(|session| SingleSessionUpsert {
                    id: session.id,
                    notes: session.notes,
                    start: session.start,
                    end: session.end,
                    run_info_id: session.run_info_id,
                    is_lift: session.is_lift,
                })
                .collect(),
        },
        delete_ids: DeleteIds {
            lift_sets: pending_delete_lift_set_ids,
            lift_infos: pending_delete_lift_info_ids,
            run_infos: pending_delete_run_info_ids,
            sessions: pending_delete_session_ids,
        },
    };

    Ok(Some(request))
}