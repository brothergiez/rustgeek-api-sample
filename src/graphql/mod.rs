//! GraphQL sample over the same services as the REST controllers.
//!
//! `POST /graphql` runs queries and mutations. A browser that asks for HTML
//! gets the playground. Subscriptions use the same path over WebSocket.

use std::sync::Arc;

use async_graphql::{Context, InputObject, Object, Schema, SimpleObject, Subscription};
use rustgeek::auth::{Identity, Rbac, TokenService};
use rustgeek::di::Scope;
use rustgeek::prelude::*;

use crate::models::{Health, TokenResponse, User, UserError};
use crate::requests::{ListUsersQuery, LoginRequest, RegisterRequest, UpdateUserRequest};
use crate::services::{AuthService, HealthService, UserService};

/// The schema served at `/graphql`.
pub type ApiSchema = Schema<Query, Mutation, SubscriptionRoot>;

/// Builds the GraphQL schema.
pub fn schema() -> ApiSchema {
    Schema::new(Query, Mutation, SubscriptionRoot)
}

/// Read operations.
pub struct Query;

#[Object]
impl Query {
    /// Process and database readiness, the same report as `GET /health`.
    async fn health(&self, ctx: &Context<'_>) -> async_graphql::Result<HealthObject> {
        let health = service::<HealthService>(ctx).await?;
        Ok(health.ready().await.into())
    }

    /// The signed-in user.
    async fn me(&self, ctx: &Context<'_>) -> async_graphql::Result<UserObject> {
        let identity = require_identity(ctx).await?;
        let users = service::<UserService>(ctx).await?;
        users
            .me(&identity)
            .await
            .map(UserObject::from)
            .map_err(fail)
    }

    /// One user. Any signed-in caller may read a profile, as on `GET /users/:id`.
    async fn user(&self, ctx: &Context<'_>, id: u64) -> async_graphql::Result<UserObject> {
        require_identity(ctx).await?;
        let users = service::<UserService>(ctx).await?;
        users.get(id).await.map(UserObject::from).map_err(fail)
    }

    /// A page of users. Administrators only.
    async fn users(
        &self,
        ctx: &Context<'_>,
        offset: Option<u64>,
        limit: Option<u64>,
    ) -> async_graphql::Result<Vec<UserObject>> {
        let identity = require_identity(ctx).await?;
        identity
            .require_role("admin")
            .map_err(|error| fail(UserError::from(error)))?;
        let query = ListUsersQuery { offset, limit };
        query
            .validate()
            .map_err(|errors| async_graphql::Error::new(errors.to_string()))?;
        let users = service::<UserService>(ctx).await?;
        users
            .list(query.offset, query.limit)
            .await
            .map(|users| users.into_iter().map(UserObject::from).collect())
            .map_err(fail)
    }
}

/// Write operations.
pub struct Mutation;

#[Object]
impl Mutation {
    /// Create an account.
    async fn register(
        &self,
        ctx: &Context<'_>,
        input: RegisterInput,
    ) -> async_graphql::Result<UserObject> {
        let input = RegisterRequest {
            email: input.email,
            password: input.password,
        };
        input
            .validate()
            .map_err(|errors| async_graphql::Error::new(errors.to_string()))?;
        let auth = service::<AuthService>(ctx).await?;
        auth.register(input)
            .await
            .map(UserObject::from)
            .map_err(fail)
    }

    /// Sign in and return tokens.
    async fn login(
        &self,
        ctx: &Context<'_>,
        input: LoginInput,
    ) -> async_graphql::Result<TokenObject> {
        let input = LoginRequest {
            email: input.email,
            password: input.password,
        };
        input
            .validate()
            .map_err(|errors| async_graphql::Error::new(errors.to_string()))?;
        let auth = service::<AuthService>(ctx).await?;
        auth.login(input)
            .await
            .map(TokenObject::from)
            .map_err(fail)
    }

