use anyhow::{Result, Context};
use std::process::{Command, Stdio};
use std::path::PathBuf;
use parking_lot::Mutex;
use std::sync::Arc;

use crate::config::Config;

pub struct TTSEngine {
    python_path: PathBuf,
    script_path: PathBuf,
    config: Config,
    loaded: Arc<Mutex<bool>>,
}

impl TTSEngine {
    pub fn new(config: &Config) -> Result<Self> {
        let python_path = find_python()?;
        let script_path = PathBuf::from("python/melo_lite.py");

        let engine = TTSEngine {
            python_path,
            script_path,
            config: config.clone(),
            loaded: Arc::new(Mutex::new(false)),
        };

        // Test the Python script
        engine.test_connection()?;

        *engine.loaded.lock() = true;

        Ok(engine)
    }

    pub fn is_loaded(&self) -> bool {
        *self.loaded.lock()
    }

    fn test_connection(&self) -> Result<()> {
        let output = Command::new(&self.python_path)
            .arg(&self.script_path)
            .arg("--test")
            .output()
            .context("Failed to execute Python TTS script")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Python TTS script test failed: {}", stderr);
        }

        Ok(())
    }

    pub async fn synthesize(&self, text: &str, speed: f32) -> Result<Vec<f32>> {
        let text = text.to_string();
        let python_path = self.python_path.clone();
        let script_path = self.script_path.clone();

        // Run in blocking task to avoid blocking the async runtime
        tokio::task::spawn_blocking(move || {
            let output = Command::new(&python_path)
                .arg(&script_path)
                .arg("--text")
                .arg(&text)
                .arg("--speed")
                .arg(speed.to_string())
                .arg("--output-format")
                .arg("raw")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .context("Failed to execute Python TTS script")?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                anyhow::bail!("TTS synthesis failed: {}", stderr);
            }

            // Parse the raw audio data from stdout
            // Expected format: binary float32 samples
            let audio_bytes = output.stdout;
            let audio_samples = bytes_to_f32_samples(&audio_bytes)?;

            Ok(audio_samples)
        })
        .await?
    }

    pub async fn synthesize_to_file(&self, text: &str, speed: f32, output_path: &str) -> Result<()> {
        let text = text.to_string();
        let output_path = output_path.to_string();
        let python_path = self.python_path.clone();
        let script_path = self.script_path.clone();

        tokio::task::spawn_blocking(move || {
            let output = Command::new(&python_path)
                .arg(&script_path)
                .arg("--text")
                .arg(&text)
                .arg("--speed")
                .arg(speed.to_string())
                .arg("--output")
                .arg(&output_path)
                .stderr(Stdio::piped())
                .output()
                .context("Failed to execute Python TTS script")?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                anyhow::bail!("TTS synthesis failed: {}", stderr);
            }

            Ok(())
        })
        .await?
    }
}

fn find_python() -> Result<PathBuf> {
    // Try common Python locations
    let candidates = vec![
        PathBuf::from(r"C:\Program Files\KemosabeTTSLite\python\python.exe"),
        PathBuf::from(r"C:\Python311\python.exe"),
        PathBuf::from(r"C:\Python310\python.exe"),
        PathBuf::from("python"),
    ];

    for candidate in candidates {
        if candidate.exists() || candidate == PathBuf::from("python") {
            // Test if it works
            if let Ok(output) = Command::new(&candidate).arg("--version").output() {
                if output.status.success() {
                    return Ok(candidate);
                }
            }
        }
    }

    anyhow::bail!("Python not found. Please install Python 3.10 or later.")
}

fn bytes_to_f32_samples(bytes: &[u8]) -> Result<Vec<f32>> {
    if bytes.len() % 4 != 0 {
        anyhow::bail!("Invalid audio data length");
    }

    let mut samples = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        samples.push(sample);
    }

    Ok(samples)
}
