use std::env;

use anyhow::{Context, bail, ensure};
use sqlx::PgPool;

use crate::auth::password;

/// Creates the first admin from `ADMIN_EMAIL`, `ADMIN_PASSWORD` and
/// `ADMIN_FULL_NAME`, unless an admin who can log in already exists.
pub async fn ensure_first_admin(pool: &PgPool) -> anyhow::Result<()> {
    // The admins of the sample dataset have a placeholder hash: they do not count.
    let admin_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users
            WHERE role = 'admin' AND password_hash NOT LIKE '%PLACEHOLDER%')",
    )
    .fetch_one(pool)
    .await
    .context("failed to look for an admin (have the migrations been run?)")?;

    if admin_exists {
        return Ok(());
    }

    // Docker Compose passes unset variables as empty strings.
    let var = |name| env::var(name).ok().filter(|value| !value.is_empty());
    let (email, password) = match (var("ADMIN_EMAIL"), var("ADMIN_PASSWORD")) {
        (Some(email), Some(password)) => (email, password),
        (None, None) => {
            tracing::warn!("no admin account: set ADMIN_EMAIL and ADMIN_PASSWORD to create one");
            return Ok(());
        }
        _ => bail!("ADMIN_EMAIL and ADMIN_PASSWORD must be set together"),
    };
    ensure!(
        password.chars().count() >= 8,
        "ADMIN_PASSWORD must be at least 8 characters long"
    );
    let full_name = var("ADMIN_FULL_NAME").unwrap_or_else(|| "Administrator".into());
    let hash = password::hash(&password).map_err(|e| anyhow::anyhow!("hashing failed: {e}"))?;

    // An existing account is never overwritten nor promoted.
    let inserted = sqlx::query(
        "INSERT INTO users (email, password_hash, role, full_name)
            VALUES ($1, $2, 'admin', $3)
            ON CONFLICT (email) DO NOTHING",
    )
    .bind(&email)
    .bind(&hash)
    .bind(&full_name)
    .execute(pool)
    .await
    .context("failed to create the first admin")?
    .rows_affected();

    ensure!(
        inserted == 1,
        "cannot create the first admin: {email} is already used by another account"
    );
    tracing::info!(%email, "first admin created");
    Ok(())
}
