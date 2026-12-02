//! `/users` and `/users/{id}`: listing, creation and reading.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::{
    dtos::{CreateUserRequest, ListUsersQuery, UserCounts, UserList},
    models::{Role, UserProfile},
    repository,
    validation::{hash_new_password, required, valid_email},
};
use crate::{
    auth::extractor::{AuthenticatedUser, require_self_or_admin},
    errors::database_error,
};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

/// `GET /users`: paginated list of the accounts (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/users",
        tag = "Users",
        params(ListUsersQuery),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Users ordered by id", body = UserList),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn list_users(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Query(query): Query<ListUsersQuery>,
) -> Result<Json<UserList>, StatusCode> {
    user.require(Role::Admin)?;

    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0).max(0);

    let q = query.q.as_deref().filter(|q| !q.trim().is_empty());
    let items = repository::list(&pool, query.role, q, limit, offset)
        .await
        .map_err(database_error)?;
    let total = repository::count(&pool, query.role, q)
        .await
        .map_err(database_error)?;

    Ok(Json(UserList { items, total }))
}

/// `POST /users`: creates an account and its client or carrier profile (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        post,
        path = "/users",
        tag = "Users",
        request_body = CreateUserRequest,
        security(("bearer_auth" = [])),
        responses(
            (status = 201, description = "Created user", body = UserProfile),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 409, description = "Email already used"),
            (status = 422, description = "Invalid or missing field"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn create_user(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Json(request): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserProfile>), StatusCode> {
    user.require(Role::Admin)?;

    let email = valid_email(&request.email)?;
    let full_name = required(&request.full_name)?;
    if (request.role == Role::Carrier) != request.carrier.is_some() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let hash = hash_new_password(request.password).await?;

    // The account and its profile are created together or not at all.
    let mut tx = pool.begin().await.map_err(database_error)?;
    let created = repository::insert(
        &mut tx,
        email,
        &hash,
        request.role,
        full_name,
        request.phone.as_deref(),
    )
    .await
    .map_err(database_error)?;

    if let Some(carrier) = request.carrier {
        repository::insert_carrier(
            &mut tx,
            created.id,
            required(&carrier.company_name)?,
            carrier.vehicle_type,
            carrier.zone.as_deref(),
        )
        .await
        .map_err(database_error)?;
    }

    tx.commit().await.map_err(database_error)?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// `GET /users/counts`: per-role counts of all accounts (admin).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/users/counts",
        tag = "Users",
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Per-role user counts", body = UserCounts),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Not an admin"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn count_users(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
) -> Result<Json<UserCounts>, StatusCode> {
    user.require(Role::Admin)?;
    let counts = repository::count_by_role(&pool)
        .await
        .map_err(database_error)?;
    Ok(Json(counts))
}

/// `GET /users/{id}`: profile of one account (admin or owner).
#[cfg_attr(
    feature = "openapi",
    utoipa::path(
        get,
        path = "/users/{id}",
        tag = "Users",
        params(("id" = i64, Path, description = "User id")),
        security(("bearer_auth" = [])),
        responses(
            (status = 200, description = "Profile", body = UserProfile),
            (status = 401, description = "Missing or invalid access token"),
            (status = 403, description = "Another user's account"),
            (status = 404, description = "Unknown user"),
            (status = 500, description = "Internal error")
        )
    )
)]
pub async fn get_user(
    State(pool): State<PgPool>,
    user: AuthenticatedUser,
    Path(id): Path<i64>,
) -> Result<Json<UserProfile>, StatusCode> {
    require_self_or_admin(&user, id)?;

    repository::find_profile(&pool, id)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
