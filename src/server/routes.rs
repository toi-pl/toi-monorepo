use axum::{Json, Router, routing::get};
use serde::Serialize;

pub fn router() -> Router {
    Router::new().route("/api/hello", get(hello))
}

#[derive(Serialize)]
struct HelloResponse {
    name: String,
}

async fn hello() -> Json<HelloResponse> {
    Json(HelloResponse {
        name: "World".to_string(),
    })
}
