//! Assembles the application. Tests build it the same way the server does.

use std::sync::Arc;

use rustgeek::auth::{Authenticate, PasswordHasher, Rbac};
use rustgeek::config::Config;
use rustgeek::database;
use rustgeek::jobs::Queue;
use rustgeek::middleware::{Logger, Metrics, RateLimit, RequestIdMiddleware, SecurityHeaders};
use rustgeek::prelude::*;

use crate::config::{self, AuthSettings, DatabaseSettings};
use crate::repositories::{MysqlTokenStore, MysqlUserRepository, UserRepository};

/// Builds the application from its configuration.
pub async fn build(config: Config, queue: Queue) -> GeekResult<GeekApp> {
    let database = config::database(&config)?;
    if database.url.expose().is_empty() {
        return Err(GeekError::internal("DATABASE_URL is not set").with_code("CONFIGURATION_ERROR"));
    }
    let db = database::connect(&database).await?;

    let auth = config::auth(&config)?;
    let tokens = auth
        .token_service()?
        .store(MysqlTokenStore::new(db.clone()));
    let cors = config::cors(&config)?;
    let rbac = roles();

    let metrics = database::observe(Metrics::new(), &db);

    let mut app = GeekApp::from_config(config)?;
    app.metrics(metrics);

    app.services()
        .instance(queue)
        .instance(db.clone())
        .instance(PasswordHasher::new())
        .instance(tokens.clone())
        .instance(rbac.clone())
        .instance_arc::<dyn UserRepository>(Arc::new(MysqlUserRepository::new(db.clone())))
        .try_register(
            Lifetime::Singleton,
            config::section::<DatabaseSettings>("database"),
        )
        .try_register(Lifetime::Singleton, config::section::<AuthSettings>("auth"));
    app.state(tokens.clone());

    // Swagger UI at /docs, the document at /openapi.json.
    app.openapi(OpenApi::new("rustgeek-api", env!("CARGO_PKG_VERSION")).bearer_auth());
    // Playground at /graphql when the browser asks for HTML.
    app.graphql("/graphql", crate::graphql::schema());

    app.middleware(RequestIdMiddleware::new())
        .middleware(Logger::new())
        .middleware(SecurityHeaders::new())
        .middleware(cors.build()?)
        .middleware(RateLimit::per_minute(300))
        .middleware(Authenticate::new(tokens).rbac(rbac).optional());

    crate::services::register(&mut app);
    crate::routes::register(&mut app);

    Ok(app)
}

fn roles() -> Rbac {
    Rbac::new()
        .role("user", Vec::<&str>::new())
        .role("admin", ["users:*"])
        .inherits("admin", "user")
}
