use axum::{http::HeaderValue, routing::get, Router};
use tower_http::cors::CorsLayer;

async fn hello() -> &'static str {
    "Hello Cedrick, world from Axum!"
}

pub fn app() -> Router {
    let cors = CorsLayer::new().allow_origin([
        HeaderValue::from_static("http://localhost:8080"),
        HeaderValue::from_static("http://127.0.0.1:8080"),
    ]);

    Router::new().route("/", get(hello)).layer(cors)
}