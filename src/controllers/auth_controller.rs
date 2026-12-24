use std::sync::Arc;
use std::time::Duration;

use rustgeek::middleware::RateLimit;
use rustgeek::prelude::*;
use rustgeek::{HeaderValue, header};

use crate::models::{TokenResponse, User};
use crate::requests::{LoginRequest, RefreshRequest, RegisterRequest};
use crate::services::AuthService;

/// Slows down password guessing on the authentication routes.
fn auth_rate_limit() -> RateLimit {
    RateLimit::new(10, Duration::from_secs(60))
}

#[controller("/auth", tag = "Auth", middleware = auth_rate_limit())]
pub struct AuthController {
    auth: Arc<AuthService>,
}

#[routes]
impl AuthController {
    /// Create an account.
    #[post(
        "/register",
        name = "auth.register",
        status = 201,
        errors(409 = "The email is already registered")
    )]
    async fn register(
        &self,
        Valid(Json(input)): Valid<Json<RegisterRequest>>,
    ) -> GeekResult<(StatusCode, Json<User>)> {
        Ok((StatusCode::CREATED, Json(self.auth.register(input).await?)))
    }

    /// Sign in with email and password.
    #[post("/login", name = "auth.login", errors(401 = "Invalid email or password"))]
    async fn login(
        &self,
        Valid(Json(input)): Valid<Json<LoginRequest>>,
    ) -> GeekResult<(HeaderMap, Json<TokenResponse>)> {
        Ok(tokens_response(self.auth.login(input).await?))
    }

    /// Rotate the refresh token and issue a new access token.
    #[post("/refresh", name = "auth.refresh", errors(401 = "Invalid refresh token"))]
    async fn refresh(
        &self,
        Valid(Json(input)): Valid<Json<RefreshRequest>>,
    ) -> GeekResult<(HeaderMap, Json<TokenResponse>)> {
        Ok(tokens_response(self.auth.refresh(input).await?))
    }

    /// End the session of a refresh token.
    #[post("/logout", name = "auth.logout", status = 204)]
    async fn logout(
        &self,
        Valid(Json(input)): Valid<Json<RefreshRequest>>,
    ) -> GeekResult<StatusCode> {
        self.auth.logout(input).await?;
        Ok(StatusCode::NO_CONTENT)
    }
}

/// Token responses must never be cached.
fn tokens_response(pair: TokenResponse) -> (HeaderMap, Json<TokenResponse>) {
    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    (headers, Json(pair))
}
