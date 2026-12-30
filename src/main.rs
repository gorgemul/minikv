use clap::Parser;
use minikv::server;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long, default_value_t = 0)]
    port: u16,
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u16).range(1..))]
    replicas: u16,
    #[arg(short, long, value_delimiter = ',', required = true)]
    volumes: Vec<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_span_events(FmtSpan::NEW))
        .init();
    let mut args = Args::parse();
    args.volumes.retain(|volume| !volume.is_empty());
    if (args.volumes.len() as u16) < args.replicas {
        anyhow::bail!(
            "The number of Volume server: {} is fewer than the number of replicas: {}",
            args.volumes.len(),
            args.replicas
        );
    }
    let server = server::Server::new(args.port, args.replicas, args.volumes).await?;
    if let Err(err) = server.serve().await {
        tracing::error!("Server fatal error: {}", err);
    }
    Ok(())
}
