use std::sync::Arc;

use rustgeek::auth::{Identity, PasswordHasher, TokenService};
use rustgeek::prelude::*;

use crate::models::{User, UserError};
use crate::repositories::UserRepository;
use crate::requests::{CreateUserRequest, UpdateUserRequest};

const DEFAULT_PAGE_SIZE: u64 = 20;

#[derive(Injectable)]
pub struct UserService {
    users: Arc<dyn UserRepository>,
    passwords: Arc<PasswordHasher>,
    tokens: Arc<TokenService>,
}

impl UserService {
    pub async fn list(
        &self,
        offset: Option<u64>,
        limit: Option<u64>,
    ) -> Result<Vec<User>, UserError> {
        Ok(self
            .users
            .list(offset.unwrap_or(0), limit.unwrap_or(DEFAULT_PAGE_SIZE))
            .await?)
    }

    pub async fn get(&self, id: u64) -> Result<User, UserError> {
        self.users.find(id).await?.ok_or(UserError::NotFound)
    }

    pub async fn me(&self, identity: &Identity) -> Result<User, UserError> {
        self.get(subject_id(identity)?).await
    }

    pub async fn create(&self, input: CreateUserRequest) -> Result<User, UserError> {
        let email = normalize_email(&input.email);
        let password_hash = self.passwords.hash(input.password).await?;

        self.users
            .create(&email, &password_hash, "user")
            .await
            .map_err(UserError::from)
    }

    pub async fn update(
        &self,
        identity: &Identity,
        id: u64,
        input: UpdateUserRequest,
    ) -> Result<User, UserError> {
        require_self(identity, id)?;
        self.get(id).await?;

        let email = input.email.as_deref().map(normalize_email);
        let password_changed = input.password.is_some();
        let password_hash = match input.password {
            Some(password) => Some(self.passwords.hash(password).await?),
            None => None,
        };

        let user = self
            .users
            .update(id, email.as_deref(), password_hash.as_deref())
            .await?
            .ok_or(UserError::NotFound)?;

        if password_changed {
            self.tokens.revoke_subject(&id.to_string()).await?;
        }

        Ok(user)
    }

    pub async fn delete(&self, identity: &Identity, id: u64) -> Result<(), UserError> {
        self.get(id).await?;
        require_self_or_permission(identity, id, "users:delete")?;
        if self.users.delete(id).await? {
            self.tokens.revoke_subject(&id.to_string()).await?;
            Ok(())
        } else {
            Err(UserError::NotFound)
        }
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn subject_id(identity: &Identity) -> Result<u64, UserError> {
    identity
        .subject()
        .parse()
        .map_err(|_| UserError::InvalidSubject)
}

fn require_self(identity: &Identity, id: u64) -> Result<(), UserError> {
    if subject_id(identity)? == id {
        Ok(())
    } else {
        Err(UserError::Forbidden)
    }
}

fn require_self_or_permission(
    identity: &Identity,
    id: u64,
    permission: &str,
) -> Result<(), UserError> {
    if subject_id(identity)? == id {
        Ok(())
    } else {
        identity
            .require_permission(permission)
            .map_err(UserError::from)
    }
}
