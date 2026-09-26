use crate::backend_sync::{model::push::{PushRequest, PushResponse}};

pub async fn track_anomalies(push_request: &PushRequest, push_response: &PushResponse) {
    track_failed(&push_response).await;
    track_inconsistencies(&push_request, &push_response).await;
}

async fn track_failed(push_response: &PushResponse) {
    if !push_response.failed_ids.sessions.is_empty() {
        log::warn!("Failed session ids on push response: {:?}", push_response.failed_ids.sessions);
    }
    if !push_response.failed_ids.run_infos.is_empty() {
        log::warn!("Failed run_info ids on push response: {:?}", push_response.failed_ids.run_infos);
    }
    if !push_response.failed_ids.lift_infos.is_empty() {
        log::warn!("Failed lift_info ids on push response: {:?}", push_response.failed_ids.lift_infos);
    }
    if !push_response.failed_ids.lift_sets.is_empty() {
        log::warn!("Failed lift_set ids on push response: {:?}", push_response.failed_ids.lift_sets);
    }
}

async fn track_inconsistencies(push_request: &PushRequest, push_response: &PushResponse) {
    let request_upserts = &push_request.upserts;
    let response_upserted = &push_response.upserted_ids;

    fn compare_upsert_count_sent_vs_succeeded(sent_count: usize, succeed_count: usize, entity_name: &'static str) {
        if sent_count != succeed_count {
            log::warn!("Requested upserts for {entity_name}: {sent_count} and reported upserted: {succeed_count} are different lengths!");
        }
    }

    // if upsert_run_infos_len != response_upserted_run_infos_len {
    //     log::warn!("Requested upserts: {upsert_run_infos_len} and reported upserted: {response_upserted_run_infos_len} are different lengths!");
    // }

    compare_upsert_count_sent_vs_succeeded(
        request_upserts.run_infos.len(), 
        response_upserted.run_infos.len(),
    "run_infos",);

    compare_upsert_count_sent_vs_succeeded(
        request_upserts.sessions.len(), 
        response_upserted.sessions.len(),
    "sessions",);

    compare_upsert_count_sent_vs_succeeded(
        request_upserts.lift_infos.len(), 
        response_upserted.lift_infos.len(),
    "lift_infos",);

    compare_upsert_count_sent_vs_succeeded(
        request_upserts.lift_sets.len(), 
        response_upserted.lift_sets.len(),
    "lift_sets",);
}