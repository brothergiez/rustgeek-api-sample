use std::time::{SystemTime, UNIX_EPOCH};

use rustgeek::BoxFuture;
use rustgeek::auth::{AuthError, Claims, StoredToken, TokenStore};
use rustgeek::database::{Database, DbError, Insert, Json, Select, Update, col};
use serde::Deserialize;

/// MySQL persistence for refresh tokens and login sessions.
pub struct MysqlTokenStore {
    db: Database,
}

impl MysqlTokenStore {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}

#[derive(Debug, Deserialize)]
struct SessionRow {
    revoked: bool,
    expires_at: u64,
}

#[derive(Debug, Deserialize)]
struct TokenRow {
    hash: String,
    session_id: String,
    claims: Claims,
    expires_at: u64,
    session_expires_at: u64,
}

enum SaveError {
    Database(DbError),
    Auth(AuthError),
}

impl From<DbError> for SaveError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

fn store_error(error: DbError) -> AuthError {
    AuthError::internal(error)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

impl TokenStore for MysqlTokenStore {
    fn save<'a>(&'a self, token: StoredToken) -> BoxFuture<'a, Result<(), AuthError>> {
        Box::pin(async move {
            match self
                .db
                .transaction(|tx| {
                    Box::pin(async move {
                        tx.sql(
                            "INSERT INTO auth_sessions (id, subject, expires_at, revoked)
                             VALUES (?, ?, ?, 0)
                             ON DUPLICATE KEY UPDATE
                               expires_at = IF(revoked = 1, expires_at, VALUES(expires_at))",
                        )
                        .bind(token.session.clone())
                        .bind(token.claims.sub.clone())
                        .bind(token.expires_at)
                        .execute()
                        .await?;

                        let session = tx
                            .query::<SessionRow>(
                                "SELECT revoked, expires_at FROM auth_sessions WHERE id = ? FOR UPDATE",
                            )
                            .bind(token.session.clone())
                            .fetch_optional()
                            .await?;

                        if session.is_none_or(|session| session.revoked) {
                            return Err(SaveError::Auth(AuthError::RevokedToken));
                        }

                        tx.sql(
                            Insert::into("auth_refresh_tokens")
                                .value("hash", token.hash.clone())
                                .value("session_id", token.session.clone())
                                .value("claims", Json(token.claims.clone()))
                                .value("expires_at", token.expires_at)
                                .value("session_expires_at", token.session_expires_at)
                                .value("used", false),
                        )
                        .execute()
                        .await?;

                        Ok(())
                    })
                })
                .await
            {
                Ok(()) => Ok(()),
                Err(SaveError::Database(error)) => Err(store_error(error)),
                Err(SaveError::Auth(error)) => Err(error),
            }
        })
    }

    fn find<'a>(&'a self, hash: &'a str) -> BoxFuture<'a, Result<Option<StoredToken>, AuthError>> {
        Box::pin(async move {
            let row = self
                .db
                .query::<TokenRow>(
                    Select::from("auth_refresh_tokens")
                        .columns([
                            "hash",
                            "session_id",
                            "claims",
                            "expires_at",
                            "session_expires_at",
                        ])
                        .filter(col("hash").eq(hash)),
                )
                .fetch_optional()
                .await
                .map_err(store_error)?;

            Ok(row.map(|row| {
                StoredToken::new(
                    row.hash,
                    row.session_id,
                    row.claims,
                    row.expires_at,
                    row.session_expires_at,
                )
            }))
        })
    }

    fn consume<'a>(&'a self, hash: &'a str) -> BoxFuture<'a, Result<bool, AuthError>> {
        Box::pin(async move {
            let result = self
                .db
                .sql(
                    Update::table("auth_refresh_tokens")
                        .set("used", true)
                        .filter(col("hash").eq(hash))
                        .filter(col("used").eq(false)),
                )
                .execute()
                .await
                .map_err(store_error)?;
            Ok(result.rows_affected() == 1)
        })
    }

    fn revoke_session<'a>(&'a self, session: &'a str) -> BoxFuture<'a, Result<(), AuthError>> {
        Box::pin(async move {
            self.db
                .sql(
                    Update::table("auth_sessions")
                        .set("revoked", true)
                        .filter(col("id").eq(session)),
                )
                .execute()
                .await
                .map_err(store_error)?;
            Ok(())
        })
    }

    fn revoke_subject<'a>(&'a self, subject: &'a str) -> BoxFuture<'a, Result<(), AuthError>> {
        Box::pin(async move {
            self.db
                .sql(
                    Update::table("auth_sessions")
                        .set("revoked", true)
                        .filter(col("subject").eq(subject)),
                )
                .execute()
                .await
                .map_err(store_error)?;
            Ok(())
        })
    }

    fn is_active<'a>(&'a self, session: &'a str) -> BoxFuture<'a, Result<bool, AuthError>> {
        Box::pin(async move {
            let row = self
                .db
                .query::<SessionRow>(
                    Select::from("auth_sessions")
                        .columns(["revoked", "expires_at"])
                        .filter(col("id").eq(session)),
                )
                .fetch_optional()
                .await
                .map_err(store_error)?;
            Ok(row.is_some_and(|session| !session.revoked && session.expires_at > now()))
        })
    }
}
