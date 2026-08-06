
use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::data::{LiftCategoryId, LiftTypeId};

pub type MenuKey = LiftCategoryId;

// Each menu item has data which the UI uses to either: fetch another menu or execute an action.
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum MenuItem {
    #[serde(rename_all = "camelCase")]
    NewMenu{ name: String, menu_key: MenuKey },
    #[serde(rename_all = "camelCase")]
    Action{ lift_name: String, lift_type_id: LiftTypeId }, // Like leaf in a menu hierarchy, menu selection is done here and an action is executed.
}

#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[serde(rename_all = "camelCase")]
pub struct DurationUpdate {
    pub start_rfc3339: Option<String>,
    pub end_or_elapsed: Option<DurationUpdateEndOrElapsed>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DurationUpdateEndOrElapsed {
    #[serde(rename_all = "camelCase")]
    EndRfc3339(String),
    #[serde(rename_all = "camelCase")]
    ElapsedMins(i64),
}