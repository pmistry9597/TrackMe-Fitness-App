use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct LiftingTypesResponse {
    pub lift_types: Vec<LiftTypeEntry>,
    pub lift_categories: Vec<LiftCategoryEntry>,
    pub lift_category_hierarchy: Vec<LiftCategoryHierarchyEntry>,
    pub lift_type_categories: Vec<LiftTypeCategoryEntry>,
}

#[derive(Debug, Deserialize)]
pub struct LiftTypeEntry {
    pub id: Uuid,
    pub name: String,
    pub is_weighted: bool,

    // created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize)]
pub struct LiftCategoryEntry {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct LiftCategoryHierarchyEntry {
    pub ancestor_id: Uuid,
    pub descendant_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct LiftTypeCategoryEntry {
    pub lift_type_id: Uuid,
    pub lift_category_id: Uuid,
}