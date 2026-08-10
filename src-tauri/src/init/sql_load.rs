use uuid::Uuid;
use sqlx::{ SqlitePool, FromRow };

use std::collections::{ HashMap };
use crate::data::{ LiftTypeId, LiftType, LiftIsWeighted, LiftCategoryId };

#[derive(Debug)]
pub enum LoadError {
    SQLxError(sqlx::Error),
    MissingEntry(String),
}
impl From<sqlx::Error> for LoadError {
    fn from(sqlx_err: sqlx::Error) -> Self {
        Self::SQLxError(sqlx_err)
    }
}

pub async fn local_sql_load() -> Result<(), LoadError> {
    log::info!("Loading from local SQL db");
    let pool = SqlitePool::connect("sqlite:storage.db?mode=rw").await?;

    // ----------- Load lift type entries
    let lift_type_entries: Vec<SqlEntryLiftType> = sqlx::query_as(
        "SELECT
            *
        FROM lift_types"
    )
    .fetch_all(&pool)
    .await
    .map_err(Into::<LoadError>::into)?;

    // ----------- Load associated category ids
    let lift_type_categories: Vec<SqlEntryLiftTypeCategory> = sqlx::query_as(
        "SELECT
            *
        FROM lift_type_categories"
    )
    .fetch_all(&pool)
    .await
    .map_err(Into::<LoadError>::into)?;

    // Goes directly into datastore
    let lift_types: HashMap<LiftTypeId, LiftType> = {
        let mut lift_types_map: HashMap<LiftTypeId, LiftType> = lift_type_entries.into_iter()
            .map(|e| e.into_but_empty())
            .map(|lt| (lt.lift_type_id, lt))
            .collect();
        
        for SqlEntryLiftTypeCategory{ lift_type_id, lift_category_id } in lift_type_categories {
            lift_types_map.get_mut(&LiftTypeId(lift_type_id))
                .ok_or(LoadError::MissingEntry("Could not find lift type id".into()))?
                .categories
                .push(LiftCategoryId(lift_category_id));
        }

        lift_types_map
    };

    println!("All lift types: {:?}", lift_types);

    Ok(())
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
    pub fn into_but_empty(self) -> LiftType {
        LiftType {
            lift_type_id: LiftTypeId(self.id),
            name: self.name,
            is_weighted: if self.is_weighted { LiftIsWeighted::Weighted } else { LiftIsWeighted::UnWeighted },
            categories: vec![],
        }
    }
}