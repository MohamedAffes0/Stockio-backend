use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use super::health_routes;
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
    products::{admin_routes, count_routes, image_routes, product_routes, stock_routes},
    promotions::{admin_routes as promotion_admin_routes, promotion_routes},
    recommendations::recommendation_routes,
    reviews::{review_routes, write_routes},
    stats::stats_routes,
    users::{account_routes, user_routes},
};

/// OpenAPI description of the API: list every documented handler here.
#[derive(OpenApi)]
#[openapi(
    info(title = "Stockio API"),
    paths(
        health_routes::health,
        auth_routes::register,
        auth_routes::login,
        session_routes::refresh_token,
        session_routes::logout,
        session_routes::get_current_user,
        client_routes::get_profile,
        client_routes::update_profile,
        cart_routes::get_cart,
        cart_routes::clear_cart,
        item_routes::set_item,
        item_routes::remove_item,
        recommendation_routes::home_recommendations,
        recommendation_routes::cart_recommendations,
        shipping_routes::get_shipping,
        checkout::create_order,
        order_routes::list_orders,
        order_counts::count_orders,
        order_routes::get_order,
        status_routes::cancel_order,
        status_routes::update_status,
        carrier_routes::list_carriers,
        carrier_routes::count_carriers,
        carrier_routes::get_carrier,
        carrier_routes::update_carrier,
        delivery_routes::list_deliveries,
        delivery_counts::count_deliveries,
        delivery_routes::get_delivery,
        assignment_routes::assign,
        assignment_routes::replan,
        progress_routes::update_progress,
        progress_routes::rate_delivery,
        category_routes::list_categories,
        category_routes::get_category,
        category_admin_routes::create_category,
        category_admin_routes::update_category,
        category_admin_routes::delete_category,
        product_routes::list_products,
        count_routes::count_products,
        product_routes::get_product,
        admin_routes::create_product,
        admin_routes::update_product,
        admin_routes::delete_product,
        stock_routes::change_stock,
        image_routes::list_images,
        image_routes::upload_images,
        image_routes::delete_image,
        promotion_routes::list_promotions,
        promotion_routes::get_promotion,
        promotion_routes::count_promotions,
        promotion_admin_routes::create_promotion,
        promotion_admin_routes::update_promotion,
        promotion_admin_routes::delete_promotion,
        coupon_routes::list_coupons,
        coupon_routes::count_coupons,
        coupon_routes::get_coupon,
        coupon_admin_routes::create_coupon,
        coupon_admin_routes::update_coupon,
        coupon_admin_routes::delete_coupon,
        targeting_routes::list_candidates,
        campaign_routes::create_campaign,
        stats_routes::overview,
        stats_routes::daily_sales,
        stats_routes::top_products,
        alert_routes::list_alerts,
        alert_routes::resolve_alert,
        refresh_routes::refresh_alerts,
        forecast_routes::list_forecasts,
        forecast_routes::product_forecast,
        job_routes::refresh_forecasts,
        job_routes::forecast_status,
        review_routes::list_reviews,
        write_routes::put_review,
        write_routes::delete_review,
        user_routes::list_users,
        user_routes::count_users,
        user_routes::create_user,
        user_routes::get_user,
        account_routes::update_user,
        account_routes::change_password,
        account_routes::set_active,
        account_routes::delete_user,
    ),
    modifiers(&BearerAuth)
)]
pub struct ApiDoc;

/// Declares the `Authorization: Bearer <access_token>` scheme.
struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi
            .components
            .get_or_insert_default()
            .add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
    }
}
