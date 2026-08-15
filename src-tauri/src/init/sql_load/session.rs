use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{SqlitePool, prelude::FromRow};
use uuid::Uuid;

use crate::{data::{Duration, ExerciseId, ExerciseIdToSessionMap, LiftInfo, LiftInfoMap, LiftSets, LiftTypeId, LiftTypeMap, RunId, RunInfo, RunInfoMap, SessionDateTime, SessionId, SessionInfo, SessionInfoMap, SessionType, TimeToSessionMap}, init::sql_load::SQLLoadError};

pub async fn load_sessions(lift_types: &LiftTypeMap, pool: &SqlitePool) -> Result<(SessionInfoMap, ExerciseIdToSessionMap, TimeToSessionMap, LiftInfoMap, RunInfoMap), SQLLoadError> {
    log::info!("Loading sessions");
    let session_entries: Vec<SqlEntrySession> = sqlx::query_as(
        "SELECT
            *
        FROM sessions"
    )
    .fetch_all(pool)
    .await?;

    let (lift_sessions, run_info_ids) = extract_lift_ids_and_run_ids(&session_entries);
    // if !lift_sessions.is_empty() { todo!("Add lift session lookup and filling pls!") }

    let run_infos = load_run_infos(&run_info_ids, pool).await?;
    let (lift_infos, session_to_lift_info_ids, exercise_id_to_session) = load_lift_infos(&lift_types, &lift_sessions, pool).await?;

    let session_infos: SessionInfoMap = session_entries.iter()
        .map(|e| {
            let session_id = SessionId(e.id);
            SessionInfo {
                session_id,
                notes: e.notes.clone(),

                duration: Duration {
                    start: Some(e.start),
                    end: Some(e.end),
                },

                session_type: match e.run_info_id {
                    Some(id) => SessionType::Run { run_id: Some(RunId(id)) },
                    None => SessionType::Lift { lift_info_ids: session_to_lift_info_ids[&session_id].clone() },
                },
                // SessionType::Run { run_id: e.run_info_id.map(|id| RunId(id)) },
            }
        })
        .map(|info| (info.session_id, info))
        .collect();
    let time_to_session: TimeToSessionMap = session_infos.iter()
        .map(|(id, info)| (SessionDateTime(info.duration.start.unwrap()), *id))
        .collect();

    Ok((session_infos, exercise_id_to_session, time_to_session, lift_infos, run_infos))
}

#[derive(FromRow)]
struct SqlEntrySession {
    id: Uuid,
    notes: String,
    
    start: DateTime<Utc>,
    end: DateTime<Utc>,

    run_info_id: Option<Uuid>,
}

type SessionToLiftInfoIdMap = HashMap<SessionId, Vec<ExerciseId>>; // If a session is lift type, all lift infos under it are stored here

async fn load_lift_infos(lift_types: &LiftTypeMap, lift_sessions: &Vec<SessionId>, pool: &SqlitePool) -> Result<(LiftInfoMap, SessionToLiftInfoIdMap, ExerciseIdToSessionMap), SQLLoadError> {
    let question_operator_str = std::iter::repeat("?")
            .take(lift_sessions.len())
            .collect::<Vec<_>>()
            .join(", ");
    let query_str = format!("SELECT
            *
        FROM lift_infos
        WHERE session_id IN ({})",
        question_operator_str,
    );

    log::info!("Loading lift infos from sessions");
    let mut query  = sqlx::query_as(&query_str);
    for SessionId(id) in lift_sessions {
        query = query.bind(id);
    }

    let lift_info_entries: Vec<SqlEntryLiftInfo> = query.fetch_all(pool).await?;

    let session_to_lift_info_ids = {
        let mut map = HashMap::new();

        for entry in &lift_info_entries {
            let session_id = SessionId(entry.session_id);
            if !map.contains_key(&session_id) {
                map.insert(session_id, vec![]);
            }

            map.get_mut(&session_id).expect("Session id should exist already")
                .push(ExerciseId(entry.id));
        }

        map
    };

    let exercise_id_to_session_map: ExerciseIdToSessionMap = lift_info_entries.iter()
        .map(|entry| (ExerciseId(entry.id), SessionId(entry.session_id)))
        .collect();
    let lift_infos: LiftInfoMap = lift_info_entries.into_iter()
        .map(|entry| (ExerciseId(entry.id), entry.into_lift_info(lift_types)))
        .collect();

    Ok((lift_infos, session_to_lift_info_ids, exercise_id_to_session_map))
}

#[derive(FromRow)]
struct SqlEntryLiftInfo {
    id: Uuid,
    lift_type_id: Uuid,
    session_id: Uuid,
}
impl SqlEntryLiftInfo {
    fn into_lift_info(self, lift_types: &LiftTypeMap) -> LiftInfo {
        let lift_type_id = LiftTypeId(self.lift_type_id);
        use crate::data::LiftIsWeighted::*;
        LiftInfo {
            exercise_id: ExerciseId(self.id),
            lift_type_id,
            sets: match lift_types[&lift_type_id].is_weighted {
                Weighted => { LiftSets::Weighted(vec![]) },
                UnWeighted => { LiftSets::UnWeighted(vec![])  },
            },
        }
    }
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