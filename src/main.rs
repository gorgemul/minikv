use axum::{
    Router,
    body::Bytes,
    extract::{Path, Request, State},
    http::StatusCode,
    routing::get,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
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

struct SortedVolume<'a> {
    volume: &'a str,
    score: [u8; blake3::OUT_LEN],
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
    fn key_to_volumes(&self, key: &str) -> Vec<String> {
        let mut sorted_volumes: Vec<SortedVolume> = vec![];
        for volume in &self.volumes {
            let mut hasher = blake3::Hasher::new();
            hasher.update(key.as_bytes());
            hasher.update(volume.as_bytes());
            sorted_volumes.push(SortedVolume {
                volume,
                score: hasher.finalize().as_bytes().clone(),
            });
        }
        sorted_volumes.sort_by(|a, b| a.score.cmp(&b.score));
        sorted_volumes
            .into_iter()
            .take(self.replicas as usize)
            .map(|v| v.volume.to_string())
            .collect()
    }
    fn key_to_path(&self, key: &str) -> String {
        let hash = blake3::hash(key.as_bytes());
        let bytes = hash.as_bytes();
        let base64_key = URL_SAFE_NO_PAD.encode(key);
        format!("/{:02x}/{:02x}/{}", bytes[0], bytes[1], base64_key)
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
    let volumes = state.key_to_volumes(&key);
    for v in volumes {
        let path = state.key_to_path(&key);
        info!(write_volume = format!("{v}{path}"), "read from");
    }
    (StatusCode::FOUND, format!("key={key}"))
}

async fn write_key(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    value: Bytes,
) -> (StatusCode, String) {
    let volumes = state.key_to_volumes(&key);
    info!(value_len = value.len(), "write_key");
    for v in volumes {
        let path = state.key_to_path(&key);
        info!(write_volume = format!("{v}{path}"), "write to");
    }
    (StatusCode::CREATED, format!("key={key}"))
}

async fn delete_key(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> (StatusCode, String) {
    info!(%key, ?state, "delete_key");
    (StatusCode::OK, format!("key={key}"))
}
