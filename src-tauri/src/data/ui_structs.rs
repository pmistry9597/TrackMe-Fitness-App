use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::data::{LiftSets, LiftTypeId};

// Each menu item has data which the UI uses to either: fetch another menu or execute an action.
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum MenuItem {
    #[serde(rename_all = "camelCase")]
    NewMenu{ name: String, menu_key: String },
    #[serde(rename_all = "camelCase")]
    Action{ lift_name: String, lift_type_id: LiftTypeId }, // Like leaf in a menu hierarchy, menu selection is done here and an action is executed.
}

#[derive(Debug, Serialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftUIInfo {
    pub exercise_id: Uuid,
    name: String,
    sets: LiftSets,
    active: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct LiftUIInfoInput { pub lift_type_id: LiftTypeId } // It begins....