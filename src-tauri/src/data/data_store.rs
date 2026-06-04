use std::collections::HashMap;

use derive_builder::Builder;

use crate::data::{ExerciseId, LiftInfo, LiftType, LiftTypeId, resolve_on_id::ResolveOnId};

#[derive(Clone, Builder)]
pub struct DataStore {
    // Replace lift_ui_infos with this.
    lift_infos: HashMap<ExerciseId, LiftInfo>,

    // lift_ui_infos: HashMap<ExerciseId, LiftUIInfo>, // Most likely key will be changed to a unique identifier e.g. UUID
    order: Vec<ExerciseId>,

    lift_types: HashMap<LiftTypeId, LiftType>, // Woohoo took a long time to get to storing data in a sophisticated way.
    lift_type_from_name: HashMap<String, LiftTypeId>,
}

impl DataStore {
    pub fn get_lift_type_from_name(&self, name: &str) -> Option<&LiftType> {
        let uuid = self.lift_type_from_name.get(name) ?;
        self.lift_types.get(uuid)
    }

    pub fn get_order(&self) -> &Vec<ExerciseId> { &self.order }
    pub fn get_order_mut(&mut self) -> &mut Vec<ExerciseId> { &mut self.order }
}

impl ResolveOnId for ExerciseId {
    type DataType = LiftInfo;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.lift_infos.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.lift_infos.get_mut(self)
    }
    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
        source.lift_infos.insert(self.clone(), data);
    }
}

impl ResolveOnId for LiftTypeId {
    type DataType = LiftType;
    type Source = DataStore;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType> {
        source.lift_types.get(self)
    }
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType> {
        source.lift_types.get_mut(self)
    }
    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
        source.lift_types.insert(*self, data);
    }
}