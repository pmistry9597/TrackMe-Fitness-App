use std::{fs, path::PathBuf};

use tauri::{AppHandle, Manager, path::BaseDirectory};
use tauri_plugin_fs::FsExt;

#[derive(Debug)]
pub enum ResourceLoadError {
    TauriError(tauri::Error),
    IOError(std::io::Error),
}
impl From<tauri::Error> for ResourceLoadError {
    fn from(value: tauri::Error) -> Self {
        Self::TauriError(value)
    }
}
impl From<std::io::Error> for ResourceLoadError {
    fn from(value: std::io::Error) -> Self {
        Self::IOError(value)
    }
}

pub struct ResourcesValues {
    pub storage_db_path: PathBuf,
}

pub async fn load_resources(app_handle: &AppHandle) -> Result<ResourcesValues, ResourceLoadError> {
    let app_data_dir = app_handle.path().app_data_dir()?;

    fs::create_dir_all(&app_data_dir)?;
    let writable_db_path = app_data_dir.join("storage.db");

    if !writable_db_path.exists() {
        let resource_db_path = app_handle.path()
            .resolve("db/storage.db", BaseDirectory::Resource)?;

        let db_bytes = app_handle
            .fs()
            .read(&resource_db_path)?;
        fs::write(&writable_db_path, db_bytes)?;
    }

    let resources_values = ResourcesValues {
        storage_db_path: writable_db_path,
    };
    Ok(resources_values)
}