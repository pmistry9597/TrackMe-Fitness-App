use std::sync::Mutex;

use chrono::{DateTime, TimeDelta, Utc};
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::{app_data::AppData, data::{AddIdOnSource, AddSessionUIType, DataStore, Duration, DurationUpdate, DurationUpdateEndOrElapsed, RemoveIdOnSource, ResolveIdOnSource, RunId, RunInfo, SessionDateTime, SessionEventInfo, SessionId, SessionInfo, SessionType, SessionUIInfo}, sync::{SetNotesBuilder, SyncOperation}};

#[tauri::command]
pub async fn get_all_session_ids(data: State<'_, Mutex<AppData>>) -> Result<Vec<SessionId>, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    Ok(data_store.get_all_session_ids())
}

#[tauri::command]
pub async fn get_session_ui_info(session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<SessionUIInfo, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");
    let session_id = session_id.resolve(data_store)
            .ok_or("Could not find corresponding session id") ?;
    Ok(SessionUIInfo::from_session_info(session_id, data_store))
}

#[tauri::command]
pub async fn add_session(add_session_type: AddSessionUIType, data: State<'_, Mutex<AppData>>) -> Result<SessionId, String> {
    let mut data = data.lock().unwrap();
    let data_store = data.data_store.get_mut().expect("Store should be initialized");

    let session_type = match add_session_type {
        AddSessionUIType::Lift => SessionType::Lift { lift_info_ids: vec![], },
        AddSessionUIType::Run => {
            let run_id = RunId ( Uuid::now_v7() );
            let new_info = RunInfo { run_id, distance: None, };
            run_id.add_to_source(new_info, data_store);
            SessionType::Run { run_id: Some(run_id) }
        },
    };

    let new_session_id = SessionId( Uuid::now_v7() );
    let session_info = SessionInfo {
        session_id: new_session_id,
        session_type,
        notes: "".into(),
        duration: Duration{
            start: None,
            end: None,
        },
    };
    new_session_id.add_to_source(session_info, data_store);

    Ok(new_session_id)
}

#[tauri::command]
pub async fn remove_session(session_id: SessionId, data: State<'_, Mutex<AppData>>, app: AppHandle) -> Result<(), String> {
    let mut data = data.lock().unwrap();

    data.replace_active_session(None, &app);
    
    let data_store = data.data_store.get_mut().expect("Store should be initialized");
    session_id.remove_from_source(data_store).or(Err("Failed to remove session id".into()))
}

#[tauri::command]
pub async fn set_active_session(session_id: Option<SessionId>, data: State<'_, Mutex<AppData>>, app: AppHandle) -> Result<(), String> {
    let mut data = data.lock().unwrap();

    data.replace_active_session(session_id.clone(), &app);

    // data.active_session_id = session_id;

    Ok(())
}

#[tauri::command]
pub async fn get_active_session(data: State<'_, Mutex<AppData>>) -> Result<Option<SessionId>, String> {
    let data = data.lock().unwrap();
    Ok(data.active_session_id)
}

#[tauri::command]
pub async fn set_session_notes(notes: String, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let syncer = {
        let mut data = data.lock().unwrap();
        let data_store = data.data_store.get_mut().expect("Store should be initialized");
        
        session_id.resolve_mut(data_store).ok_or("Could not find session id")?
            .notes = notes.clone();
        
        data_store.get_syncer().clone()
    };
    
    SetNotesBuilder::default()
        .notes(notes)
        .session_id(session_id)
        .build().expect("Failed to construct SetNotes operation struct??")
        .execute(&syncer)
        .await ?;


    // log::info!("Updating notes in SQLx");
    // let handle = tokio::runtime::Handle::current();
    // let pool = data_store.get_sqlx_pool().clone();
    // let SessionId(session_id_inner) = session_id;
    // let thread_handle = std::thread::spawn(move || -> Result<_, _> {
    //     handle.block_on(async {
    //         sqlx::query(
    //             "UPDATE sessions 
    //             SET notes = ?
    //             WHERE id = ?"
    //         )
    //         .bind(notes)
    //         .bind(session_id_inner)
    //         .execute(&pool)
    //         .await
    //         // .or::<()>(Err(()))
    //     })
    // });
    // thread_handle.join().expect("Should not fail to spin off sqlx query here")
    //     .expect("SQL update of session should not fail");

    Ok(())
}

