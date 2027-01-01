//! Sweeto API entry-point.
//!
//! Uses Axum 0.7, runs on a single thread for now.
//! Database connection pool created from `DATABASE_URL` env var.

use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use sweeto_shared::{DbCommand, DbCommandResult, Money};
use tower_http::trace::TraceLayer;

mod handlers;
mod routes;

#[derive(Debug, Clone, Deserialize)]
struct AppConfig {
    #[serde(default = "default_port")]
    port: u16,
}

fn default_port() -> u16 {
    8080
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cfg = AppConfig {
        port: std::env::var("API_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or_else(default_port),
    };

    // Connect to the database
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://localhost/sweeto".to_string());
    let pool = sweeto_db::connect(&database_url).await.unwrap();

    let app = Router::new()
        .route("/health", get(handlers::health))
        .route("/api/v1/money", get(handlers::demo_money))
        .route(
            "/db/create_bakery",
            post(|axum::Json(command): axum::Json<DbCommand>| async move {
                let result = sweeto_db::translate_and_execute(&pool, command).await;
                match result {
                    Ok(r) => Json(r),
                    Err(e) => Json(DbCommandResult {
                        status: "error".to_string(),
                        message: e.to_string(),
                        data: None,
                        warnings: None,
                    }),
                }
            }),
        )
        .route(
            "/db/create_cake",
            post(|axum::Json(command): axum::Json<DbCommand>| async move {
                let result = sweeto_db::translate_and_execute(&pool, command).await;
                match result {
                    Ok(r) => Json(r),
                    Err(e) => Json(DbCommandResult {
                        status: "error".to_string(),
                        message: e.to_string(),
                        data: None,
                        warnings: None,
                    }),
                }
            }),
        )
        .route(
            "/db/create_order",
            post(|axum::Json(command): axum::Json<DbCommand>| async move {
                let result = sweeto_db::translate_and_execute(&pool, command).await;
                match result {
                    Ok(r) => Json(r),
                    Err(e) => Json(DbCommandResult {
                        status: "error".to_string(),
                        message: e.to_string(),
                        data: None,
                        warnings: None,
                    }),
                }
            }),
        )
        .layer(TraceLayer::new_for_http());

    let addr = format!("0.0.0.0:{}", cfg.port);
    tracing::info!("Sweeto API listening on {}", addr);

    axum::Server::bind(&addr.parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}
