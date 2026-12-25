use std::sync::Arc;

use rustgeek::auth::{Identity, Require};
use rustgeek::prelude::*;

use crate::models::User;
use crate::requests::{CreateUserRequest, ListUsersQuery, UpdateUserRequest};
use crate::services::UserService;

#[controller("/users", tag = "Users", middleware = Require::authenticated())]
pub struct UserController {
    users: Arc<UserService>,
}

#[routes]
impl UserController {
    /// List users.
    #[get(
        name = "users.index",
        middleware = Require::role("admin"),
        errors(401 = "Authentication required", 403 = "Administrator role required")
    )]
    async fn index(
        &self,
        Valid(Query(query)): Valid<Query<ListUsersQuery>>,
    ) -> GeekResult<Json<Vec<User>>> {
        Ok(Json(self.users.list(query.offset, query.limit).await?))
    }

    /// Show the signed-in user.
    #[get("/me", name = "users.me", errors(401 = "Authentication required"))]
    async fn me(&self, user: Identity) -> GeekResult<Json<User>> {
        Ok(Json(self.users.me(&user).await?))
    }

    /// Show one user.
    #[get(
        "/:id<uint>",
        name = "users.show",
        errors(401 = "Authentication required", 404 = "No such user")
    )]
    async fn show(&self, Path(id): Path<u64>) -> GeekResult<Json<User>> {
        Ok(Json(self.users.get(id).await?))
    }

    /// Create a user.
    #[post(
        name = "users.store",
        status = 201,
        middleware = Require::role("admin"),
        errors(
            401 = "Authentication required",
            403 = "Administrator role required",
            409 = "The email is already registered"
        )
    )]
    async fn store(
        &self,
        Valid(Json(input)): Valid<Json<CreateUserRequest>>,
    ) -> GeekResult<(StatusCode, Json<User>)> {
        Ok((StatusCode::CREATED, Json(self.users.create(input).await?)))
    }

    /// Update the signed-in user's account.
    #[patch(
        "/:id<uint>",
        name = "users.update",
        errors(
            401 = "Authentication required",
            403 = "You can only change your own account",
            404 = "No such user",
            409 = "The email is already registered"
        )
    )]
    async fn update(
        &self,
        user: Identity,
        Path(id): Path<u64>,
        Valid(Json(input)): Valid<Json<UpdateUserRequest>>,
    ) -> GeekResult<Json<User>> {
        Ok(Json(self.users.update(&user, id, input).await?))
    }

    /// Delete a user. Owners may delete themselves; admins may delete any account.
    #[delete(
        "/:id<uint>",
        name = "users.destroy",
        status = 204,
        errors(
            401 = "Authentication required",
            403 = "You can only delete your own account",
            404 = "No such user"
        )
    )]
    async fn destroy(&self, user: Identity, Path(id): Path<u64>) -> GeekResult<StatusCode> {
        self.users.delete(&user, id).await?;
        Ok(StatusCode::NO_CONTENT)
    }
}
