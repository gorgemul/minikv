mod server;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_span_events(FmtSpan::NEW))
        .init();
    let server = server::Server::new().await?;
    if let Err(err) = server.serve().await {
        tracing::error!("Server fatal error: {}", err);
    }
    Ok(())
}
