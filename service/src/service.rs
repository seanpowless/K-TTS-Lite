#[cfg(windows)]
use anyhow::Result;
#[cfg(windows)]
use std::ffi::OsString;
#[cfg(windows)]
use std::time::Duration;
#[cfg(windows)]
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

#[cfg(windows)]
use crate::config::Config;
#[cfg(windows)]
use crate::server;

const SERVICE_NAME: &str = "KemosabeTTSLite";
const SERVICE_DISPLAY_NAME: &str = "Kemosabe TTS Lite Service";
const SERVICE_DESCRIPTION: &str = "Simple text-to-speech service powered by Kemosabe technology";

#[cfg(windows)]
define_windows_service!(ffi_service_main, service_main);

#[cfg(windows)]
pub fn run_service() -> Result<()> {
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
    Ok(())
}

#[cfg(windows)]
fn service_main(_arguments: Vec<OsString>) {
    if let Err(e) = run_service_impl() {
        tracing::error!("Service error: {}", e);
    }
}

#[cfg(windows)]
fn run_service_impl() -> Result<()> {
    use std::sync::mpsc;

    let (shutdown_tx, shutdown_rx) = mpsc::channel();

    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            ServiceControl::Stop | ServiceControl::Shutdown => {
                shutdown_tx.send(()).unwrap();
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    // Initialize logging
    init_service_logging()?;

    tracing::info!("Kemosabe TTS Lite service starting");

    // Load configuration
    let config = Config::load()?;

    // Create Tokio runtime
    let runtime = tokio::runtime::Runtime::new()?;

    // Run the server
    runtime.block_on(async {
        let server_handle = tokio::spawn(async move {
            if let Err(e) = server::run_server(config).await {
                tracing::error!("Server error: {}", e);
            }
        });

        // Wait for shutdown signal
        loop {
            if shutdown_rx.try_recv().is_ok() {
                tracing::info!("Shutdown signal received");
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        server_handle.abort();
    });

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    tracing::info!("Service stopped");

    Ok(())
}

#[cfg(windows)]
fn init_service_logging() -> Result<()> {
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
    use std::fs;

    // Ensure log directory exists
    let log_dir = std::path::Path::new(r"C:\ProgramData\KemosabeTTSLite\logs");
    if !log_dir.exists() {
        fs::create_dir_all(log_dir)?;
    }

    let log_file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(r"C:\ProgramData\KemosabeTTSLite\logs\tts-lite.log")?;

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kemosabe_tts_lite_service=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(std::sync::Arc::new(log_file)))
        .init();

    Ok(())
}

#[cfg(windows)]
pub fn install_service() -> Result<()> {
    use std::process::Command;
    use std::env;

    let exe_path = env::current_exe()?;
    let exe_path_str = exe_path.to_str().unwrap();

    let output = Command::new("sc.exe")
        .args(&[
            "create",
            SERVICE_NAME,
            &format!("binPath= \"{}\"", exe_path_str),
            "start= auto",
            &format!("DisplayName= {}", SERVICE_DISPLAY_NAME),
        ])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to install service: {}", stderr);
    }

    // Set description
    Command::new("sc.exe")
        .args(&["description", SERVICE_NAME, SERVICE_DESCRIPTION])
        .output()?;

    println!("Service installed successfully");
    println!("To start the service, run: sc.exe start {}", SERVICE_NAME);

    Ok(())
}

#[cfg(windows)]
pub fn uninstall_service() -> Result<()> {
    use std::process::Command;

    // Stop the service first
    Command::new("sc.exe")
        .args(&["stop", SERVICE_NAME])
        .output()?;

    // Delete the service
    let output = Command::new("sc.exe")
        .args(&["delete", SERVICE_NAME])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to uninstall service: {}", stderr);
    }

    println!("Service uninstalled successfully");

    Ok(())
}

#[cfg(not(windows))]
pub fn run_service() -> Result<()> {
    anyhow::bail!("Windows service not supported on this platform");
}

#[cfg(not(windows))]
pub fn install_service() -> Result<()> {
    anyhow::bail!("Windows service not supported on this platform");
}

#[cfg(not(windows))]
pub fn uninstall_service() -> Result<()> {
    anyhow::bail!("Windows service not supported on this platform");
}
