use std::{collections::HashMap};

use chrono::{DateTime, Utc};
use sqlx::{SqlitePool, prelude::FromRow};
use uuid::Uuid;

use crate::{data::{Duration, ExerciseId, ExerciseIdToSessionMap, LiftInfo, LiftInfoMap, LiftSetUnWeighted, LiftSetWeighted, LiftSets, LiftTypeId, LiftTypeMap, RunId, RunInfo, RunInfoMap, SessionDateTime, SessionId, SessionInfo, SessionInfoMap, SessionType, TimeToSessionMap}, init::sql_load::SQLLoadError};

pub async fn load_sessions(lift_types: &LiftTypeMap, pool: &SqlitePool) -> Result<(SessionInfoMap, ExerciseIdToSessionMap, TimeToSessionMap, LiftInfoMap, RunInfoMap), SQLLoadError> {
    log::info!("Loading sessions");
    let session_entries: Vec<SqlEntrySession> = sqlx::query_as(
        "SELECT
            *
        FROM sessions
        WHERE
            sync_status != 'pending_delete'
        ;"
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
                    start: e.start,
                    end: e.end,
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
        .filter_map(|(id, info)| info.duration.start.map(|start_time| (SessionDateTime(start_time), *id)))
        .collect();

    Ok((session_infos, exercise_id_to_session, time_to_session, lift_infos, run_infos))
}

#[derive(FromRow)]
struct SqlEntrySession {
    id: Uuid,
    notes: String,
    
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,

    run_info_id: Option<Uuid>,
}

type SessionToLiftInfoIdMap = HashMap<SessionId, Vec<ExerciseId>>; // If a session is lift type, all lift infos under it are stored here
type ExerciseIdToSetsMap = HashMap<ExerciseId, Vec<SqlEntryLiftSet>>;

async fn load_lift_infos(lift_types: &LiftTypeMap, lift_sessions: &Vec<SessionId>, pool: &SqlitePool) -> Result<(LiftInfoMap, SessionToLiftInfoIdMap, ExerciseIdToSessionMap), SQLLoadError> {
    let lift_info_entries: Vec<SqlEntryLiftInfo> = {
        let question_operator_str = std::iter::repeat("?")
            .take(lift_sessions.len())
            .collect::<Vec<_>>()
            .join(", ");
        let query_str = format!("SELECT
                *
            FROM lift_infos
            WHERE 
                session_id IN ({})
                AND sync_status != 'pending_delete'
            ",
            question_operator_str,
        );

        log::info!("Loading lift infos from sessions");
        let mut query  = sqlx::query_as(&query_str);
        for SessionId(id) in lift_sessions {
            query = query.bind(id);
        }
        query.fetch_all(pool).await?
    };

    let session_to_lift_info_ids = {
        let mut map: SessionToLiftInfoIdMap = lift_sessions.iter()
            .map(|id| (*id, vec![]))
            .collect();

        for entry in &lift_info_entries {
            let session_id = SessionId(entry.session_id);
            // if !map.contains_key(&session_id) {
            //     map.insert(session_id, vec![]);
            // }

            map.get_mut(&session_id).expect("Session id should exist already")
                .push(ExerciseId(entry.id));
        }

        map
    };

    // Set data retrieval
    let lift_set_entries: Vec<SqlEntryLiftSet> = {
        let question_operator_str = std::iter::repeat("?")
            .take(lift_info_entries.len())
            .collect::<Vec<_>>()
            .join(", ");
        let query_str = format!("
            SELECT
                *
            FROM lift_sets
            WHERE 
                lift_info_id IN ({})
                AND sync_status != 'pending_delete' 
            ORDER BY lift_info_id, order_idx",
            question_operator_str,
        );

        log::info!("Loading lift sets from lift infos");
        let mut query  = sqlx::query_as(&query_str);
        for SqlEntryLiftInfo { id, .. } in lift_info_entries.iter() {
            query = query.bind(id);
        }
        query.fetch_all(pool).await?
    };
    let lift_info_id_to_sets: ExerciseIdToSetsMap = {
        let mut map: ExerciseIdToSetsMap = lift_info_entries.iter()
            .map(|entry| (ExerciseId(entry.id), vec![]))
            .collect();
        
        for entry in lift_set_entries {
            let lift_info_id = ExerciseId(entry.lift_info_id);
            // if !map.contains_key(&lift_info_id) {
            //     map.insert(lift_info_id, vec![]);
            // }
            map.get_mut(&lift_info_id).expect("Exercise id should be present")
                .push(entry);
        }

        map
    };

    let exercise_id_to_session_map: ExerciseIdToSessionMap = lift_info_entries.iter()
        .map(|entry| (ExerciseId(entry.id), SessionId(entry.session_id)))
        .collect();
    let lift_infos: LiftInfoMap = lift_info_entries.into_iter()
        .map(|entry| (ExerciseId(entry.id), entry.into_lift_info(&lift_info_id_to_sets, lift_types)))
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
    fn into_lift_info(self, lift_info_id_to_sets: &ExerciseIdToSetsMap, lift_types: &LiftTypeMap) -> LiftInfo {
        let lift_type_id = LiftTypeId(self.lift_type_id);
        let exercise_id = ExerciseId(self.id);

        // println!("Into lift info: lift type {:?}, sets: {:?}", lift_types[&lift_type_id].name, lift_info_id_to_sets[&exercise_id]);

        use crate::data::LiftIsWeighted::*;
        LiftInfo {
            exercise_id,
            lift_type_id,
            sets: match lift_types[&lift_type_id].is_weighted {
                Weighted => { 
                    let sets = lift_info_id_to_sets[&exercise_id].iter()
                        .map(|set_entry| {
                            LiftSetWeighted {
                                reps: set_entry.reps,
                                weight_lb: set_entry.weight.expect("This should be weighted!"),
                            }
                        })
                        .collect();
                    LiftSets::Weighted(sets) 
                },
                UnWeighted => { 
                    let sets = lift_info_id_to_sets[&exercise_id].iter()
                        .map(|set_entry| {
                            LiftSetUnWeighted {
                                reps: set_entry.reps,
                            }
                        })
                        .collect();
                    LiftSets::UnWeighted(sets) 
                },
            },
        }
    }
}
#[derive(FromRow, Debug)]
struct SqlEntryLiftSet {
    reps: i32,
    weight: Option<i32>,

    lift_info_id: Uuid,
    // order_idx: i32, 
}

async fn load_run_infos(run_info_ids: &Vec<RunId>, pool: &SqlitePool) -> Result<RunInfoMap, SQLLoadError> {
    let question_operator_str = std::iter::repeat("?")
            .take(run_info_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
    let query_str = format!("SELECT
            *
        FROM run_infos
        WHERE 
            id IN ({})
            AND sync_status != 'pending_delete'    
        ;",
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
            // run_id: RunId(self.id),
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