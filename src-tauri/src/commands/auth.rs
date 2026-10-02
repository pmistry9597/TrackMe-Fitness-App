use std::{sync::Mutex, time::Duration};

use sqlx::{Pool, Sqlite};
use tauri::{AppHandle, Manager, State};

use crate::{app_data::{AppData, LoadedState}, backend_sync::{ApiClient, error::ApiError}, commands::util::LogAndGiveTauriCmdError, init::{local_sql_load, sync_lifting_types}, sync_worker::guarding::{SyncCycleCompleted, SyncGuard, TriggerSyncCycle}, util::emit_to_ui::emit_load_updated};

#[tauri::command]
pub async fn try_login(username: String, password: String, data: State<'_, Mutex<AppData>>, app_handle: AppHandle) -> Result<(), String> {
    let delay = tokio::time::sleep(Duration::from_secs(1));

    // Why all these scopes???
    // => To allow the mutex locks to die and awaits to succeed
    //      WITHOUT losing Send status for this command (Tauri hates that!)

    let (mut client, pool) = {
        let mut data = data.lock().unwrap();
        let data_store = data.data_store.get().expect("No data store??");
        let pool = data_store.get_syncer().get_sqlx_pool().clone();
        let client = data.api_client.take()
            .ok_or("Failed to retrieve api_client, did someone forget to put it back?".to_string())
            .map_log_and_err("Unanticipated initialization error") ?;

        (client, pool)
    };

    // Deal with token_result once we've put the client back
    let token_result = attempt_token_retrieval(&mut client, username.clone(), password).await;
    if let Ok(_) = &token_result {
        sync_data_with_backend(&pool, &client, data.clone()).await ?;
    }

    let trigger_cycle_completed = app_handle.state::<SyncCycleCompleted>();
    let await_cycle_completion = trigger_cycle_completed.0.notified();

    {
        let mut data = data.lock().unwrap();
        data.api_client.set(client)
            .map_err(|_err| "Failure in setting up api client".to_string()) ?;
        
        if let Ok(_) = token_result {
            data.data_store.get_mut().expect("No data store??").set_username(username);
            data.loaded_tx.send(LoadedState::Ready).expect("Could not send loaded state update");
        }
    }

    delay.await; // Just let the splash appear again!
    token_result ?; // Deal with result here so delay has effect
    
    // Wait for the background sync to finish once to update all user data
    await_cycle_completion.await;

    emit_load_updated(app_handle);

    Ok(())
}

#[tauri::command]
pub async fn signout(app_data: State<'_, Mutex<AppData>>, sync_guard: State<'_, SyncGuard>, app_handle: AppHandle) -> Result<(), String> {
    // Following code triggeres a sync cycle to occur and ensures its complete before completingt the signout
    let trigger_cycle_completed = app_handle.state::<SyncCycleCompleted>();
    let trigger_cycle = app_handle.state::<TriggerSyncCycle>();
    trigger_cycle.0.notify_one();
    trigger_cycle_completed.0.notified().await;

    let _guarded = sync_guard.0.lock().await;
    // If we move the sign out routine elsewhere (i.e. to signout on expired token),
    //   make sure above lock is left out
    {
        let mut data = app_data.lock().unwrap();
        // data.data_store.get_mut().expect("No data store??").reset_data();
        data.reset_data();
    
        data.loaded_tx.send(LoadedState::Login).expect("Could not send loaded state update");
    }
    
    // drop(data); // I am sick of using scopes

    emit_load_updated(app_handle);

    Ok(())
}

async fn sync_data_with_backend(pool: &Pool<Sqlite>, client: &ApiClient, app_data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    {
        let mut data = app_data.lock().unwrap();
        let _discarded = data.data_store.take();
    }

    sync_lifting_types(pool, client).await
        .map_err(|err| format!("SQL sync of lift_types error: {:?}", err))
        .map_log_and_err("Issue syncing lifting type data with backend_sync") ?;
    local_sql_load(pool.clone(), app_data).await
        .map_err(|err| format!("Loading data from sQL error: {:?}", err))
        .map_log_and_err("Issue loading data from disk") ?;

    Ok(())
}

async fn attempt_token_retrieval(client: &mut ApiClient, username: String, password: String) -> Result<(), String> {
    let mut attempt_no = 1;
    loop {
        let token_result = client.new_token_with_login(username.clone(), password.clone()).await;

        match token_result {
            Err(ApiError::Timeout(ref err) | ApiError::ConnectionFailed(ref err)) => {
                log::warn!("Failure on network for token retrieval on attempt {}: error {:?}", attempt_no, err);
            }
            Err(ApiError::Unauthorized(ref err) | ApiError::Forbidden(ref err)) => {
                log::info!("Failed login attempt, error {:?}", err);
                break token_result.map_err(|err| 
                    (err, "Incorrect credentials".to_string()
                ));
            }
            _ => {
                break token_result.map_err(|err| {
                    let msg = err.to_string();
                    (err, msg)
                });
            }
        }

        if attempt_no >= 5 {
            let err_msg = format!("Terminating attempts to connect to api - final result {:?}", token_result);
            log::error!("{}", err_msg);
            let err_msg = "Attempted to connect to cloud too many times".to_string();
            break token_result.map_err(|err| (err, err_msg));
        }
        attempt_no += 1;
        tokio::time::sleep(Duration::from_secs(2)).await;
    }.map_err(|(_err, msg)| msg) ?;

    Ok(())
}