    /// Change the signed-in user's email or password.
    async fn update_me(
        &self,
        ctx: &Context<'_>,
        input: UpdateMeInput,
    ) -> async_graphql::Result<UserObject> {
        let identity = require_identity(ctx).await?;
        let id = identity
            .subject()
            .parse()
            .map_err(|_| fail(UserError::InvalidSubject))?;
        let input = UpdateUserRequest {
            email: input.email,
            password: input.password,
        };
        input
            .validate()
            .map_err(|errors| async_graphql::Error::new(errors.to_string()))?;
        let users = service::<UserService>(ctx).await?;
        users
            .update(&identity, id, input)
            .await
            .map(UserObject::from)
            .map_err(fail)
    }

    /// Delete a user. The owner or an administrator may do this.
    async fn delete_user(&self, ctx: &Context<'_>, id: u64) -> async_graphql::Result<bool> {
        let identity = require_identity(ctx).await?;
        let users = service::<UserService>(ctx).await?;
        users.delete(&identity, id).await.map_err(fail)?;
        Ok(true)
    }
}

/// A short subscription sample. Apollo Client opens it on `/graphql`.
pub struct SubscriptionRoot;

#[Subscription]
impl SubscriptionRoot {
    async fn ticks(&self) -> impl async_graphql::futures_util::Stream<Item = i32> {
        async_graphql::futures_util::stream::iter(1..=3)
    }
}

/// Account fields returned to GraphQL clients. The password hash stays out.
#[derive(SimpleObject)]
#[graphql(name = "User")]
struct UserObject {
    id: u64,
    email: String,
    role: String,
}

impl From<User> for UserObject {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            email: user.email,
            role: user.role,
        }
    }
}

/// Readiness report.
#[derive(SimpleObject)]
#[graphql(name = "Health")]
struct HealthObject {
    status: String,
    database: Option<String>,
}

impl From<Health> for HealthObject {
    fn from(health: Health) -> Self {
        Self {
            status: health.status,
            database: health.checks.map(|checks| checks.database),
        }
    }
}

/// Tokens issued by `login`.
#[derive(SimpleObject)]
#[graphql(name = "TokenPair")]
struct TokenObject {
    access_token: String,
    token_type: String,
    expires_in: u64,
    refresh_token: String,
    refresh_expires_in: u64,
}

impl From<TokenResponse> for TokenObject {
    fn from(tokens: TokenResponse) -> Self {
        Self {
            access_token: tokens.access_token,
            token_type: tokens.token_type,
            expires_in: tokens.expires_in,
            refresh_token: tokens.refresh_token,
            refresh_expires_in: tokens.refresh_expires_in,
        }
    }
}

#[derive(InputObject)]
struct RegisterInput {
    email: String,
    password: String,
}

#[derive(InputObject)]
struct LoginInput {
    email: String,
    password: String,
}

#[derive(InputObject)]
struct UpdateMeInput {
    email: Option<String>,
    password: Option<String>,
}

async fn service<T: Send + Sync + 'static>(ctx: &Context<'_>) -> async_graphql::Result<Arc<T>> {
    let scope = ctx.data::<Scope>()?;
    scope
        .resolve::<T>()
        .map_err(|error| async_graphql::Error::new(error.to_string()))
}

/// GraphQL requests do not receive `Identity` automatically. The bearer token
/// is verified here, then roles are expanded the same way REST middleware does.
async fn require_identity(ctx: &Context<'_>) -> async_graphql::Result<Identity> {
    let headers = ctx.data::<HeaderMap>()?;
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(|| async_graphql::Error::new("Authentication required"))?;
    let tokens = service::<TokenService>(ctx).await?;
    let claims = tokens
        .verify(token)
        .await
        .map_err(|error| fail(UserError::from(error)))?;
    let rbac = service::<Rbac>(ctx).await?;
    Ok(rbac.expand(Identity::from(claims)))
}

fn fail(error: UserError) -> async_graphql::Error {
    async_graphql::Error::new(GeekError::from(error).message())
}
