use sqlx::{Pool, Sqlite};

use crate::{backend_sync::model::push::{DeleteIds, PushRequest, SingleRunInfoUpsert, SingleSessionUpsert, Upserts}, sync_worker::{SyncCycleError, sqlite::{pull_delete_pending_run_infos, pull_delete_pending_sessions, pull_pending_run_infos, pull_pending_sessions}}};


pub async fn aggregate_pending_into_request(pool: &Pool<Sqlite>) -> Result<Option<PushRequest>, SyncCycleError> {
    let pending_sessions = pull_pending_sessions(pool).await?; 
    let pending_run_infos = pull_pending_run_infos(pool).await?;

    let pending_delete_run_info_ids = pull_delete_pending_run_infos(pool).await?;
    let pending_delete_session_ids = pull_delete_pending_sessions(pool).await?;

    let total_deleted = pending_delete_run_info_ids.len() + pending_delete_session_ids.len();
    let total_updated = pending_run_infos.len() + pending_sessions.len();
    let total_modified = total_deleted + total_updated;
    
    if total_modified == 0 {
        // log::info!("No entities pending update - skipping sync cycle");
        return Ok(None)
    }

    log::info!("Total entity count pending update: {}, run info count: {}, session info count: {}", 
        total_updated,
        pending_run_infos.len(),
        pending_sessions.len(),
    );
    log::info!("Total entity count pending delete: {}, run info count: {}, session info count: {}", 
        total_deleted,
        pending_delete_run_info_ids.len(),
        pending_delete_session_ids.len(),
    );
    log::info!("Total modified pending: {total_modified}");

    let request = PushRequest {
        upserts: Upserts {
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
            run_infos: pending_delete_run_info_ids,
            sessions: pending_delete_session_ids,
        },
    };

    Ok(Some(request))
}