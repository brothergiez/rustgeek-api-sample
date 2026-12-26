use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rustgeek::config::Config;
use rustgeek::database::{Update, col};
use rustgeek::serde_json::{Value, json};
use rustgeek::testing::{TestClient, TestRequest};

static NEXT_CLIENT: AtomicU8 = AtomicU8::new(1);

struct App {
    client: TestClient,
    addr: SocketAddr,
}

impl App {
    fn get(&self, path: &str) -> TestRequest {
        self.client.get(path).remote_addr(self.addr)
    }

    fn post(&self, path: &str) -> TestRequest {
        self.client.post(path).remote_addr(self.addr)
    }

    fn patch(&self, path: &str) -> TestRequest {
        self.client.patch(path).remote_addr(self.addr)
    }

    fn delete(&self, path: &str) -> TestRequest {
        self.client.delete(path).remote_addr(self.addr)
    }
}

/// The application, driven in process without a TCP listener.
async fn build_test_app() -> App {
    let config = Config::load().expect("configuration");
    let client = NEXT_CLIENT.fetch_add(1, Ordering::Relaxed);
    let app = rustgeek_api::app::build(config, rustgeek::jobs::Queue::sync())
        .await
        .expect("application")
        .into_test_client();
    App {
        client: app,
        addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, client)), 5000),
    }
}

fn unique_email() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    format!("user-{nanos}@example.com")
}

async fn register(app: &App, email: &str, password: &str) -> Value {
    let registered = app
        .post("/auth/register")
        .json(&json!({ "email": email, "password": password }))
        .send()
        .await;
    registered.assert_status(201);
    registered.json()
}

async fn login(app: &App, email: &str, password: &str) -> Value {
    let logged_in = app
        .post("/auth/login")
        .json(&json!({ "email": email, "password": password }))
        .send()
        .await;
    logged_in.assert_status(200);
    logged_in.json()
}

async fn promote_admin(email: &str) {
    let config = Config::load().expect("configuration");
    let settings = rustgeek_api::config::database(&config).expect("database settings");
    let db = rustgeek::database::connect(&settings)
        .await
        .expect("database");
    db.sql(
        Update::table("users")
            .set("role", "admin")
            .filter(col("email").eq(email)),
    )
    .execute()
    .await
    .expect("promote admin");
}

