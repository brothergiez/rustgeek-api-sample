use std::sync::Arc;

use rustgeek::auth::{AuthError, Claims, PasswordHasher, TokenService};
use rustgeek::prelude::*;

use crate::models::{TokenResponse, User, UserError};
use crate::repositories::UserRepository;
use crate::requests::{LoginRequest, RefreshRequest, RegisterRequest};

#[derive(Injectable)]
pub struct AuthService {
    users: Arc<dyn UserRepository>,
    passwords: Arc<PasswordHasher>,
    tokens: Arc<TokenService>,
}

impl AuthService {
    pub async fn register(&self, input: RegisterRequest) -> Result<User, UserError> {
        let email = normalize_email(&input.email);
        let password_hash = self.passwords.hash(input.password).await?;

        self.users
            .create(&email, &password_hash, "user")
            .await
            .map_err(UserError::from)
    }

    pub async fn login(&self, input: LoginRequest) -> Result<TokenResponse, UserError> {
        let email = normalize_email(&input.email);
        let user = self.users.find_by_email(&email).await?;
        let hash = user.as_ref().map(|user| user.password_hash.as_str());
        let valid = self.passwords.verify(input.password.clone(), hash).await?;

        let Some(user) = user.filter(|_| valid) else {
            return Err(UserError::InvalidCredentials);
        };

        if self.passwords.needs_rehash(&user.password_hash) {
            let password_hash = self.passwords.hash(input.password).await?;
            self.users
                .update(user.id, None, Some(&password_hash))
                .await?;
        }

        let pair = self
            .tokens
            .issue(Claims::new(user.id.to_string()).role(&user.role))
            .await?;
        Ok(pair.into())
    }

    pub async fn refresh(&self, input: RefreshRequest) -> GeekResult<TokenResponse> {
        let users = Arc::clone(&self.users);
        let pair = self
            .tokens
            .refresh_with(&input.refresh_token, move |claims| {
                let users = Arc::clone(&users);
                async move {
                    let id = claims.sub.parse().map_err(|_| AuthError::RevokedToken)?;
                    let user = users
                        .find(id)
                        .await
                        .map_err(AuthError::internal)?
                        .ok_or(AuthError::RevokedToken)?;
                    Ok(Claims::new(user.id.to_string()).role(&user.role))
                }
            })
            .await?;
        Ok(pair.into())
    }

    pub async fn logout(&self, input: RefreshRequest) -> GeekResult<()> {
        self.tokens.revoke(&input.refresh_token).await?;
        Ok(())
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}
