use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::app_data::AppData;

pub fn emit_if_error<V, E>(result: Result<V, E>, app_handle: &AppHandle) -> Result<V, ()>
where
    E: std::fmt::Debug + Serialize,
{
    if let Err(ref err) = result {
        log::error!("Error during initialization: {:?}", err);
        app_handle.emit("status_update", err).expect("Could not emit loaded event??");
    }
    result.map_err(|_| ())
}

pub fn emit_load_updated(app_handle: AppHandle) {
    let app_data: State<Mutex<AppData>> = app_handle.state();
    let data = app_data.lock().unwrap();

    app_handle.emit("loaded_updated", data.loaded_rx.borrow().clone()).expect("Could not emit loaded event??");
}