mod config;
mod server;
mod service;
mod tts;
mod audio;

use anyhow::Result;
use std::env;

#[cfg(windows)]
fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "install" => {
                service::install_service()?;
                println!("Service installed successfully");
                Ok(())
            }
            "uninstall" => {
                service::uninstall_service()?;
                println!("Service uninstalled successfully");
                Ok(())
            }
            "run" => {
                // Run in console mode for testing
                run_console_mode()
            }
            _ => {
                println!("Usage: kemosabe-tts-lite [install|uninstall|run]");
                println!("  install   - Install Windows service");
                println!("  uninstall - Uninstall Windows service");
                println!("  run       - Run in console mode (for testing)");
                Ok(())
            }
        }
    } else {
        // Run as Windows service
        service::run_service()
    }
}

#[cfg(not(windows))]
fn main() -> Result<()> {
    eprintln!("This service is designed to run on Windows only");
    std::process::exit(1);
}

fn run_console_mode() -> Result<()> {
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kemosabe_tts_lite_service=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        tracing::info!("Starting Kemosabe TTS Lite in console mode");

        let config = config::Config::load()?;
        tracing::info!("Configuration loaded: {:?}", config);

        server::run_server(config).await
    })
}
