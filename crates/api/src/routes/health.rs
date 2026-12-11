use axum::{Router, http::StatusCode, routing::get};

use crate::state::AppState;

pub fn health_routes() -> Router<AppState> {
    Router::new().route("/health", get(health_check))
}

async fn health_check() -> (StatusCode, &'static str) {
    (StatusCode::OK, "ok")
}
