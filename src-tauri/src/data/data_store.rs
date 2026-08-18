use std::{collections::{BTreeMap, HashMap}, ops::RangeBounds};

use derive_builder::Builder;
use sqlx::{SqlitePool};

use crate::{data::{AddIdOnSource, ExerciseId, IterateOverRangeOnSource, LiftCategory, LiftCategoryId, LiftInfo, LiftType, LiftTypeId, RemoveIdOnSource, ResolveIdOnSource, RunId, RunInfo, SessionDateTime, SessionId, SessionInfo, SessionType}, sync::Syncer};

pub type LiftCategoryMap = HashMap<LiftCategoryId, LiftCategory>;
pub type LiftTypeMap = HashMap<LiftTypeId, LiftType>;
pub type SessionInfoMap = HashMap<SessionId, SessionInfo>;
pub type RunInfoMap = HashMap<RunId, RunInfo>;
pub type LiftInfoMap = HashMap<ExerciseId, LiftInfo>;
pub type ExerciseIdToSessionMap = HashMap<ExerciseId, SessionId>;
pub type TimeToSessionMap = BTreeMap<SessionDateTime, SessionId>;

#[derive(Clone, Builder, Debug)]
pub struct DataStore {
    session_infos: SessionInfoMap,
    exercise_id_to_session: ExerciseIdToSessionMap,
    time_to_session: TimeToSessionMap,

    lift_infos: LiftInfoMap,
    run_infos: RunInfoMap,

    // Data that does not change throughout app usage:

    lift_types: LiftTypeMap, // Woohoo took a long time to get to storing data in a sophisticated way.

    lift_categories: LiftCategoryMap,
    
    sqlx_pool: SqlitePool, // TODO: delete!
    syncer: Syncer,
}

impl DataStore {
    pub fn get_sqlx_pool(&self) -> &SqlitePool {
        &self.sqlx_pool
    }
    pub fn get_syncer(&self) -> &Syncer { &self.syncer }

    pub fn remove_exercise_id(&mut self, exercise_id: &ExerciseId) -> Result<(), ()> {
        self.lift_infos.remove(exercise_id).map(|_| ()).ok_or(())?;

        let session_id = self.exercise_id_to_session.get(exercise_id).expect("Could not find session for exercise id??").clone();
        let session = session_id.resolve_mut(self).unwrap();
        match &mut session.session_type {
            SessionType::Lift { lift_info_ids } => {
                lift_info_ids.retain(|v| v != exercise_id);
            },
            SessionType::Run { run_id: _ } => {
                panic!("Why removing exercise id from a run??")
            },
        };
        
        log::info!("Removing lift info from SQLx");
        let handle = tokio::runtime::Handle::current();
        let pool = self.sqlx_pool.clone();
        let exercise_id_inner = exercise_id.0;
        let thread_handle = std::thread::spawn(move || -> Result<(), ()> {
            handle.block_on(async {
                sqlx::query("DELETE FROM lift_infos WHERE id = $1")
                    .bind(&exercise_id_inner)
                    .execute(&pool)
                    .await
                    .or::<()>(Err(()))
            }).map(|_r| ())
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")?;

        self.exercise_id_to_session.remove(&exercise_id).ok_or(())?;

        Ok(())
    }
    pub fn add_lift(&mut self, lift_info: LiftInfo, session_id: &SessionId) -> Result<(), ()> {
        let exercise_id = lift_info.exercise_id.clone();
        self.lift_infos.insert(exercise_id.clone(), lift_info.clone());

        let session = session_id.resolve_mut(self).ok_or(()) ?;
            // .lift_info_ids.push(exercise_id.clone());
    
        match &mut session.session_type {
            SessionType::Lift { lift_info_ids } => {
                // lift_info_ids.retain(|v| v != exercise_id)
                lift_info_ids.push(exercise_id.clone());
            },
            SessionType::Run { run_id: _ } => {
                panic!("Why removing exercise id from a run??")
            },
        };

        self.exercise_id_to_session.insert(exercise_id, *session_id);

        log::info!("Adding lift info in SQLx");
            let handle = tokio::runtime::Handle::current();
            let pool = self.get_sqlx_pool().clone();
            let ExerciseId(lift_info_id) = exercise_id;
            let LiftTypeId(lift_type_id_inner) = lift_info.lift_type_id;
            let SessionId(session_id_inner) = *session_id;
            let thread_handle = std::thread::spawn(move || -> Result<_, _> {
                handle.block_on(async {
                    sqlx::query(
                        "INSERT INTO lift_infos 
                            (id, lift_type_id, session_id) VALUES(?, ?, ?)"
                    )
                    .bind(lift_info_id)
                    .bind(lift_type_id_inner)
                    .bind(session_id_inner)
                    .execute(&pool)
                    .await
                    // .or::<()>(Err(()))
                })
            });
            thread_handle.join().expect("Should not fail to spin off sqlx query here")
                .expect("SQL adding of lift should not fail");

        Ok(())
    }

    // TODO: remove this and replace with TimeInterval or DateTimeAcessor to retriev SessionInfos
    pub fn get_all_session_ids(&self) -> Vec<SessionId> { self.session_infos.keys().map(|k| k.clone()).collect() }
}

impl ResolveIdOnSource for SessionId {
    type DataType = SessionInfo;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.session_infos.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.session_infos.get_mut(self)
    }
}
impl AddIdOnSource for SessionId {
    type DataType = SessionInfo;
    type Source = DataStore;

    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
        source.session_infos.insert(*self, data.clone());

