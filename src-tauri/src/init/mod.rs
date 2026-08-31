mod resources;
mod sql_load;
mod backend_sync;

use std::{sync::Mutex, time::Duration};

use reqwest::Client;
use serde::Serialize;
use tokio::time::sleep;
use tauri::{ State, AppHandle, Emitter, Manager };

use crate::{app_data::AppData, init};

pub async fn initialize_app(app_handle: AppHandle) {
    let delayed = tokio::spawn(sleep(Duration::from_secs(1))); // We keep the loading screen on for a minimum amount of time
    let _ = delayed.await; // NOTE: remove this later when we no longer need to debug, allow UI to load fully for error messages

    let Ok(resources_values) = emit_if_error(
        resources::load_resources(&app_handle).await, &app_handle) 
        else { return };

    let Ok(pool) = emit_if_error(
        sql_load::init_local_sql(resources_values.storage_db_path).await, &app_handle) 
        else { return };

    // Sync all lifting types to persistent as this only needs to update once
    let Ok(client) = emit_if_error(
        init::backend_sync::run_backend_sync(&pool).await, &app_handle) 
        else { return };

    let app_data: State<Mutex<AppData>> = app_handle.state();
    let Ok(()) = emit_if_error(
        sql_load::local_sql_load(pool, app_data).await, &app_handle)
        else { return };

    let delayed = tokio::spawn(sleep(Duration::from_secs(1))); // NOTE: remove this later when we no longer need to debug, allow UI to load fully for error messages
    let _ = delayed.await;
    emit_load_updated(app_handle);
}

fn emit_if_error<V, E>(result: Result<V, E>, app_handle: &AppHandle) -> Result<V, ()>
where
    E: std::fmt::Debug + Serialize,
{
    if let Err(ref err) = result {
        log::error!("Error during initialization: {:?}", err);
        app_handle.emit("status_update", err).expect("Could not emit loaded event??");
    }
    result.map_err(|_| ())
}
fn emit_load_updated(app_handle: AppHandle) {
    let app_data: State<Mutex<AppData>> = app_handle.state();
    let mut data = app_data.lock().unwrap();
    data.loaded = true;
    app_handle.emit("loaded_updated", data.loaded).expect("Could not emit loaded event??");
}