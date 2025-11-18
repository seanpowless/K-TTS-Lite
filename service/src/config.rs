use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::{Result, Context};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub service: ServiceConfig,
    pub voice: VoiceConfig,
    pub limits: LimitsConfig,
    pub audio: AudioConfig,
    pub logging: LoggingConfig,
    pub branding: BrandingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub host: String,
    pub port: u16,
    pub auto_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    pub model: PathBuf,
    pub name: String,
    pub speed_default: f32,
    pub speed_min: f32,
    pub speed_max: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitsConfig {
    pub max_text_length: usize,
    pub max_concurrent_requests: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub output_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub log_file: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandingConfig {
    pub powered_by: String,
    pub learn_more_url: String,
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_paths = vec![
            PathBuf::from(r"C:\ProgramData\KemosabeTTSLite\config.json"),
            PathBuf::from("./config.json"),
            PathBuf::from("./service/config.json"),
        ];

        for path in config_paths {
            if path.exists() {
                let contents = fs::read_to_string(&path)
                    .with_context(|| format!("Failed to read config file: {:?}", path))?;
                let config: Config = serde_json::from_str(&contents)
                    .with_context(|| format!("Failed to parse config file: {:?}", path))?;
                return Ok(config);
            }
        }

        // Return default config if no file found
        Ok(Self::default())
    }

    pub fn default() -> Self {
        Config {
            service: ServiceConfig {
                host: "127.0.0.1".to_string(),
                port: 9877,
                auto_start: true,
            },
            voice: VoiceConfig {
                model: PathBuf::from(r"C:\ProgramData\KemosabeTTSLite\models\melo-en-us-neutral"),
                name: "neutral".to_string(),
                speed_default: 1.0,
                speed_min: 0.5,
                speed_max: 2.0,
            },
            limits: LimitsConfig {
                max_text_length: 5000,
                max_concurrent_requests: 4,
            },
            audio: AudioConfig {
                sample_rate: 16000,
                output_device: "default".to_string(),
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                log_file: PathBuf::from(r"C:\ProgramData\KemosabeTTSLite\logs\tts-lite.log"),
            },
            branding: BrandingConfig {
                powered_by: "Kemosabe Technology".to_string(),
                learn_more_url: "https://sovereignmemory.ai".to_string(),
            },
        }
    }

    pub fn save(&self, path: &PathBuf) -> Result<()> {
        let contents = serde_json::to_string_pretty(self)?;
        fs::write(path, contents)?;
        Ok(())
    }
}
