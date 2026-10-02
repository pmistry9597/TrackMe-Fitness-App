use std::{collections::{BTreeMap, HashMap}, ops::RangeBounds};

use derive_builder::Builder;
use sqlx::SqlitePool;

use crate::{data::{AddIdOnSource, ExerciseId, IterateOverRangeOnSource, LiftCategory, LiftCategoryId, LiftInfo, LiftType, LiftTypeId, RemoveIdOnSource, ResolveIdOnSource, RunId, RunInfo, SessionDateTime, SessionId, SessionInfo, SessionType}, sync::{AddLiftInfoBuilder, AddRunInfoBuilder, AddSessionBuilder, DeleteSessionBuilder, RemoveLiftInfoBuilder, SyncOperation, Syncer, SyncerBuilder}};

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

    username: Option<String>,
    
    // Honestly, this was a strange choice to put this in this object rather than app_state
    //      Didn't know it at the time, but this essentially is a neat user data object without below
    syncer: Syncer,
}

impl DataStore {
    // pub fn print_contents(&self) {
    //     log::info!("===== Data Store Contents: \n\n {:?}", self);
    // }

    pub fn set_username(&mut self, username: String) {
        self.username = Some(username);
    }
    pub fn get_username(&self) -> &Option<String> {
        &self.username
    }

    pub fn new_empty(pool: SqlitePool) -> Self {
        Self {
            session_infos: HashMap::new(),
            exercise_id_to_session: HashMap::new(),
            time_to_session: BTreeMap::new(),
            lift_infos: HashMap::new(),
            run_infos: HashMap::new(),
            lift_types: HashMap::new(),
            lift_categories: HashMap::new(),

            username: None,

            syncer: SyncerBuilder::default()
                    .pool(pool)
                    .build()
                    .unwrap(),
        }
    }

    pub fn reset_data(&mut self) {
        self.session_infos = HashMap::new();
        self.exercise_id_to_session = HashMap::new();
        self.time_to_session = BTreeMap::new();
        self.lift_infos = HashMap::new();
        self.run_infos = HashMap::new();

        self.lift_types = HashMap::new();
        self.lift_categories = HashMap::new();
        self.username = None;
    }

    pub fn replace_user_data(&mut self, 
        user_data : (SessionInfoMap, ExerciseIdToSessionMap, TimeToSessionMap, LiftInfoMap, RunInfoMap)
    )
    {
        let (session_infos,
            exercise_id_to_session,
            time_to_session,
            lift_infos,
            run_infos) = user_data;
        self.session_infos = session_infos;
        self.exercise_id_to_session = exercise_id_to_session;
        self.time_to_session = time_to_session;

        self.lift_infos = lift_infos;
        self.run_infos = run_infos;
    }
    pub fn get_lift_types(&self) -> &LiftTypeMap { &self.lift_types }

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
        
        let handle = tokio::runtime::Handle::current();
        let syncer = self.get_syncer().clone();
        let exercise_id = *exercise_id;
        let thread_handle = std::thread::spawn(move || -> Result<(), ()> {
            handle.block_on(async {
                RemoveLiftInfoBuilder::default()
                    .exercise_id(exercise_id)
                    .build().unwrap()
                    .execute(&syncer)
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

        let handle = tokio::runtime::Handle::current();
        let syncer = self.get_syncer().clone();
        let session_id = session_id.clone();
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                AddLiftInfoBuilder::default()
                    .lift_info(&lift_info)
                    .session_id(session_id)
                    .build().unwrap()
                    .execute(&syncer)
                    .await
                    .or::<()>(Err(()))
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
        
        let handle = tokio::runtime::Handle::current();
        let syncer = source.get_syncer().clone();
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
                handle.block_on(async {
                    AddSessionBuilder::default()
                        .session_id(data.session_id)
                        .session(&data)
                        .build().unwrap()
                        .execute(&syncer)
                        .await
                        .or::<()>(Err(()))
                })
            }
        );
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

        let handle = tokio::runtime::Handle::current();
        let syncer = source.get_syncer().clone();
        let run_id = self.clone();
        let thread_handle = std::thread::spawn(move || -> Result<_, _> {
            handle.block_on(async {
                AddRunInfoBuilder::default()
                    .run_id(run_id)
                    .run_info(&data)
                    .build().unwrap()
                    .execute(&syncer)
                    .await
                    .or::<()>(Err(()))
            })
        });
        thread_handle.join().expect("Should not fail to spin off sqlx query here")
            .expect("SQL add should not fail");
    }
}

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

        let handle = tokio::runtime::Handle::current();
        let syncer = source.get_syncer().clone();
        let session_id = self.clone();
        let thread_handle = std::thread::spawn(move || -> Result<(), ()> {
            handle.block_on(async {
                DeleteSessionBuilder::default()
                    .session_id(session_id)
                    .build().unwrap()
                    .execute(&syncer)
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