        log::info!("Adding session to SQLx");
        let handle = tokio::runtime::Handle::current();
        let pool = source.sqlx_pool.clone();
        let id = self.0;
        let is_lift = matches!(data.session_type, SessionType::Lift { .. });
        let run_info_id = if let 
                SessionType::Run { run_id } = data.session_type 
                { run_id.map(|id| id.0) } else { None };
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                sqlx::query(
                    "INSERT INTO sessions (id, notes, start, end, run_info_id, is_lift) VALUES(?, ?, ?, ?, ?, ?)"
                )
                .bind(id).bind(data.notes).bind(data.duration.start)
                .bind(data.duration.end).bind(run_info_id).bind(is_lift)
                .execute(&pool)
                .await
                // .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL add should not fail");
    }
}

impl ResolveIdOnSource for LiftCategoryId {
    type DataType = LiftCategory;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.lift_categories.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.lift_categories.get_mut(self)
    }
}

impl ResolveIdOnSource for ExerciseId {
    type DataType = LiftInfo;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.lift_infos.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.lift_infos.get_mut(self)
    }
}
impl ResolveIdOnSource for RunId {
    type DataType = RunInfo;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.run_infos.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.run_infos.get_mut(self)
    }
}
impl AddIdOnSource for RunId {
    type DataType = RunInfo;
    type Source = DataStore;

    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
        source.run_infos.insert(*self, data.clone());

        log::info!("Adding run info to SQLx");
        let handle = tokio::runtime::Handle::current();
        let pool = source.sqlx_pool.clone();
        let id = data.run_id.0;
        let distance = data.distance;
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                sqlx::query(
                    "INSERT INTO run_infos (id, distance) VALUES(?, ?)"
                )
                .bind(id).bind(distance)
                .execute(&pool)
                .await
                // .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL add should not fail");
    }
}

// impl AddIdOnSource for ExerciseId {
//     type DataType = LiftInfo;
//     type Source = DataStore;

//     fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
//         source.lift_infos.insert(self.clone(), data);
//     }
// }
// impl RemoveIdOnSource for ExerciseId {
//     type DataType = LiftInfo;
//     type Source = DataStore;

//     fn remove_from_source(&self, source: &mut Self::Source) -> Result<(), ()> {
//         source.lift_infos.remove(self).map(|_| ()).ok_or(())?;
//         // source.order.retain(|v| v != self);

//         // let session_id = source.exercise_id_to_session.get(self).expect("Could not find session for exercise id??").clone();
//         // let session = session_id.resolve_mut(source).unwrap();
//         // session.lift_info_ids.retain(|v| v != self);

//         // source.exercise_id_to_session.remove(self).ok_or(())?;

//         Ok(())
//     }
// }

impl AddIdOnSource for SessionDateTime {
    type DataType = SessionId;
    type Source = DataStore;

    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
        source.time_to_session.insert(self.clone(), data);
    }
}

impl RemoveIdOnSource for SessionDateTime {
    type DataType = SessionId;
    type Source = DataStore;

    fn remove_from_source(&self, source: &mut Self::Source) -> Result<(), ()> {
        source.time_to_session.remove(self).map(|_| ()).ok_or(())
    }
}

impl<'a, R> IterateOverRangeOnSource<'a> for R
    where R : RangeBounds<SessionDateTime>
{
    type KeyType = SessionDateTime;
    type ValueType = SessionId;
    type Source = DataStore;

    fn iterate_over(self, source: &'a Self::Source) -> Option<impl DoubleEndedIterator<Item = (&'a Self::KeyType, &'a Self::ValueType)>> {
        Some(source.time_to_session.range(self))
    }
}

impl RemoveIdOnSource for SessionId {
    type DataType = SessionId;
    type Source = DataStore;

    fn remove_from_source(&self, source: &mut Self::Source) -> Result<(), ()> {
        log::info!("Removing session id {:?}", self);

        let session = self.resolve(source).ok_or(())?;

        let lift_info_ids = if let SessionType::Lift { lift_info_ids } = &session.session_type {
            lift_info_ids.clone()
        } else {
            vec![]
        };

        let session_type = session.session_type.clone();

        if let Some(old_start_time) = session.duration.start {
            log::info!("Removing time_to_session entry {:?}", old_start_time);
            SessionDateTime(old_start_time).remove_from_source(source)
                    .expect("Session should have time_to_session entry if start is not None");
        }

        if let SessionType::Run { run_id: Some(inner_run_id) } = session_type {
            source.run_infos.remove(&inner_run_id);
        }

        for exercise_id in lift_info_ids {
            let exercise_id = exercise_id.clone();
            source.exercise_id_to_session.remove(&exercise_id).ok_or(())?;
        }

        log::info!("Session removal from SQLx");

        let handle = tokio::runtime::Handle::current();
        let session_id = self.0;
        let pool = source.sqlx_pool.clone();
        let thread_handle = std::thread::spawn(move || -> Result<(), ()> {
            handle.block_on(async {
                sqlx::query("DELETE FROM sessions WHERE id = $1")
                    .bind(session_id)
                    .execute(&pool)
                    .await
                    .or::<()>(Err(()))
            }).map(|_r| ())
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")?;

        source.session_infos.remove(self).map(|_| ()).ok_or(())
    }
}

impl ResolveIdOnSource for LiftTypeId {
    type DataType = LiftType;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.lift_types.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.lift_types.get_mut(self)
    }
}