use chrono::{DateTime, Utc};
use sqlx::{SqlitePool, prelude::FromRow};
use uuid::Uuid;

use crate::{data::{Duration, RunId, RunInfo, RunInfoMap, SessionDateTime, SessionId, SessionInfo, SessionInfoMap, SessionType, TimeToSessionMap}, init::sql_load::SQLLoadError};

pub async fn load_sessions(pool: &SqlitePool) -> Result<(SessionInfoMap, TimeToSessionMap, RunInfoMap), SQLLoadError> {
    log::info!("Loading sessions");
    let session_entries: Vec<SqlEntrySession> = sqlx::query_as(
        "SELECT
            *
        FROM sessions"
    )
    .fetch_all(pool)
    .await?;

    let (lift_sessions, run_info_ids) = extract_lift_ids_and_run_ids(&session_entries);
    if !lift_sessions.is_empty() { todo!("Add lift session lookup and filling pls!") }

    let run_infos = load_run_infos(&run_info_ids, pool).await?;

    let session_infos: SessionInfoMap = session_entries.iter()
        .map(|e| {
            SessionInfo {
                session_id: SessionId(e.id),
                notes: e.notes.clone(),

                duration: Duration {
                    start: Some(e.start),
                    end: Some(e.end),
                },

                session_type: SessionType::Run { run_id: e.run_info_id.map(|id| RunId(id)) },
            }
        })
        .map(|info| (info.session_id, info))
        .collect();
    let time_to_session: TimeToSessionMap = session_infos.iter()
        .map(|(id, info)| (SessionDateTime(info.duration.start.unwrap()), *id))
        .collect();

    Ok((session_infos, time_to_session, run_infos))
}

#[derive(FromRow)]
struct SqlEntrySession {
    id: Uuid,
    notes: String,
    
    start: DateTime<Utc>,
    end: DateTime<Utc>,

    run_info_id: Option<Uuid>,
}

async fn load_run_infos(run_info_ids: &Vec<RunId>, pool: &SqlitePool) -> Result<RunInfoMap, SQLLoadError> {
    let question_operator_str = std::iter::repeat("?")
            .take(run_info_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
    let query_str = format!("SELECT
            *
        FROM run_infos
        WHERE id IN ({})",
        question_operator_str,
    );

    log::info!("Loading run ids from sessions");
    let mut query  = sqlx::query_as(&query_str);
    for RunId(id) in run_info_ids {
        query = query.bind(id);
    }

    let run_info_entries: Vec<SqlEntryRunInfo> = query.fetch_all(pool).await?;
    let run_infos = run_info_entries.into_iter()
        .map(|e| (RunId(e.id), e.to_info()))
        .collect();

    Ok(run_infos)
}
#[derive(FromRow)]
struct SqlEntryRunInfo {
    id: Uuid,
    distance: f64,
}
impl SqlEntryRunInfo {
    fn to_info(self) -> RunInfo {
        RunInfo {
            run_id: RunId(self.id),
            distance: Some(self.distance),
        }
    }
}

fn extract_lift_ids_and_run_ids(session_entries: &Vec<SqlEntrySession>) -> (Vec<SessionId>, Vec<RunId>) {
    let mut lift_sessions = Vec::<SessionId>::new();
    let mut run_info_ids = Vec::<RunId>::new();

    for e in session_entries.iter() {
        match e.run_info_id {
            Some(run_id) => run_info_ids.push(RunId(run_id)),
            None => lift_sessions.push(SessionId(e.id)),
        }
    }

    (lift_sessions, run_info_ids)
}