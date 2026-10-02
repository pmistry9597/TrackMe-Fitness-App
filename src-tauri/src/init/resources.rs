use std::{fs, path::PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager, path::BaseDirectory};
use tauri_plugin_fs::FsExt;

#[derive(Debug, Serialize, Clone)]
pub enum ResourceLoadError {
    TauriError(String),
    IOError(String),
}

pub struct ResourcesValues {
    pub storage_db_path: PathBuf,
}

pub async fn load_resources(app_handle: &AppHandle) -> Result<ResourcesValues, ResourceLoadError> {
    let app_data_dir = app_handle.path().app_data_dir()
            .map_err(|_| ResourceLoadError::TauriError("Cannot get app_data_dir path".into()))?;

    fs::create_dir_all(&app_data_dir)
        .map_err(|_| ResourceLoadError::IOError("Cannot create app directories".into()))?;
    let writable_db_path = app_data_dir.join("storage.db");

    // NOTE: remove this once we want true persisting data storage
    // if writable_db_path.exists() {
    //     fs::remove_file(&writable_db_path)
    //         .map_err(|_| ResourceLoadError::IOError("Failed to remove previous storage.db for debug reasons".into()))?;
    // }

    if !writable_db_path.exists() {
        let resource_db_path = app_handle.path()
            .resolve("resources/storage.db", BaseDirectory::Resource)
            .map_err(|_| ResourceLoadError::TauriError("Cannot resolve storage.db resource path".into()))?;

        let db_bytes = app_handle
            .fs()
            .read(&resource_db_path)
            .map_err(|_| ResourceLoadError::IOError("Cannot read resource bytes for storage.db".into()))?;

        fs::write(&writable_db_path, db_bytes)
            .map_err(|_| ResourceLoadError::IOError("Cannot write resource bytes into app data for storage.db".into()))?;
    }

    let resources_values = ResourcesValues {
        storage_db_path: writable_db_path,
    };
    Ok(resources_values)
}