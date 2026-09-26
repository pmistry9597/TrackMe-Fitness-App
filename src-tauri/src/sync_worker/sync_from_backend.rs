use std::{sync::Mutex};

use sqlx::{Pool, Sqlite};
use tauri::{AppHandle, Manager, State};

use crate::{app_data::AppData, backend_sync::{ApiClient, model::pull::PullRequest}, init::load_sessions, sync_worker::{error::{SyncCycleError, SyncCycleResult}, hash::{CheckSum, perform_checksum_ops}, sqlite::{replace_lift_infos, replace_lift_sets, replace_run_infos, replace_sessions}}};

pub async fn pull_if_checksum_mismatch(api_client: &ApiClient, app_handle: &AppHandle, backend_checksum: CheckSum, pool: &Pool<Sqlite>) -> SyncCycleResult<()> {
    let checksum = perform_checksum_ops(pool).await?;

    let sessions_mismatches = !check_table_checksum(&checksum.sessions, &backend_checksum.sessions, "sessions");
    let run_infos_mismatches = !check_table_checksum(&checksum.run_infos, &backend_checksum.run_infos, "run_infos");
    let lift_infos_mismatches = !check_table_checksum(&checksum.lift_infos, &backend_checksum.lift_infos, "lift_infos");
    let lift_sets_mismatches = !check_table_checksum(&checksum.lift_sets, &backend_checksum.lift_sets, "lift_sets");

    let tables_requiring_resync: Vec<_> = [
            sessions_mismatches.then(|| "sessions"),
            run_infos_mismatches.then(|| "run_infos"),
            lift_infos_mismatches.then(|| "lift_infos"),
            lift_sets_mismatches.then(|| "lift_sets"),
        ]
        .into_iter()
        .flatten()
        .collect()
        ;

    let requires_resync = !tables_requiring_resync.is_empty();
    
    if requires_resync {
        let pull_request = PullRequest {
        table_names: tables_requiring_resync.into_iter()
            .map(|s| s.to_string())
            .collect(),
        };

        let pull_response = api_client.pull(&pull_request)
            .await
            .map_err(|err| SyncCycleError::ApiError(err))?;

        // Remember, table replacement order matters here!
        if run_infos_mismatches {
            match pull_response.run_infos {
                Some(run_info_entries) => {
                    replace_run_infos(run_info_entries, pool).await ?;
                },
                None => log::error!("Mismatch in run_infos checksum but backend did not send run_infos"),
            }
        }
        if sessions_mismatches {
            match pull_response.sessions {
                Some(session_entries) => {
                    replace_sessions(session_entries, pool).await ?;
                },
                None => log::error!("Mismatch in sessions checksum but backend did not send sessions"),
            } 
        }
        if lift_infos_mismatches {
            match pull_response.lift_infos {
                Some(lift_infos_entries) => {
                    replace_lift_infos(lift_infos_entries, pool).await ?;
                },
                None => log::error!("Mismatch in lift_infos checksum but backend did not send lift_infos"),
            } 
        }
        if lift_sets_mismatches {
            match pull_response.lift_sets {
                Some(lift_sets_entries) => {
                    replace_lift_sets(lift_sets_entries, pool).await ?;
                },
                None => log::error!("Mismatch in lift_sets checksum but backend did not send lift_sets"),
            } 
        }

        // This separation of locks and cloning of lift_types is to keep the resulting Future from this function thread safe.
        // One alternative was fine-grained locking for the DataStore to avoid the cloning but oh well \_O_/
        let lift_types = {
            let app_data: State<Mutex<AppData>> = app_handle.state();
            let data = app_data.lock().unwrap();
            let store = data.data_store.get().expect("Could not retrieve data_store?");
            store.get_lift_types().clone()
        };

        let user_data = load_sessions(&lift_types, &pool)
                .await
                .map_err(|err| SyncCycleError::ReplaceDataFromSQLError(err)) ?;

        {
            let app_data: State<Mutex<AppData>> = app_handle.state();
            let mut data = app_data.lock().unwrap();
            let store = data.data_store.get_mut().expect("Could not retrieve data_store?");
            store.replace_user_data(user_data);
        };
    }

    Ok(())
}

fn check_table_checksum(local: &str, backend: &str, table_name: &str) -> bool {
    let result = local == backend;
    if result {
        log::info!("Checksum on {table_name} match: {} {}", local, backend);
    } else {
        log::info!("Checksum on {table_name} do NOT match: {} {}", local, backend);
    }
    result
}