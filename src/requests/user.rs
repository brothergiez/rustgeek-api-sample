use rustgeek::prelude::*;

#[derive(Debug, Deserialize, Validate, ApiSchema)]
pub struct ListUsersQuery {
    pub offset: Option<u64>,
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u64>,
}

#[derive(Debug, Deserialize, Validate, ApiSchema)]
pub struct CreateUserRequest {
    #[validate(required, email)]
    pub email: String,
    #[validate(required, length(min = 8, max = 128))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, ApiSchema)]
pub struct UpdateUserRequest {
    #[validate(email)]
    pub email: Option<String>,
    #[validate(length(min = 8, max = 128))]
    pub password: Option<String>,
}
