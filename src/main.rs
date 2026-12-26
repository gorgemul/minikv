use axum::{
    Router,
    extract::{Path, Request, State},
    http::StatusCode,
    routing::get,
};
use clap::Parser;
use std::sync::Arc;
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::{Level, info, info_span};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long, default_value_t = 42000)]
    port: u16,
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u16).range(1..))]
    replicas: u16,
    #[arg(short, long, value_delimiter = ',', required = true)]
    volumes: Vec<String>,
}

#[derive(Debug)]
struct AppState {
    port: u16,
    replicas: u16,
    volumes: Vec<String>,
}

impl AppState {
    fn new() -> Self {
        let mut args = Args::parse();
        args.volumes.retain(|volume| !volume.is_empty());
        if (args.volumes.len() as u16) < args.replicas {
            panic!(
                "The number of Volume server: {} is fewer than the number of replicas: {}",
                args.volumes.len(),
                args.replicas
            );
        }
        Self {
            port: args.port,
            replicas: args.replicas,
            volumes: args.volumes,
        }
    }
}

#[tokio::main]
async fn main() {
    let app_state = Arc::new(AppState::new());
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
        ).with_state(app_state.clone());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", app_state.port))
        .await
        .unwrap();
    info!(port = app_state.port, "Server listening");
    axum::serve(listener, app).await.unwrap();
}

async fn read_key(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> (StatusCode, String) {
    info!(%key, ?state, "read_key");
    (StatusCode::FOUND, format!("key={key}"))
}

async fn write_key(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    value: String,
) -> (StatusCode, String) {
    info!(%key, %value, ?state, "write_key");
    (StatusCode::CREATED, format!("key={key}, value={value}"))
}

async fn delete_key(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> (StatusCode, String) {
    info!(%key, ?state, "delete_key");
    (StatusCode::OK, format!("key={key}"))
}
