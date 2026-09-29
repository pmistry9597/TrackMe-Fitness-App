mod resources;
mod sql_load;
mod backend_sync;

pub use sql_load::load_sessions;
pub use sql_load::SQLLoadError;

use std::{sync::Mutex, time::Duration};

use serde::Serialize;
use tokio::{sync::watch, time::sleep};
use tauri::{ State, AppHandle, Emitter, Manager };

use crate::{app_data::{AppData, LoadedState}, init};

pub async fn initialize_app(app_handle: AppHandle, loaded_tx: watch::Sender<LoadedState>) {
    let delayed = tokio::spawn(sleep(Duration::from_secs(1))); // We keep the loading screen on for a minimum amount of time
    let _ = delayed.await; // NOTE: remove this later when we no longer need to debug, allow UI to load fully for error messages

    let Ok(resources_values) = emit_if_error(
        resources::load_resources(&app_handle).await, &app_handle) 
        else { return };

    let Ok(pool) = emit_if_error(
        sql_load::init_local_sql(resources_values.storage_db_path).await, &app_handle) 
        else { return };
    
    let app_data: State<Mutex<AppData>> = app_handle.state();

    // Sync all lifting types to persistent as this only needs to update once
    let Ok(()) = emit_if_error(
        init::backend_sync::init_backend_sync(&pool, app_data.clone()).await, &app_handle) 
        else { return };

    let Ok(()) = emit_if_error(
        sql_load::local_sql_load(pool, app_data).await, &app_handle)
        else { return };

    let delayed = tokio::spawn(sleep(Duration::from_secs(1))); // NOTE: remove this later when we no longer need to debug, allow UI to load fully for error messages
    let _ = delayed.await;
    
    // Initialization should be complete by this point
    loaded_tx.send(LoadedState::Login).expect("Could not send loaded state update");
    // TODO: re-add this state update!
    emit_load_updated(app_handle, loaded_tx);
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
fn emit_load_updated(app_handle: AppHandle, loaded_tx: watch::Sender<LoadedState>) {
    let app_data: State<Mutex<AppData>> = app_handle.state();
    let data = app_data.lock().unwrap();
    // data.loaded = true;
    // loaded_tx.send(LoadedState::Ready).expect("Could not send loaded state update");
    app_handle.emit("loaded_updated", data.loaded_rx.borrow().clone()).expect("Could not emit loaded event??");
}