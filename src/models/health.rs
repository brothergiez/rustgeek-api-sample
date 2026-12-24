use rustgeek::prelude::*;

#[derive(Debug, Clone, Serialize, ApiSchema)]
pub struct Health {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks: Option<HealthChecks>,
}

#[derive(Debug, Clone, Serialize, ApiSchema)]
pub struct HealthChecks {
    pub database: String,
}
