mod resources;
mod sql_load;
mod backend_sync;
mod sync_lifting_types;

use sqlx::SqlitePool;
pub use sync_lifting_types::sync_lifting_types;
pub use sql_load::{load_sessions, SQLLoadError, local_sql_load};

use std::{sync::Mutex, time::Duration};

use tokio::{sync::watch};
use tauri::{ State, AppHandle, Manager };

use crate::data::DataStore;
use crate::util::emit_to_ui::emit_if_error;
use crate::util::emit_to_ui::emit_load_updated;
use crate::{app_data::{AppData, LoadedState}, init};

pub async fn initialize_app(app_handle: AppHandle, loaded_tx: watch::Sender<LoadedState>) {
    let delayed = tokio::time::sleep(Duration::from_secs(1)); // We keep the loading screen on for a minimum amount of time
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
        init::backend_sync::init_backend_sync(app_data.clone()).await, &app_handle) 
        else { return };

    // let Ok(()) = emit_if_error(
    //     sql_load::local_sql_load(pool, app_data).await, &app_handle)
    //     else { return };
    initialize_datastore(pool, app_data);

    let delayed = tokio::time::sleep(Duration::from_secs(1)); // NOTE: remove this later when we no longer need to debug, allow UI to load fully for error messages
    let _ = delayed.await;
    
    // Initialization should be complete by this point
    loaded_tx.send(LoadedState::Login).expect("Could not send loaded state update");
    // TODO: re-add this state update!
    emit_load_updated(app_handle);
}

fn initialize_datastore(pool: SqlitePool, app_data: State<Mutex<AppData>>) {
    let data = app_data.lock().unwrap();
    let data_store = DataStore::new_empty(pool);
    data.data_store.set(data_store).expect("Datastore should not fail to load structs already successfully created");
}