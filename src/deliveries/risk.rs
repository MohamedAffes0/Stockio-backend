//! Late delivery risk: the ML service scores a delivery when it leaves and
//! writes an alert if the risk is high.

use std::time::Duration;

use sqlx::PgPool;

use crate::{alerts::repository as alerts, ml::client::MlClient};

/// The ML service reloads several large tables for one score.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Scores in the background: the carrier does not wait, and an ML failure
/// never blocks the delivery.
pub fn score_in_background(pool: PgPool, ml: MlClient, delivery_id: i64) {
    tokio::spawn(async move {
        let path = format!("/delivery/risk?delivery_id={delivery_id}");
        if let Err(error) = ml.start_within(&path, TIMEOUT).await {
            tracing::warn!(%error, delivery_id, "delivery risk not scored");
            return;
        }
        // The delivery may have ended while it was being scored.
        if let Err(error) = alerts::resolve_ended_delivery(&pool, delivery_id).await {
            tracing::warn!(%error, delivery_id, "delay alert not closed");
        }
    });
}
