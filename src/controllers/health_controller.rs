use std::sync::Arc;

use rustgeek::prelude::*;

use crate::models::Health;
use crate::services::HealthService;

#[controller("/health", tag = "Health")]
pub struct HealthController {
    health: Arc<HealthService>,
}

#[routes]
impl HealthController {
    /// Report whether the application and its database are ready.
    #[get]
    async fn show(&self) -> (StatusCode, Json<Health>) {
        ready_response(self.health.ready().await)
    }

    /// Report whether the process is serving requests.
    #[get("/live", name = "health.live")]
    async fn live(&self) -> Json<Health> {
        Json(self.health.live())
    }

    /// Report whether the application and its database are ready.
    #[get("/ready", name = "health.ready")]
    async fn ready(&self) -> (StatusCode, Json<Health>) {
        ready_response(self.health.ready().await)
    }
}

fn ready_response(health: Health) -> (StatusCode, Json<Health>) {
    let code = if health.status == "up" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(health))
}
