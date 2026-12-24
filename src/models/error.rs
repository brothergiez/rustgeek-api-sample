use rustgeek::auth::AuthError;
use rustgeek::database::DbError;
use rustgeek::prelude::*;

/// Failures of the account business rules.
///
/// Services return these errors; the conversion into [`GeekError`] is the
/// single place where they are mapped to HTTP statuses and codes.
#[derive(Debug)]
pub enum UserError {
    NotFound,
    EmailTaken,
    Forbidden,
    InvalidCredentials,
    InvalidSubject,
    Database(DbError),
    Auth(AuthError),
}

impl From<DbError> for UserError {
    fn from(error: DbError) -> Self {
        if error.is_unique_violation() {
            Self::EmailTaken
        } else {
            Self::Database(error)
        }
    }
}

impl From<AuthError> for UserError {
    fn from(error: AuthError) -> Self {
        Self::Auth(error)
    }
}

impl From<UserError> for GeekError {
    fn from(error: UserError) -> Self {
        match error {
            UserError::NotFound => GeekError::not_found("User not found"),
            UserError::EmailTaken => GeekError::conflict("This email is already registered"),
            UserError::Forbidden => GeekError::forbidden("You can only change your own account"),
            UserError::InvalidCredentials => GeekError::unauthorized("Invalid email or password")
                .with_code("INVALID_CREDENTIALS"),
            UserError::InvalidSubject => GeekError::unauthorized("Invalid token subject"),
            UserError::Database(error) => error.into(),
            UserError::Auth(error) => error.into(),
        }
    }
}
