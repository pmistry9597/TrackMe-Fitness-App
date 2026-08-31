mod model;
pub mod error;

use reqwest::Client;
use serde::{Deserialize};

use crate::backend_sync::{error::ApiError, model::{LiftCategoryEntry, LiftCategoryHierarchyEntry, LiftTypeCategoryEntry, LiftTypeEntry}};

#[derive(Debug)]
pub struct ApiClient {
    http: Client,
    base_url: String,
    // token: RwLock<Option<String>>, // add once JWT lands
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.into(),
        }
    }

    pub async fn get_all_lifting_types(&self) -> Result<LiftingTypesResponse, ApiError> {
        let url = format!("{}/lifting_types", self.base_url);
        let resp = self.http
            .get(url)
            .send()
            .await?;

        if !resp.status().is_success() {
            return Err(ApiError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() })
        }

        Ok(resp.json::<LiftingTypesResponse>().await?)
    }
}

#[derive(Debug, Deserialize)]
pub struct LiftingTypesResponse {
    pub lift_types: Vec<LiftTypeEntry>,
    pub lift_categories: Vec<LiftCategoryEntry>,
    pub lift_category_hierarchy: Vec<LiftCategoryHierarchyEntry>,
    pub lift_type_categories: Vec<LiftTypeCategoryEntry>,
}