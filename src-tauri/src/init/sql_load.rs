use tauri::State;
use uuid::Uuid;
use sqlx::{ SqlitePool, FromRow };

use std::{path::PathBuf, sync::Mutex};
use crate::{app_data::AppData, data::{ CategoryMember, LiftCategory, LiftCategoryId, LiftCategoryMap, LiftIsWeighted, LiftType, LiftTypeId, LiftTypeMap }};

#[derive(Debug)]
pub enum SQLLoadError {
    SQLxError(sqlx::Error),
    MissingEntry(String),
}
impl From<sqlx::Error> for SQLLoadError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err)
    }
}

pub async fn local_sql_load(app_data: State<'_, Mutex<AppData>>, storage_db_path: PathBuf) -> Result<(), SQLLoadError> {
    log::info!("Loading from local SQL db");
    let storage_db_path_url = format!("sqlite:{}?mode=rw", storage_db_path.to_string_lossy());
    let pool = SqlitePool::connect(&storage_db_path_url).await?;
    // let pool = SqlitePool::connect("sqlite:storage.db?mode=rw").await?;

    let (lift_types, lift_categories) = 
            tokio::try_join!(lift_types_load(&pool), lift_categories_load(&pool))?;

    let (lift_categories, lift_types) = 
        tokio::task::spawn_blocking(|| link_lift_types_under_categories(lift_categories, lift_types))
            .await.expect("Tokio should not fail here")?;

    // NOTE: load above two maps here
    let mut data = app_data.lock().unwrap();
    data.test_data_store_new_entries(lift_types, lift_categories);
    // data.dummy_data_store();

    Ok(())
}

async fn lift_types_load(pool: &SqlitePool) -> Result<LiftTypeMap, SQLLoadError> {
    log::info!("Loading lift types");
    let lift_type_entries: Vec<SqlEntryLiftType> = sqlx::query_as(
        "SELECT
            *
        FROM lift_types"
    )
    .fetch_all(pool)
    .await?;

    log::info!("Loading lift types associated lift category ids");
    let lift_type_categories: Vec<SqlEntryLiftTypeCategory> = sqlx::query_as(
        "SELECT
            *
        FROM lift_type_categories"
    )
    .fetch_all(pool)
    .await?;

    // Goes directly into datastore
    let lift_types = tokio::task::spawn_blocking(|| -> Result<LiftTypeMap, SQLLoadError> {
        let mut lift_types_map: LiftTypeMap = lift_type_entries.into_iter()
            .map(|e| e.into_but_empty())
            .map(|lt| (lt.lift_type_id, lt))
            .collect();
        
        for SqlEntryLiftTypeCategory{ lift_type_id, lift_category_id } in lift_type_categories {
            lift_types_map.get_mut(&LiftTypeId(lift_type_id))
                .ok_or(SQLLoadError::MissingEntry("Could not find lift type id".into())) ?
                .categories
                .push(LiftCategoryId(lift_category_id));
        }

        Ok(lift_types_map)
    }).await.expect("Tokio join should not fail here")?;

    Ok(lift_types)
}

#[derive(FromRow)]
struct SqlEntryLiftTypeCategory {
    lift_type_id: Uuid,
    lift_category_id: Uuid,
}

#[derive(FromRow)]
struct SqlEntryLiftType {
    id: Uuid,
    name: String,
    is_weighted: bool,
}
impl SqlEntryLiftType {
    fn into_but_empty(self) -> LiftType {
        LiftType {
            lift_type_id: LiftTypeId(self.id),
            name: self.name,
            is_weighted: if self.is_weighted { LiftIsWeighted::Weighted } else { LiftIsWeighted::UnWeighted },
            categories: vec![],
        }
    }
}

async fn lift_categories_load(pool: &SqlitePool) -> Result<LiftCategoryMap, SQLLoadError> {
    log::info!("Loading lift categories");
    let lift_category_entries: Vec<SqlEntryLiftCategory> = sqlx::query_as(
        "SELECT
            *
        FROM lift_categories"
    )
    .fetch_all(pool)
    .await?;

    log::info!("Loading lift category hierarchy");
    let lift_category_hierarchies: Vec<LiftCategoryHierarchy> = sqlx::query_as(
        "SELECT
            *
        FROM lift_category_hierarchy
        ORDER BY created_at"
    )
    .fetch_all(pool)
    .await?;

    let lift_categories = tokio::task::spawn_blocking(|| -> Result<LiftCategoryMap, SQLLoadError> 
    {
        let mut lift_categories_map: LiftCategoryMap = lift_category_entries.into_iter()
            .map(|e| e.into_but_empty())
            .map(|lc| (lc.category_id, lc))
            .collect();

        for LiftCategoryHierarchy{ ancestor_id, descendant_id } in lift_category_hierarchies {
            lift_categories_map.get_mut(&LiftCategoryId(ancestor_id))
                .ok_or(SQLLoadError::MissingEntry("Could not find ancestor_id for lift category".into())) ?
                .members
                .push(CategoryMember::AnotherCategory(
                    LiftCategoryId(descendant_id)
                ));
        }

        Ok(lift_categories_map)
    }).await.expect("Tokio should not fail here")?;

    Ok(lift_categories)
}

#[derive(FromRow)]
struct LiftCategoryHierarchy {
    ancestor_id: Uuid,
    descendant_id: Uuid,
}

#[derive(FromRow)]
struct SqlEntryLiftCategory {
    id: Uuid,
    name: String,
}
impl SqlEntryLiftCategory {
    fn into_but_empty(self) -> LiftCategory {
        LiftCategory {
            category_id: LiftCategoryId(self.id),
            name: self.name,
            members: vec![],
        }
    }
}

fn link_lift_types_under_categories(mut lift_categories: LiftCategoryMap, 
    lift_types: LiftTypeMap) -> Result<(LiftCategoryMap, LiftTypeMap), SQLLoadError> {
    for (lift_type_id, lift_type) in lift_types.iter() {
        for lift_category_id in lift_type.categories.iter() {
            lift_categories.get_mut(lift_category_id)
                .ok_or(SQLLoadError::MissingEntry("Could not find lift_category_id under lift_type categories".into())) ?
                .members
                .push(CategoryMember::Leaf(*lift_type_id));
        }
    }

    Ok((lift_categories, lift_types))
}