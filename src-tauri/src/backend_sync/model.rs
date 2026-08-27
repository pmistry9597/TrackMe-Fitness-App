use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct LiftTypeEntry {
    id: Uuid,
    name: String,
    is_weighted: bool,

    // created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize)]
pub struct LiftCategoryEntry {
    id: Uuid,
    name: String,
}

#[derive(Debug, Deserialize)]
pub struct LiftCategoryHierarchyEntry {
    ancestor_id: Uuid,
    descendant_id: String,
}

#[derive(Debug, Deserialize)]
pub struct LiftTypeCategoryEntry {
    lift_type_id: Uuid,
    lift_category_id: String,
}