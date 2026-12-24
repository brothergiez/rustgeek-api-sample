//! Domain types.

mod error;
pub use error::UserError;
mod health;
pub use health::{Health, HealthChecks};
mod user;
pub use user::{TokenResponse, User};
// geek:modules
