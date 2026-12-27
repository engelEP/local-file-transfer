use std::{
    io,
    net::{IpAddr, SocketAddr},
    path::Path,
    sync::Arc,
    time::Duration,
};

use anyhow::Context;
use clap::Parser;
use local_transfer_server::{
    config::Config,
    http::{AppState, router},
    net,
    services::{
        auth::{AuthService, generate_pin},
        files::{FilePolicy, FileService},
        storage::Storage,
    },
};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

const CLEANUP_INTERVAL: Duration = Duration::from_secs(60 * 60);
const DEFAULT_LOG_FILTER: &str = "info";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| DEFAULT_LOG_FILTER.into()))
        .init();
    let config = Config::parse();

    // Taking the port before touching the folder prevents a second instance
    // from deleting the partial transfers of the first one.
    let listener = TcpListener::bind((config.host, config.port))
        .await
        .with_context(|| format!("could not open port {}; try --port", config.port))?;
    let address = listener.local_addr()?;

    let data_dir = config
        .data_dir()
        .context("no destination folder was found; use --data-dir")?;
    let storage = Storage::open(data_dir.clone())
        .with_context(|| format!("could not prepare the folder {}", data_dir.display()))?;
    let pin = match &config.pin {
        Some(pin) => pin.clone(),
        None => generate_pin().context("could not generate the PIN")?,
    };

    print_instructions(&config, address, &pin, storage.root());

    let policy = FilePolicy {
        max_file_size_bytes: config.max_file_size_bytes(),
        retention_days: config.retention_days(),
    };
    let state = AppState {
        auth: Arc::new(AuthService::new(pin)),
        files: Arc::new(FileService::new(storage, policy)),
    };
    tokio::spawn(delete_expired_periodically(Arc::clone(&state.files)));
    let service = router(state).into_make_service_with_connect_info::<SocketAddr>();

    // SSE connections never end, so shutdown does not wait for them to close.
    // On exit the tasks are dropped and each `Drop` removes its partial file.
    tokio::select! {
        result = async { axum::serve(listener, service).await } => result.context("the server stopped")?,
        result = shutdown_signal() => result.context("could not listen for the shutdown signal")?,
    }
    Ok(())
}

/// The first pass runs immediately, at startup.
async fn delete_expired_periodically(files: Arc<FileService>) {
    let mut interval = tokio::time::interval(CLEANUP_INTERVAL);
    loop {
        interval.tick().await;
        match files.delete_expired().await {
            Ok(0) => {}
            Ok(count) => tracing::info!(count, "deleted expired files"),
            Err(error) => tracing::error!(?error, "could not delete expired files"),
        }
    }
}

#[cfg(unix)]
async fn shutdown_signal() -> io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        result = tokio::signal::ctrl_c() => result,
        _ = terminate.recv() => Ok(()),
    }
}

#[cfg(not(unix))]
async fn shutdown_signal() -> io::Result<()> {
    tokio::signal::ctrl_c().await
}

fn print_instructions(config: &Config, address: SocketAddr, pin: &str, data_dir: &Path) {
    println!("\n  Local File Transfer\n");
    match &config.public_url {
        Some(url) => println!("  On your device:       {url}"),
        None => print_detected_addresses(address),
    }
    println!("  PIN:                  {pin}");
    println!("  Folder:               {}", data_dir.display());
    if let Some(days) = config.retention_days() {
        println!("  Cleanup:              received files are deleted after {days} days");
    }
    if config.public_url.is_none() && net::is_wsl() {
        println!("\n  Running in WSL. If your phone cannot connect, see docs/NETWORK.md");
    }
    println!("\n  Press Ctrl+C to stop\n");
}

fn print_detected_addresses(address: SocketAddr) {
    let port = address.port();
    for ip in reachable_addresses(address.ip()) {
        println!("  On your device:       http://{}", SocketAddr::new(ip, port));
    }
    if address.ip().is_unspecified() {
        println!("  On this computer:     http://localhost:{port}");
    }
}

fn reachable_addresses(bound: IpAddr) -> Vec<IpAddr> {
    if !bound.is_unspecified() {
        return vec![bound];
    }
    net::lan_addresses()
        .inspect_err(|error| tracing::warn!(%error, "could not list network interfaces"))
        .unwrap_or_default()
        .into_iter()
        .map(IpAddr::V4)
        .collect()
}
