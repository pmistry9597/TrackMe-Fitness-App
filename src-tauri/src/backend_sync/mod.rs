pub mod model;
pub mod error;

use reqwest::{Client, Response};

use crate::backend_sync::{error::{ApiError, ApiResult}, model::{lifting_types::LiftingTypesResponse, push::{PushRequest, PushResponse}}};

#[derive(Debug, Clone)]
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

    pub async fn get_all_lifting_types(&self) -> ApiResult<LiftingTypesResponse> {
        let url = format!("{}/api/v1/lifting_types", self.base_url);
        let resp = self.http
            .get(url)
            .send()
            .await?;

        if !resp.status().is_success() {
            return Self::create_api_http_err(resp).await;
        }

        Ok(resp.json::<LiftingTypesResponse>().await?)
    }

    pub async fn push(&self, push_request: &PushRequest) -> ApiResult<PushResponse> {
        let url = format!("{}/api/v1/push", self.base_url);
        let resp = self.http
            .post(url)
            .json(push_request)
            .send()
            .await?;

        if !resp.status().is_success() {
            return Self::create_api_http_err(resp).await;
        }
        
        Ok(resp.json::<PushResponse>().await?)
    }

    async fn create_api_http_err<T>(resp: Response) -> ApiResult<T> {
        Err(ApiError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() })
    }
}