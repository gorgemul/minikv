use axum::{
    Router,
    extract::{Path, Request},
    http::StatusCode,
    routing::get,
};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::{Level, info, info_span};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;
const PORT: u16 = 42000;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    let app = Router::new()
        .route("/{key}", get(read_key).put(write_key).delete(delete_key))
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
                let trace_id = Uuid::new_v4();
                info_span!("request", %trace_id, method = %request.method(), uri = %request.uri())
            }).on_response(DefaultOnResponse::new().level(Level::INFO)),
        );
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{PORT}"))
        .await
        .unwrap();
    info!(port = PORT, "Server listening");
    axum::serve(listener, app).await.unwrap();
}

async fn read_key(Path(key): Path<String>) -> (StatusCode, String) {
    info!(%key, "read_key");
    (StatusCode::FOUND, format!("key={key}"))
}

async fn write_key(Path(key): Path<String>, value: String) -> (StatusCode, String) {
    info!(%key, %value, "write_key");
    (StatusCode::CREATED, format!("key={key}, value={value}"))
}

async fn delete_key(Path(key): Path<String>) -> (StatusCode, String) {
    info!(%key, "delete_key");
    (StatusCode::OK, format!("key={key}"))
}