#[tauri::command]
pub async fn set_session_time(duration: DurationUpdate, session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    fn parse_time(rfc3339: &Option<String>) -> Result<Option<DateTime<Utc>>, String> {
        match &rfc3339 {
            None => Ok(None),
            Some(rfc3339) => Ok(Some(DateTime::parse_from_rfc3339(&rfc3339)
                    .or::<String>(Err("Could not parse time".into())) ?.into())),
        }
    }
    let start_time = parse_time(&duration.start_rfc3339) ?;
    // let end_time = parse_time(&duration.end_rfc3339) ?;
    let end_time = match duration.end_or_elapsed {
        Some(end_or_elapsed) => {
            match end_or_elapsed {
                DurationUpdateEndOrElapsed::EndRfc3339(rfc3339) => {
                    Some(DateTime::parse_from_rfc3339(&rfc3339)
                            .or::<String>(Err("Could not parse time".into())) ?.into())
                },
                DurationUpdateEndOrElapsed::ElapsedMins(mins) => {
                    let start_time = start_time.ok_or("Can no longer set end time without start time") ?;
                    let delta = TimeDelta::minutes(mins);
                    Some(start_time + delta)
                },
            }
        },
        None => None,
    };

    fn update_time_to_session_entry_if_new(session_id: SessionId, old_start_time: Option<DateTime<Utc>>, new_start_time: Option<DateTime<Utc>>, source: &mut DataStore) {
        if let Some(new_start_time) = new_start_time {
            // println!("New start time");

            if let Some(old_start_time) = old_start_time {
                log::info!("Removing time_to_session entry");
                SessionDateTime(old_start_time).remove_from_source(source)
                        .expect("Session should have time_to_session entry if start is not None");
            }
            log::info!("Adding time_to_session entry");
            SessionDateTime(new_start_time).add_to_source(session_id, source);

            // println!("Start {:?}", SessionDateTime(new_start_time));
        }
    }

    match (start_time, end_time) {
        (None, None) => {},
        (start_time, end_time) => {
            let mut data = data.lock().unwrap();
            let data_store = data.data_store.get_mut().expect("Store should be initialized");       

            let session = session_id.resolve(data_store).expect("Could not find session id??");
            let old_start_time = session.duration.start;
            update_time_to_session_entry_if_new(session_id, old_start_time, start_time, data_store);
            
            let session = session_id.resolve_mut(data_store).expect("Could not find session id??");

            if let Some(new_start_time_val) = start_time {
                if let Some(_) = end_time {
                    session.duration.end = end_time;
                } else {
                    if let Some(_) = session.duration.end {
                        session.duration.end = Some(new_start_time_val + session.duration.generate_timedelta().unwrap());
                    }
                }
                session.duration.start = start_time;
            }
            
            log::info!("Updating time in SQLx");
            let start_time_update = session.duration.start;
            let end_time_update = session.duration.end;
            let handle = tokio::runtime::Handle::current();
            let pool = data_store.get_sqlx_pool().clone();
            let thread_handle = std::thread::spawn(move || -> Result<_, _> {
                handle.block_on(async {
                    sqlx::query(
                        "UPDATE sessions 
                        SET start = $1, end = $2
                        WHERE id = $3"
                    )
                    .bind(start_time_update).bind(end_time_update)
                    .bind(session_id.0)
                    .execute(&pool)
                    .await
                    // .or::<()>(Err(()))
                })
            });
            thread_handle.join().expect("Should not fail to spin off sqlx query here")
                .expect("SQL update of session should not fail");
        },
    };

    // let data = data.lock().unwrap();
    // let data_store = data.data_store.get().expect("Store should be initialized");
    // let session = session_id.resolve(data_store).unwrap();
    // println!("Start and end time: {:?} {:?}", session.duration.start, session.duration.end);
    // println!("Time to session: {:?}", data_store.time_to_session);

    Ok(())
}

#[tauri::command]
pub async fn generate_session_event_info(session_id: SessionId, data: State<'_, Mutex<AppData>>) -> Result<Option<SessionEventInfo>, String> {
    let data = data.lock().unwrap();
    let data_store = data.data_store.get().expect("Store should be initialized");

    let session = session_id.resolve(data_store).expect("Could not find session id??");

    Ok(SessionEventInfo::from_session_info(session, data_store))
}

#[tauri::command]
pub async fn get_calendar_session_id(data: State<'_, Mutex<AppData>>) -> Result<Option<SessionId>, String> {
    let data = data.lock().unwrap();
    Ok(data.calendar_session_id)
}
#[tauri::command]
pub async fn set_calendar_session_id(session_id: Option<SessionId>, data: State<'_, Mutex<AppData>>) -> Result<(), String> {
    let mut data = data.lock().unwrap();
    data.calendar_session_id = session_id;
    Ok(())
}