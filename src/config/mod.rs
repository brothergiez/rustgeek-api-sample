//! Typed configuration sections, registered as injectable singletons.

use std::sync::Arc;

use rustgeek::config::{Config, ConfigError};
use rustgeek::serde::de::DeserializeOwned;
use rustgeek::settings::CorsSettings;

pub use rustgeek::auth::AuthSettings;
pub use rustgeek::database::DatabaseSettings;
pub use rustgeek::settings::CorsSettings as Cors;

/// Reads the `[database]` section.
pub fn database(config: &Config) -> Result<DatabaseSettings, ConfigError> {
    config.get_or_default("database")
}

/// Reads the `[auth]` section.
pub fn auth(config: &Config) -> Result<AuthSettings, ConfigError> {
    config.get_or_default("auth")
}

/// Reads the `[cors]` section.
pub fn cors(config: &Config) -> Result<CorsSettings, ConfigError> {
    config.get_or_default("cors")
}

/// A service factory that reads the configuration section `key` as `T`.
pub fn section<T>(key: &'static str) -> impl Fn(Arc<Config>) -> Result<Arc<T>, ConfigError>
where
    T: DeserializeOwned + Send + Sync + 'static,
{
    move |config| config.get(key).map(Arc::new)
}
