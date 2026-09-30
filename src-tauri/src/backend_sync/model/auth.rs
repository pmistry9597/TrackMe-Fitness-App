use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String, // Oh boy, don't keep this alive for long
}

// User sensitive data: keep this stuff secret!!!
impl std::fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginRequest")
            .field("username", &self.username)
            .field("password", &"REDACTED")
            .finish()
    }
}

#[derive(Deserialize)]
pub struct LoginResponse {
    pub jwt_token: String,
}

// Sensitive data, keep it secret!!!
impl std::fmt::Debug for LoginResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginResponse")
            .field("jwt_token", &"REDACTED")
            .finish()
    }
}