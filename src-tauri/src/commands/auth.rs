use std::{sync::Mutex, time::Duration};

use tauri::State;

use crate::{app_data::AppData, backend_sync::{ApiClient, error::ApiError}};

#[tauri::command]
pub async fn try_login(username: String, password: String, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let delay = tokio::time::sleep(Duration::from_secs(1));

    let mut client = {
        let mut data = data.lock().unwrap();
        data.api_client.take()
            .ok_or("Unanticipated initialization error".to_string()) ?
    };

    attempt_token_retrieval(&mut client).await ?;

    {
        let data = data.lock().unwrap();
        data.api_client.set(client)
            .map_err(|_err| "Failure in setting up api client".to_string()) ?;
    }
    // let client = {
    //     let mut client = ApiClient::new("http://192.168.1.14:6000");
    //     // TODO: remove this when login added!
    //     //      => tho you probably want to reuse this retry for logins!
    //     let mut attempt_no = 1;
    //     loop {
    //         let token_result = client.get_new_token().await;
    //         if let Err(ApiError::Network(ref err)) = token_result {
    //             log::warn!("Failure on network for token retrieval on attempt {}: error {:?}", attempt_no, err);
    //         } else {
    //             break token_result.map_err(|err| {
    //                 let msg = err.to_string();
    //                 (err, msg)
    //             });
    //         }
    //         if attempt_no >= 5 {
    //             let err_msg = format!("Terminating attempts to connect to api - final result {:?}", token_result);
    //             log::error!("{}", err_msg);
    //             break token_result.map_err(|err| (err, err_msg));
    //         }
    //         attempt_no += 1;
    //         tokio::time::sleep(Duration::from_secs(2)).await;
    //     }.map_err(|(err, msg)| BackendSyncError::ApiError(err, msg)) ?;
        
    //     client
    // };

    delay.await; // Just let the splash appear again!

    Err(format!("Bruh what happened to my login??? {username} {password}"))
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