use anyhow::bail;
use axum::{
    Router,
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use clap::Parser;
use std::sync::Arc;
use tracing::{info, instrument};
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
    http_client: reqwest::Client,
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
        let http_client = reqwest::Client::builder()
            .no_proxy()
            .build()
            .expect("init http client");
        Self {
            http_client,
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
                score: *hasher.finalize().as_bytes(),
            });
        }
        sorted_volumes.sort_by_key(|a| a.score);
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
    fn build_url(&self, volume: &str, path: &str) -> String {
        if volume.starts_with("http://") {
            format!("{volume}{path}")
        } else {
            format!("http://{volume}{path}")
        }
    }
    #[instrument(skip(self), ret, err)]
    async fn get_volume_server(&self, url: &str) -> anyhow::Result<String> {
        info!("start");
        let res = self.http_client.get(url).send().await?;
        if res.status() != StatusCode::OK {
            bail!("\"code={}\"", res.status());
        }
        Ok(res.text().await?)
    }
    #[instrument(skip(self), ret, err)]
    async fn put_volume_server(&self, url: &str, value: Bytes) -> anyhow::Result<()> {
        info!("start");
        let res = self.http_client.put(url).body(value).send().await?;
        if res.status() != StatusCode::CREATED && res.status() != StatusCode::NO_CONTENT {
            bail!("\"code={}\"", res.status());
        }
        Ok(())
    }
    #[instrument(skip(self), ret, err)]
    async fn delete_volume_server(&self, url: &str) -> anyhow::Result<()> {
        info!("start");
        let res = self.http_client.delete(url).send().await?;
        if res.status() != StatusCode::NO_CONTENT {
            bail!("\"code={}\"", res.status());
        }
        Ok(())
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
        .route(
            "/{key}",
            get(handle_get).put(handle_put).delete(handle_delete),
        )
        .with_state(app_state.clone());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", app_state.port))
        .await
        .unwrap();
    info!(port = app_state.port, "Server listening");
    axum::serve(listener, app).await.unwrap();
}

#[instrument(skip(state), fields(trace_id = %Uuid::new_v4()), ret, err)]
async fn handle_get(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> Result<(StatusCode, String), StatusCode> {
    info!("start");
    let volumes = state.key_to_volumes(&key);
    for volume in volumes {
        let path = state.key_to_path(&key);
        if let Ok(text) = state
            .get_volume_server(&state.build_url(&volume, &path))
            .await
        {
            return Ok((StatusCode::OK, text));
        }
    }
    Err(StatusCode::BAD_REQUEST)
}

#[instrument(skip(state), fields(trace_id = %Uuid::new_v4()), ret)]
async fn handle_put(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    value: Bytes,
) -> StatusCode {
    info!("start");
    if value.is_empty() {
        return StatusCode::BAD_REQUEST;
    }
    let volumes = state.key_to_volumes(&key);
    for v in volumes {
        let path = state.key_to_path(&key);
        if state
            .put_volume_server(&state.build_url(&v, &path), value.clone())
            .await
            .is_err()
        {
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    }
    StatusCode::CREATED
}

#[instrument(skip(state), fields(trace_id = %Uuid::new_v4()), ret)]
async fn handle_delete(State(state): State<Arc<AppState>>, Path(key): Path<String>) -> StatusCode {
    info!("start");
    let volumes = state.key_to_volumes(&key);
    for v in volumes {
        let path = state.key_to_path(&key);
        if state
            .delete_volume_server(&state.build_url(&v, &path))
            .await
            .is_err()
        {
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    }
    StatusCode::OK
}
