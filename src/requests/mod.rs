//! Request payloads and their validation rules.

mod auth;
pub use auth::{LoginRequest, RefreshRequest, RegisterRequest};
mod user;
pub use user::{CreateUserRequest, ListUsersQuery, UpdateUserRequest};
// geek:modules
