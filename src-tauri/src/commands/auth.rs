use std::{sync::Mutex, time::Duration};

use tauri::{AppHandle, State};

use crate::{app_data::{AppData, LoadedState}, backend_sync::{ApiClient, error::ApiError}, util::emit_to_ui::emit_load_updated};

#[tauri::command]
pub async fn try_login(_username: String, _password: String, data: State<'_, Mutex<AppData>>,  app_handle: AppHandle) -> Result<(), String> {
    let delay = tokio::time::sleep(Duration::from_secs(5));

    // Remember, main reason for all these scopes is to allow the locks to die and awaits to succeed
    //      WITHOUT losing Send status for this command (Tauri hates that!)

    let mut client = {
        let mut data = data.lock().unwrap();
        data.api_client.take()
            .ok_or("Unanticipated initialization error".to_string()) ?
    };

    // Deal with token_result once we've put the client back
    let token_result = attempt_token_retrieval(&mut client).await;
    
    // TODO: move lift_types pulling to here

    {
        let data = data.lock().unwrap();
        data.api_client.set(client)
            .map_err(|_err| "Failure in setting up api client".to_string()) ?;
        token_result ?;

        data.loaded_tx.send(LoadedState::Ready).expect("Could not send loaded state update");
    }

    emit_load_updated(app_handle);

    delay.await; // Just let the splash appear again!

    Ok(())
}

async fn attempt_token_retrieval(client: &mut ApiClient) -> Result<(), String> {
    let mut attempt_no = 1;
    loop {
        let token_result = client.get_new_token().await;
        if let Err(ApiError::Network(ref err)) = token_result {
            log::warn!("Failure on network for token retrieval on attempt {}: error {:?}", attempt_no, err);
        } else {
            break token_result.map_err(|err| {
                let msg = err.to_string();
                (err, msg)
            });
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