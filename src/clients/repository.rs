//! SQL queries on the client profiles.

use sqlx::{PgConnection, PgPool};

use super::dtos::ClientProfile;

pub async fn find(pool: &PgPool, user_id: i64) -> sqlx::Result<Option<ClientProfile>> {
    sqlx::query_as(
        "SELECT birth_date, sex, governorate::text AS governorate, city, occupation,
                education_level, marital_status, household_size, income_bracket,
                consent_profiling,
                ARRAY(SELECT category_id FROM client_interests
                    WHERE client_id = clients.user_id ORDER BY category_id) AS interests
            FROM clients WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Replaces every field except the interests. Returns `false` if the client
/// does not exist.
pub async fn update(
    conn: &mut PgConnection,
    user_id: i64,
    profile: &ClientProfile,
) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE clients SET birth_date = $2, sex = $3, governorate = $4::governorate,
                city = $5, occupation = $6, education_level = $7, marital_status = $8,
                household_size = $9, income_bracket = $10, consent_profiling = $11
            WHERE user_id = $1",
    )
    .bind(user_id)
    .bind(profile.birth_date)
    .bind(profile.sex)
    .bind(profile.governorate.as_deref())
    .bind(profile.city.as_deref())
    .bind(profile.occupation)
    .bind(profile.education_level)
    .bind(profile.marital_status)
    .bind(profile.household_size)
    .bind(profile.income_bracket)
    .bind(profile.consent_profiling)
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Call it in a transaction: the old interests are deleted first.
pub async fn replace_interests(
    conn: &mut PgConnection,
    user_id: i64,
    category_ids: &[i32],
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM client_interests WHERE client_id = $1")
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO client_interests (client_id, category_id)
            SELECT $1, UNNEST($2::int[])",
    )
    .bind(user_id)
    .bind(category_ids)
    .execute(conn)
    .await?;
    Ok(())
}
