use rustgeek::prelude::*;

#[derive(Debug, Deserialize, Validate, ApiSchema)]
pub struct RegisterRequest {
    #[validate(required, email)]
    pub email: String,
    #[validate(required, length(min = 8, max = 128))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, ApiSchema)]
pub struct LoginRequest {
    #[validate(required, email)]
    pub email: String,
    #[validate(required, length(min = 1, max = 128))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, ApiSchema)]
pub struct RefreshRequest {
    #[validate(required)]
    pub refresh_token: String,
}
