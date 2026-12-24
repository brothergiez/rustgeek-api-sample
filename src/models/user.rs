use rustgeek::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, ApiSchema)]
pub struct User {
    pub id: u64,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, ApiSchema)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub refresh_token: String,
    pub refresh_expires_in: u64,
}

impl From<rustgeek::auth::TokenPair> for TokenResponse {
    fn from(pair: rustgeek::auth::TokenPair) -> Self {
        Self {
            access_token: pair.access_token,
            token_type: pair.token_type,
            expires_in: pair.expires_in,
            refresh_token: pair.refresh_token,
            refresh_expires_in: pair.refresh_expires_in,
        }
    }
}
