//! Tests of the routes against a real PostgreSQL server:
//! `TEST_DATABASE_URL=... cargo test --features db-tests`.
//! Each test works in its own database, created and then dropped.

mod alerts;
mod app;
mod auth;
mod carriers;
mod categories;
mod coupons;
mod deliveries;
mod forecasts;
mod orders;
mod products;
mod promotions;
mod reviews;
mod stats;
