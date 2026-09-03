use std::{sync::Mutex, time};

use sqlx::SqlitePool;
use tauri::{AppHandle, Manager, State};
use tokio::sync::watch;

use crate::app_data::{AppData, LoadedState};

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

        run_sync_cycle(&app_handle).await;        
    }
}

async fn run_sync_cycle(app_handle: &AppHandle) {
    // log::info!("New background sync cycle");
    let pool = {
        let app_data: State<Mutex<AppData>> = app_handle.state();
        let data = app_data.lock().unwrap();

        data.data_store.get().expect("Could not retrieve data store").get_syncer().get_sqlx_pool().clone()
    };

    // let app_data: State<Mutex<AppData>> = app_handle.state();
    // let data = app_data.lock().unwrap();

    // let pool = data.data_store.get().unwrap().get_syncer().get_sqlx_pool().clone();
    pull_all_pending_lift_sessions(&pool).await;
}

async fn pull_all_pending_lift_sessions(pool: &SqlitePool) {
    sqlx::query(
        "SELECT * FROM sessions WHERE sync_status = 'pending'"
    )
    .fetch_all(pool)
    .await;
}