use std::{sync::Mutex, time};

use sqlx::SqlitePool;
use tauri::{AppHandle, Manager, State};
use tokio::sync::watch;

use crate::{app_data::{AppData, LoadedState}, sync::model::{RunInfoLocalEntry, SessionLocalEntry}};

pub async fn run(app_handle: AppHandle, mut loaded_rx: watch::Receiver<LoadedState>) {
    while *loaded_rx.borrow() != LoadedState::Ready {
        if loaded_rx.changed().await.is_err() {
            log::warn!("Terminated background sync due to failure to wait on loaded state");
            return;
        }
    }

    log::info!("Initiating background syncing routine");

    let mut interval = tokio::time::interval(time::Duration::from_secs(10));
    loop {
        interval.tick().await;

        // run_sync_cycle(&app_handle).await;
        if let Err(err) = run_sync_cycle(&app_handle).await {
            log::error!("Error during sync cycle: {:?}", err);
        }     
    }
}

async fn run_sync_cycle(app_handle: &AppHandle) -> Result<(), SyncCycleError> {
    // log::info!("New background sync cycle");
    let pool = {
        let app_data: State<Mutex<AppData>> = app_handle.state();
        let data = app_data.lock().unwrap();

        data.data_store.get().expect("Could not retrieve data store").get_syncer().get_sqlx_pool().clone()
    };

    // let app_data: State<Mutex<AppData>> = app_handle.state();
    // let data = app_data.lock().unwrap();

    // let pool = data.data_store.get().unwrap().get_syncer().get_sqlx_pool().clone();
    pull_pending_sessions(&pool).await?;
    pull_pending_run_infos(&pool).await?;

    // Next step: create endpoint to push these to server

    Ok(())
}

#[derive(Debug)]
enum SyncCycleError {
    SQLxError(String),
}

async fn pull_pending_sessions(pool: &SqlitePool) -> Result<(), SyncCycleError> {
    let sessions: Vec<SessionLocalEntry> = sqlx::query_as( // TODO: perhaps change this to be a SyncOp?
            "SELECT * FROM sessions
                WHERE sync_status = 'pending'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    // log::info!("All pending sessions: {:?}", sessions);
    Ok(())
}

async fn pull_pending_run_infos(pool: &SqlitePool) -> Result<(), SyncCycleError> {
    let run_infos: Vec<RunInfoLocalEntry> = sqlx::query_as(
            "SELECT * FROM run_infos
                WHERE sync_status = 'pending'"
        )
        .fetch_all(pool)
        .await
        .map_err(|err| SyncCycleError::SQLxError(err.to_string()))?;

    // log::info!("All pending run infos: {:?}", run_infos);
    Ok(())
}