use std::collections::HashMap;

use derive_builder::Builder;

use crate::data::{ExerciseId, LiftCategory, LiftCategoryId, LiftInfo, LiftType, LiftTypeId, ResolveIdOnSource, SessionId, SessionInfo};

#[derive(Clone, Builder, Debug)]
pub struct DataStore {
    session_infos: HashMap<SessionId, SessionInfo>,
    exercise_id_to_session: HashMap<ExerciseId, SessionId>,

    lift_infos: HashMap<ExerciseId, LiftInfo>,

    // TODO: remove default session and order
    default_session_id: SessionId,
    // order: Vec<ExerciseId>,

    // Data that does not change throughout app usage:

    lift_types: HashMap<LiftTypeId, LiftType>, // Woohoo took a long time to get to storing data in a sophisticated way.

    lift_categories: HashMap<LiftCategoryId, LiftCategory>,
}

impl DataStore {
    pub fn remove_this_get_default_session(&self) -> SessionId { self.default_session_id }
    // pub fn get_order(&self) -> &Vec<ExerciseId> { &self.order }
    // pub fn get_order_mut(&mut self) -> &mut Vec<ExerciseId> { &mut self.order }
    // pub fn get_session_id_for_lift(&self, exercise_id: &ExerciseId) -> SessionId { *self.exercise_id_to_session.get(exercise_id).expect("No session id for exercise?") }
    pub fn remove_exercise_id(&mut self, exercise_id: &ExerciseId) -> Result<(), ()> {
        self.lift_infos.remove(exercise_id).map(|_| ()).ok_or(())?;

        let session_id = self.exercise_id_to_session.get(exercise_id).expect("Could not find session for exercise id??").clone();
        let session = session_id.resolve_mut(self).unwrap();
        session.lift_info_ids.retain(|v| v != exercise_id);

        self.exercise_id_to_session.remove(exercise_id).ok_or(())?;

        Ok(())
    }
    pub fn add_lift(&mut self, lift_info: LiftInfo, session_id: &SessionId) -> Result<(), ()> {
        let exercise_id = lift_info.exercise_id.clone();
        self.lift_infos.insert(exercise_id.clone(), lift_info);

        session_id.resolve_mut(self).ok_or(()) ?
            .lift_info_ids.push(exercise_id.clone());

        self.exercise_id_to_session.insert(exercise_id, *session_id);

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