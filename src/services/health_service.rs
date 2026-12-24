use std::sync::Arc;

use rustgeek::database::Database;
use rustgeek::prelude::*;

use crate::models::{Health, HealthChecks};

#[derive(Injectable)]
pub struct HealthService {
    database: Arc<Database>,
}

impl HealthService {
    /// The process is serving requests.
    pub fn live(&self) -> Health {
        Health {
            status: "up".to_owned(),
            checks: None,
        }
    }

    /// The application can do its work, including reaching the database.
    pub async fn ready(&self) -> Health {
        let database = if self.database.ping().await.is_ok() {
            "up"
        } else {
            "down"
        };
        Health {
            status: database.to_owned(),
            checks: Some(HealthChecks {
                database: database.to_owned(),
            }),
        }
    }
}
