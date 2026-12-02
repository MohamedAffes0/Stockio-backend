//! Every route of the API is mounted here.

mod health_routes;
#[cfg(feature = "openapi")]
mod openapi;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{delete, get, post, put},
};

use crate::{
    alerts::{alert_routes, refresh_routes},
    auth::{auth_routes, session_routes},
    carriers::carrier_routes,
    cart::{cart_routes, item_routes},
    categories::{admin_routes as category_admin_routes, category_routes},
    clients::client_routes,
    coupons::{
        admin_routes as coupon_admin_routes, campaign_routes, coupon_routes, targeting_routes,
    },
    deliveries::{
        assignment_routes, count_routes as delivery_counts, delivery_routes, progress_routes,
    },
    forecasts::{forecast_routes, job_routes},
    orders::{
        checkout, count_routes as order_counts, order_routes, shipping_routes, status_routes,
    },
    products::{
        admin_routes, count_routes,
        image_routes::{self, MAX_IMAGES},
        product_routes, stock_routes,
    },
    promotions::{admin_routes as promotion_admin_routes, promotion_routes},
    recommendations::recommendation_routes,
    reviews::{review_routes, write_routes},
    server::AppState,
    stats::stats_routes,
    storage::upload::MAX_FILE_SIZE,
    users::{account_routes, user_routes},
};

