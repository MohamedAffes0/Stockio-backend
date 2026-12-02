//! SQL queries on the accounts.

use sqlx::{PgConnection, PgPool};

use super::{
    dtos::UserCounts,
    models::{AdminUserRow, Role, UserProfile, VehicleType},
};
use crate::auth::models::Credentials;

pub async fn find_profile(pool: &PgPool, id: i64) -> sqlx::Result<Option<UserProfile>> {
    sqlx::query_as(
        "SELECT id, email, full_name, phone, role, is_active FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Data needed to check a login. Returns `None` for unknown or inactive accounts.
pub async fn find_credentials(pool: &PgPool, email: &str) -> sqlx::Result<Option<Credentials>> {
    sqlx::query_as(
        "SELECT id, password_hash, role FROM users WHERE email = $1 AND is_active = true",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

/// One page of users ordered by id, optionally filtered by role and search.
/// Includes carrier details (company, vehicle, zone) for carrier accounts.
pub async fn list(
    pool: &PgPool,
    role: Option<Role>,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<AdminUserRow>> {
    sqlx::query_as(
        "SELECT u.id, u.email, u.full_name, u.phone, u.role, u.is_active,
                c.company_name, c.vehicle_type::text AS vehicle_type, c.zone::text AS zone
            FROM users u
            LEFT JOIN carriers c ON c.user_id = u.id
            WHERE ($1::text IS NULL OR u.role = $1)
                AND ($2::text IS NULL OR u.full_name ILIKE '%' || $2 || '%'
                    OR u.email ILIKE '%' || $2 || '%'
                    OR u.phone ILIKE '%' || $2 || '%')
            ORDER BY u.id LIMIT $3 OFFSET $4",
    )
    .bind(role.map(Role::as_str))
    .bind(q)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &PgPool, role: Option<Role>, q: Option<&str>) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM users
            WHERE ($1::text IS NULL OR role = $1)
                AND ($2::text IS NULL OR full_name ILIKE '%' || $2 || '%'
                    OR email ILIKE '%' || $2 || '%'
                    OR phone ILIKE '%' || $2 || '%')",
    )
    .bind(role.map(Role::as_str))
    .bind(q)
    .fetch_one(pool)
    .await
}

/// Per-role counts of all accounts (not filtered by search).
pub async fn count_by_role(pool: &PgPool) -> sqlx::Result<UserCounts> {
    sqlx::query_as(
        "SELECT COUNT(*) AS all,
                COUNT(*) FILTER (WHERE role = 'client') AS clients,
                COUNT(*) FILTER (WHERE role = 'carrier') AS carriers,
                COUNT(*) FILTER (WHERE role = 'admin') AS admins
         FROM users",
    )
    .fetch_one(pool)
    .await
}

/// Inserts an account, with its empty `clients` row for a client.
/// Call it in a transaction so that both rows are created together.
pub async fn insert(
    conn: &mut PgConnection,
    email: &str,
    password_hash: &str,
    role: Role,
    full_name: &str,
    phone: Option<&str>,
) -> sqlx::Result<UserProfile> {
    let created: UserProfile = sqlx::query_as(
        "INSERT INTO users (email, password_hash, role, full_name, phone)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, email, full_name, phone, role, is_active",
    )
    .bind(email)
    .bind(password_hash)
    .bind(role.as_str())
    .bind(full_name)
    .bind(phone)
    .fetch_one(&mut *conn)
    .await?;

    if role == Role::Client {
        sqlx::query("INSERT INTO clients (user_id) VALUES ($1)")
            .bind(created.id)
            .execute(conn)
            .await?;
    }
    Ok(created)
}

pub async fn insert_carrier(
    conn: &mut PgConnection,
    user_id: i64,
    company_name: &str,
    vehicle_type: VehicleType,
    zone: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO carriers (user_id, company_name, vehicle_type, zone)
            VALUES ($1, $2, $3, $4::governorate)",
    )
    .bind(user_id)
    .bind(company_name)
    .bind(vehicle_type.as_str())
    .bind(zone)
    .execute(conn)
    .await?;
    Ok(())
}

/// Returns `None` if the user does not exist.
pub async fn update(
    pool: &PgPool,
    id: i64,
    email: &str,
    full_name: &str,
    phone: Option<&str>,
) -> sqlx::Result<Option<UserProfile>> {
    sqlx::query_as(
        "UPDATE users SET email = $2, full_name = $3, phone = $4 WHERE id = $1
            RETURNING id, email, full_name, phone, role, is_active",
    )
    .bind(id)
    .bind(email)
    .bind(full_name)
    .bind(phone)
    .fetch_optional(pool)
    .await
}

pub async fn find_password_hash(pool: &PgPool, id: i64) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Returns `false` if the user does not exist.
pub async fn set_password_hash(pool: &PgPool, id: i64, hash: &str) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE users SET password_hash = $2 WHERE id = $1")
        .bind(id)
        .bind(hash)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Activates or deactivates an account. Returns `false` if the user does not exist.
pub async fn set_active(pool: &PgPool, id: i64, active: bool) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE users SET is_active = $2 WHERE id = $1")
        .bind(id)
        .bind(active)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Returns `false` if the user does not exist.
pub async fn delete(pool: &PgPool, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}
