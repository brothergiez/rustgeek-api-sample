//! The controllers of the application.

use rustgeek::prelude::*;

use crate::controllers::*;

/// Registers the routes.
pub fn register(app: &mut GeekApp) {
    app.controller::<HealthController>();
    app.controller::<AuthController>();
    app.controller::<UserController>();
    // geek:controllers
}
