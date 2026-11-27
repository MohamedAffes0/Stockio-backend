//! Tests of the routes against a real PostgreSQL server:
//! `TEST_DATABASE_URL=... cargo test --features db-tests`.
//! Each test works in its own database, created and then dropped.

mod app;
mod auth;
mod coupons;
mod deliveries;
mod orders;
mod products;