pub fn router() -> Router<AppState> {
    // A full upload, plus 1 MB for the multipart headers.
    let upload_limit = DefaultBodyLimit::max(MAX_IMAGES * MAX_FILE_SIZE + 1024 * 1024);

    with_api_docs(Router::new())
        // Health
        .route("/health", get(health_routes::health))
        // Authentication
        .route("/auth/register", post(auth_routes::register))
        .route("/auth/login", post(auth_routes::login))
        .route("/auth/refresh", post(session_routes::refresh_token))
        .route("/auth/logout", post(session_routes::logout))
        .route("/auth/me", get(session_routes::get_current_user))
        // Client profile
        .route(
            "/clients/me",
            get(client_routes::get_profile).put(client_routes::update_profile),
        )
        // Shopping cart
        .route(
            "/cart",
            get(cart_routes::get_cart).delete(cart_routes::clear_cart),
        )
        .route(
            "/cart/items/{product_id}",
            put(item_routes::set_item).delete(item_routes::remove_item),
        )
        // Suggestions (ML service)
        .route(
            "/recommendations",
            get(recommendation_routes::home_recommendations),
        )
        .route(
            "/cart/recommendations",
            get(recommendation_routes::cart_recommendations),
        )
        // Shipping fee
        .route("/shipping", get(shipping_routes::get_shipping))
        // Orders
        .route(
            "/orders",
            get(order_routes::list_orders).post(checkout::create_order),
        )
        .route("/orders/counts", get(order_counts::count_orders))
        .route("/orders/{id}", get(order_routes::get_order))
        .route("/orders/{id}/cancel", post(status_routes::cancel_order))
        .route("/orders/{id}/status", put(status_routes::update_status))
        // Carriers
        .route("/carriers", get(carrier_routes::list_carriers))
        .route("/carriers/counts", get(carrier_routes::count_carriers))
        .route(
            "/carriers/{id}",
            get(carrier_routes::get_carrier).put(carrier_routes::update_carrier),
        )
        // Deliveries
        .route(
            "/deliveries",
            get(delivery_routes::list_deliveries).post(assignment_routes::assign),
        )
        .route("/deliveries/counts", get(delivery_counts::count_deliveries))
        .route(
            "/deliveries/{id}",
            get(delivery_routes::get_delivery).put(assignment_routes::replan),
        )
        .route(
            "/deliveries/{id}/status",
            put(progress_routes::update_progress),
        )
        .route(
            "/deliveries/{id}/rating",
            put(progress_routes::rate_delivery),
        )
        // Categories and products
        .route(
            "/categories",
            get(category_routes::list_categories).post(category_admin_routes::create_category),
        )
        .route(
            "/categories/{id}",
            get(category_routes::get_category)
                .put(category_admin_routes::update_category)
                .delete(category_admin_routes::delete_category),
        )
        .route(
            "/products",
            get(product_routes::list_products).post(admin_routes::create_product),
        )
        .route("/products/counts", get(count_routes::count_products))
        .route(
            "/products/{id}",
            get(product_routes::get_product)
                .put(admin_routes::update_product)
                .delete(admin_routes::delete_product),
        )
        .route("/products/{id}/stock", post(stock_routes::change_stock))
        // Product images
        .route(
            "/products/{id}/images",
            get(image_routes::list_images)
                .post(image_routes::upload_images)
                .layer(upload_limit),
        )
        .route(
            "/products/{id}/images/{file}",
            delete(image_routes::delete_image),
        )
        // Promotions
        .route(
            "/promotions",
            get(promotion_routes::list_promotions).post(promotion_admin_routes::create_promotion),
        )
        .route(
            "/promotions/counts",
            get(promotion_routes::count_promotions),
        )
        .route(
            "/promotions/{id}",
            get(promotion_routes::get_promotion)
                .put(promotion_admin_routes::update_promotion)
                .delete(promotion_admin_routes::delete_promotion),
        )
        // Coupons
        .route(
            "/coupons",
            get(coupon_routes::list_coupons).post(coupon_admin_routes::create_coupon),
        )
        .route(
            "/coupons/candidates",
            get(targeting_routes::list_candidates),
        )
        .route("/coupons/counts", get(coupon_routes::count_coupons))
        .route("/coupons/campaigns", post(campaign_routes::create_campaign))
        .route(
            "/coupons/{id}",
            get(coupon_routes::get_coupon)
                .put(coupon_admin_routes::update_coupon)
                .delete(coupon_admin_routes::delete_coupon),
        )
        // Dashboard figures (admin)
        .route("/stats/overview", get(stats_routes::overview))
        .route("/stats/sales", get(stats_routes::daily_sales))
        .route("/stats/top-products", get(stats_routes::top_products))
        // Alerts (admin)
        .route("/alerts", get(alert_routes::list_alerts))
        .route("/alerts/{id}/resolve", put(alert_routes::resolve_alert))
        .route("/alerts/refresh", post(refresh_routes::refresh_alerts))
        // Demand forecasts (admin)
        .route("/forecasts", get(forecast_routes::list_forecasts))
        .route("/forecasts/refresh", post(job_routes::refresh_forecasts))
        .route("/forecasts/status", get(job_routes::forecast_status))
        .route(
            "/products/{id}/forecast",
            get(forecast_routes::product_forecast),
        )
        // Reviews
        .route("/products/{id}/reviews", get(review_routes::list_reviews))
        .route("/products/{id}/review", put(write_routes::put_review))
        .route("/reviews/{id}", delete(write_routes::delete_review))
        // Users
        .route(
            "/users",
            get(user_routes::list_users).post(user_routes::create_user),
        )
        .route("/users/counts", get(user_routes::count_users))
        .route(
            "/users/{id}",
            get(user_routes::get_user)
                .put(account_routes::update_user)
                .delete(account_routes::delete_user),
        )
        .route("/users/{id}/password", put(account_routes::change_password))
        .route("/users/{id}/active", put(account_routes::set_active))
}

/// Swagger UI at `/swagger-ui`, only built with the `openapi` feature.
#[cfg(feature = "openapi")]
fn with_api_docs(router: Router<AppState>) -> Router<AppState> {
    use utoipa::OpenApi;

    router.merge(
        utoipa_swagger_ui::SwaggerUi::new("/swagger-ui")
            .url("/api-docs/openapi.json", openapi::ApiDoc::openapi()),
    )
}

#[cfg(not(feature = "openapi"))]
fn with_api_docs(router: Router<AppState>) -> Router<AppState> {
    router
}
