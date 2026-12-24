use rustgeek::BoxFuture;
use rustgeek::database::{Database, DbError, Delete, Insert, Order, Select, Update, col};
use serde::Deserialize;

use crate::models::User;

#[derive(Debug, Clone, Deserialize)]
pub struct UserRecord {
    pub id: u64,
    pub email: String,
    pub password_hash: String,
    pub role: String,
}

/// Data access for accounts. Tests can swap in another implementation.
pub trait UserRepository: Send + Sync {
    fn list(&self, offset: u64, limit: u64) -> BoxFuture<'_, Result<Vec<User>, DbError>>;
    fn find(&self, id: u64) -> BoxFuture<'_, Result<Option<User>, DbError>>;
    fn find_by_email(&self, email: &str) -> BoxFuture<'_, Result<Option<UserRecord>, DbError>>;
    fn create<'a>(
        &'a self,
        email: &'a str,
        password_hash: &'a str,
        role: &'a str,
    ) -> BoxFuture<'a, Result<User, DbError>>;
    fn update<'a>(
        &'a self,
        id: u64,
        email: Option<&'a str>,
        password_hash: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Option<User>, DbError>>;
    fn delete(&self, id: u64) -> BoxFuture<'_, Result<bool, DbError>>;
}

/// MySQL implementation of [`UserRepository`].
pub struct MysqlUserRepository {
    db: Database,
}

impl MysqlUserRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}

impl UserRepository for MysqlUserRepository {
    fn list(&self, offset: u64, limit: u64) -> BoxFuture<'_, Result<Vec<User>, DbError>> {
        Box::pin(async move {
            self.db
                .query(
                    Select::from("users")
                        .columns(["id", "email", "role"])
                        .order_by("id", Order::Asc)
                        .limit(limit)
                        .offset(offset),
                )
                .fetch_all()
                .await
        })
    }

    fn find(&self, id: u64) -> BoxFuture<'_, Result<Option<User>, DbError>> {
        Box::pin(async move {
            self.db
                .query(
                    Select::from("users")
                        .columns(["id", "email", "role"])
                        .filter(col("id").eq(id)),
                )
                .fetch_optional()
                .await
        })
    }

    fn find_by_email(&self, email: &str) -> BoxFuture<'_, Result<Option<UserRecord>, DbError>> {
        let email = email.to_owned();
        Box::pin(async move {
            self.db
                .query(
                    Select::from("users")
                        .columns(["id", "email", "password_hash", "role"])
                        .filter(col("email").eq(email)),
                )
                .fetch_optional()
                .await
        })
    }

    fn create<'a>(
        &'a self,
        email: &'a str,
        password_hash: &'a str,
        role: &'a str,
    ) -> BoxFuture<'a, Result<User, DbError>> {
        Box::pin(async move {
            let result = self
                .db
                .sql(
                    Insert::into("users")
                        .value("email", email)
                        .value("password_hash", password_hash)
                        .value("role", role),
                )
                .execute()
                .await?;

            let id = result.last_insert_id().ok_or_else(|| {
                DbError::decode(Some("id"), "MySQL did not return the inserted user id")
            })?;

            Ok(User {
                id,
                email: email.to_owned(),
                role: role.to_owned(),
            })
        })
    }

    fn update<'a>(
        &'a self,
        id: u64,
        email: Option<&'a str>,
        password_hash: Option<&'a str>,
    ) -> BoxFuture<'a, Result<Option<User>, DbError>> {
        Box::pin(async move {
            let mut update = Update::table("users").filter(col("id").eq(id));
            if let Some(email) = email {
                update = update.set("email", email);
            }
            if let Some(password_hash) = password_hash {
                update = update.set("password_hash", password_hash);
            }

            if email.is_some() || password_hash.is_some() {
                self.db.sql(update).execute().await?;
            }

            self.find(id).await
        })
    }

    fn delete(&self, id: u64) -> BoxFuture<'_, Result<bool, DbError>> {
        Box::pin(async move {
            let result = self
                .db
                .sql(Delete::from("users").filter(col("id").eq(id)))
                .execute()
                .await?;
            Ok(result.rows_affected() > 0)
        })
    }
}
