use std::env;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use arke_api::create_app;
use arke_api::serve::{Limits, serve};
use tokio::net::TcpListener;
use tokio::signal;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

#[tokio::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();

    let host = setting("HOST", IpAddr::V4(Ipv4Addr::LOCALHOST))?;
    let port = setting("PORT", 3000)?;
    let listener = TcpListener::bind(SocketAddr::new(host, port)).await?;
    tracing::info!(address = %listener.local_addr()?, "api.server.started");
    serve(listener, create_app(), Limits::default(), stopped()).await
}

fn setting<T: std::str::FromStr>(name: &str, default: T) -> io::Result<T> {
    match env::var(name) {
        Ok(value) => value.parse().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{name} is not valid: {value}"),
            )
        }),
        Err(_) => Ok(default),
    }
}

async fn stopped() {
    #[cfg(unix)]
    {
        use signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = terminate.recv() => {}
                    _ = signal::ctrl_c() => {}
                }
            }
            Err(_) => {
                let _ = signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    let _ = signal::ctrl_c().await;
}
