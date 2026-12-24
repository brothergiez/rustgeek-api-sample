//! Business logic.

mod auth_service;
pub use auth_service::AuthService;
mod health_service;
pub use health_service::HealthService;
mod user_service;
pub use user_service::UserService;
// geek:modules

use rustgeek::prelude::*;

/// Registers the services in the dependency injection container.
///
/// Controllers register the `Injectable` services they need. Trait objects are
/// registered by hand.
pub fn register(app: &mut GeekApp) {
    app.services().add::<AuthService>(Lifetime::Singleton);
    app.services().add::<UserService>(Lifetime::Singleton);
    // geek:services
}