#[tokio::test]
async fn reports_health() {
    let app = build_test_app().await;

    let live = app.get("/health/live").send().await;
    live.assert_status(200);
    assert_eq!(live.text(), r#"{"status":"up"}"#);

    let ready = app.get("/health/ready").send().await;
    ready.assert_status(200);
    let ready_report: Value = ready.json();
    assert_eq!(ready_report["status"], "up");
    assert_eq!(ready_report["checks"]["database"], "up");

    let health = app.get("/health").send().await;
    health.assert_status(200);
    let health_report: Value = health.json();
    assert_eq!(health_report["status"], "up");
    assert_eq!(health_report["checks"]["database"], "up");
}

#[tokio::test]
async fn registers_and_logs_in() {
    let app = build_test_app().await;
    let email = unique_email();
    let password = "a-long-password";

    let user = register(&app, &email, password).await;
    assert_eq!(user["email"], email);
    assert!(user.get("password_hash").is_none());

    app.post("/auth/register")
        .json(&json!({ "email": email, "password": password }))
        .send()
        .await
        .assert_status(409);

    let rejected = app
        .post("/auth/login")
        .json(&json!({ "email": email, "password": "wrong-password" }))
        .send()
        .await;
    rejected.assert_status(401);
    let error: Value = rejected.json();
    assert_eq!(error["code"], "INVALID_CREDENTIALS");

    let logged_in = app
        .post("/auth/login")
        .json(&json!({ "email": email, "password": password }))
        .send()
        .await;
    logged_in.assert_status(200);
    assert_eq!(logged_in.header("cache-control"), Some("no-store"));
    let tokens: Value = logged_in.json();
    let refresh = tokens["refresh_token"].as_str().expect("refresh token");
    assert!(
        tokens["access_token"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );

    let rotated = app
        .post("/auth/refresh")
        .json(&json!({ "refresh_token": refresh }))
        .send()
        .await;
    rotated.assert_status(200);
    let next: Value = rotated.json();
    let next_refresh = next["refresh_token"]
        .as_str()
        .expect("rotated refresh token");

    app.post("/auth/logout")
        .json(&json!({ "refresh_token": next_refresh }))
        .send()
        .await
        .assert_status(204);
}

#[tokio::test]
async fn keeps_sessions_in_the_database() {
    let email = unique_email();
    let password = "a-long-password";

    let first = build_test_app().await;
    register(&first, &email, password).await;
    let tokens = login(&first, &email, password).await;
    let access = tokens["access_token"].as_str().expect("access token");

    let second = build_test_app().await;
    second
        .get("/users/me")
        .bearer(access)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn manages_users_when_authenticated() {
    let app = build_test_app().await;
    let email = unique_email();
    let password = "a-long-password";

    register(&app, &email, password).await;
    app.get("/users").send().await.assert_status(401);

    let tokens = login(&app, &email, password).await;
    let access = tokens["access_token"].as_str().expect("access token");

    let me = app.get("/users/me").bearer(access).send().await;
    me.assert_status(200);
    let profile: Value = me.json();
    assert_eq!(profile["email"], email);
    let id = profile["id"].as_u64().expect("user id");

    app.get("/users")
        .bearer(access)
        .send()
        .await
        .assert_status(403);
    app.post("/users")
        .bearer(access)
        .json(&json!({ "email": unique_email(), "password": password }))
        .send()
        .await
        .assert_status(403);

    promote_admin(&email).await;
    let admin = login(&app, &email, password).await;
    let admin_access = admin["access_token"].as_str().expect("admin access token");

    let listed = app.get("/users?limit=1").bearer(admin_access).send().await;
    listed.assert_status(200);
    let users: Value = listed.json();
    assert_eq!(users.as_array().map(Vec::len), Some(1));

    app.get("/users?limit=0")
        .bearer(admin_access)
        .send()
        .await
        .assert_status(422);

    app.get(&format!("/users/{id}"))
        .bearer(access)
        .send()
        .await
        .assert_status(200);

    let other_email = unique_email();
    let created = app
        .post("/users")
        .bearer(admin_access)
        .json(&json!({ "email": other_email, "password": password }))
        .send()
        .await;
    created.assert_status(201);
    let other: Value = created.json();
    let other_id = other["id"].as_u64().expect("created user id");

    app.patch(&format!("/users/{other_id}"))
        .bearer(access)
        .json(&json!({ "email": unique_email() }))
        .send()
        .await
        .assert_status(403);

    let renamed = unique_email();
    let updated = app
        .patch(&format!("/users/{id}"))
        .bearer(access)
        .json(&json!({ "email": renamed }))
        .send()
        .await;
    updated.assert_status(200);
    let updated_user: Value = updated.json();
    assert_eq!(updated_user["email"], renamed);

    app.delete(&format!("/users/{other_id}"))
        .bearer(access)
        .send()
        .await
        .assert_status(403);

    app.delete(&format!("/users/{other_id}"))
        .bearer(admin_access)
        .send()
        .await
        .assert_status(204);

    app.get(&format!("/users/{other_id}"))
        .bearer(admin_access)
        .send()
        .await
        .assert_status(404);

    app.delete(&format!("/users/{id}"))
        .bearer(access)
        .send()
        .await
        .assert_status(204);

    app.get("/users/me")
        .bearer(access)
        .send()
        .await
        .assert_status(401);
}

async fn graphql(app: &App, query: &str, token: Option<&str>) -> Value {
    let mut request = app
        .post("/graphql")
        .json(&json!({ "query": query }));
    if let Some(token) = token {
        request = request.bearer(token);
    }
    let response = request.send().await;
    response.assert_status(200);
    response.json()
}

#[tokio::test]
async fn serves_accounts_over_graphql() {
    let app = build_test_app().await;
    let email = unique_email();
    let password = "a-long-password";

    let health = graphql(&app, "{ health { status database } }", None).await;
    assert_eq!(health["data"]["health"]["status"], "up");
    assert_eq!(health["data"]["health"]["database"], "up");

    let registered = graphql(
        &app,
        &format!(
            "mutation {{ register(input: {{ email: \"{email}\", password: \"{password}\" }}) {{ email role }} }}"
        ),
        None,
    )
    .await;
    assert_eq!(registered["data"]["register"]["email"], email);
    assert_eq!(registered["data"]["register"]["role"], "user");

    let rejected = graphql(&app, "{ me { email } }", None).await;
    assert_eq!(rejected["data"]["me"], Value::Null);
    assert!(rejected["errors"].as_array().is_some_and(|errors| !errors.is_empty()));

    let logged_in = graphql(
        &app,
        &format!(
            "mutation {{ login(input: {{ email: \"{email}\", password: \"{password}\" }}) {{ accessToken }} }}"
        ),
        None,
    )
    .await;
    let access = logged_in["data"]["login"]["accessToken"]
        .as_str()
        .expect("access token");

    let me = graphql(&app, "{ me { email role } }", Some(access)).await;
    assert_eq!(me["data"]["me"]["email"], email);

    let denied = graphql(&app, "{ users(limit: 1) { email } }", Some(access)).await;
    assert_eq!(denied["data"]["users"], Value::Null);
    assert!(denied["errors"].as_array().is_some_and(|errors| !errors.is_empty()));

    promote_admin(&email).await;
    let admin = graphql(
        &app,
        &format!(
            "mutation {{ login(input: {{ email: \"{email}\", password: \"{password}\" }}) {{ accessToken }} }}"
        ),
        None,
    )
    .await;
    let admin_access = admin["data"]["login"]["accessToken"]
        .as_str()
        .expect("admin access token");
    let listed = graphql(&app, "{ users(limit: 1) { email } }", Some(admin_access)).await;
    assert_eq!(listed["data"]["users"].as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn revokes_sessions_after_a_password_change() {
    let app = build_test_app().await;
    let email = unique_email();
    let password = "a-long-password";

    register(&app, &email, password).await;
    let tokens = login(&app, &email, password).await;
    let access = tokens["access_token"].as_str().expect("access token");
    let refresh = tokens["refresh_token"].as_str().expect("refresh token");

    let me = app.get("/users/me").bearer(access).send().await;
    me.assert_status(200);
    let profile: Value = me.json();
    let id = profile["id"].as_u64().expect("user id");

    app.patch(&format!("/users/{id}"))
        .bearer(access)
        .json(&json!({ "password": "another-long-password" }))
        .send()
        .await
        .assert_status(200);

    app.get("/users/me")
        .bearer(access)
        .send()
        .await
        .assert_status(401);

    app.post("/auth/refresh")
        .json(&json!({ "refresh_token": refresh }))
        .send()
        .await
        .assert_status(401);

    login(&app, &email, "another-long-password").await;
}
