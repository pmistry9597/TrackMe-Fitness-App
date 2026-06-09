use std::collections::HashMap;

use derive_builder::Builder;

use crate::data::{AddIdOnSource, ExerciseId, LiftCategory, LiftCategoryId, LiftInfo, LiftType, LiftTypeId, RemoveIdOnSource, ResolveIdOnSource};

#[derive(Clone, Builder, Debug)]
pub struct DataStore {
    // Replace lift_ui_infos with this.
    pub lift_infos: HashMap<ExerciseId, LiftInfo>,

    // lift_ui_infos: HashMap<ExerciseId, LiftUIInfo>, // Most likely key will be changed to a unique identifier e.g. UUID
    order: Vec<ExerciseId>,

    lift_types: HashMap<LiftTypeId, LiftType>, // Woohoo took a long time to get to storing data in a sophisticated way.

    lift_categories: HashMap<LiftCategoryId, LiftCategory>,
}

impl DataStore {
    pub fn get_order(&self) -> &Vec<ExerciseId> { &self.order }
    pub fn get_order_mut(&mut self) -> &mut Vec<ExerciseId> { &mut self.order }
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
impl AddIdOnSource for ExerciseId {
    type DataType = LiftInfo;
    type Source = DataStore;

    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source) {
        source.lift_infos.insert(self.clone(), data);
    }
}
impl RemoveIdOnSource for ExerciseId {
    type DataType = LiftInfo;
    type Source = DataStore;

    fn remove_from_source(&self, source: &mut Self::Source) -> Result<(), ()> {
        source.lift_infos.remove(self).map(|_| ()).ok_or(())?;
        source.order.retain(|v| v != self);
        Ok(())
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