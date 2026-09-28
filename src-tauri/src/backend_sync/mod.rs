pub mod model;
pub mod error;

use reqwest::{Client, Response};
use serde::Deserialize;
use uuid::Uuid;

use crate::backend_sync::{error::{ApiError, ApiResult}, model::{auth::{TokenIssueRequest, TokenIssueResponse}, checksum::CheckSumResponse, lifting_types::LiftingTypesResponse, pull::{PullRequest, PullResponse}, push::{PushRequest, PushResponse}}};

#[derive(Debug, Clone)]
pub struct ApiClient {
    http: Client,
    base_url: String,

    jwt_token: Option<String>,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.into(),

            jwt_token: None,
        }
    }

    // TODO: remove this once user login is added!
    pub async fn get_new_token(&mut self) -> ApiResult<()> {
        let resp = self
            .http
            .post(format!("{}/api/v1/token_issue", self.base_url))
            .json(&TokenIssueRequest {
                // user_id : Uuid::nil(),
                user_id: Uuid::parse_str("00000000-0000-0000-0000-000000000042").unwrap(),
            })
            .send()
            .await?
            .error_for_status() ?;

        let TokenIssueResponse { token } = resp.json().await ?;
        self.set_token(token).await;
        Ok(())
    }

    pub async fn get_all_lifting_types(&self) -> ApiResult<LiftingTypesResponse> {
        let url = format!("{}/api/v1/lifting_types", self.base_url);
        let resp = self.http
            .get(url)
            .bearer_auth(self.token().await.clone().ok_or(ApiError::NoToken) ?)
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
            .bearer_auth(self.token().await.clone().ok_or(ApiError::NoToken) ?)
            .send()
            .await ?;

        Self::response_err_handle(resp).await
    }

    pub async fn pull(&self, pull_request: &PullRequest) -> ApiResult<PullResponse> {
        let url = format!("{}/api/v1/pull", self.base_url);
        let resp = self.http
            .post(url)
            .json(pull_request)
            .bearer_auth(self.token().await.clone().ok_or(ApiError::NoToken) ?)
            .send()
            .await ?;
        
        Self::response_err_handle(resp).await
    }

    pub async fn get_checksum(&self) -> ApiResult<CheckSumResponse> {
        let url = format!("{}/api/v1/checksum", self.base_url);
        let resp = self.http
            .get(url)
            .bearer_auth(self.token().await.clone().ok_or(ApiError::NoToken) ?)
            .send()
            .await ?;
        
        Self::response_err_handle(resp).await
    }

    async fn token(&self) -> &Option<String> {
        &self.jwt_token
    }
    async fn set_token(&mut self, token: String) {
        self.jwt_token = Some(token)
    }

    async fn response_err_handle<O>(resp: Response) -> ApiResult<O> 
    where 
        for<'a> O : Deserialize<'a>,
    {
        if !resp.status().is_success() {
            return Self::create_api_http_err(resp).await;
        }
        
        Ok(resp.json::<O>().await?)
    }

    async fn create_api_http_err<T>(resp: Response) -> ApiResult<T> {
        Err(ApiError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() })
    }
}