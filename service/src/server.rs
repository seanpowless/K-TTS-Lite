use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::tts::TTSEngine;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub tts_engine: Arc<TTSEngine>,
    pub start_time: Instant,
}

#[derive(Debug, Deserialize)]
pub struct SpeakRequest {
    pub text: String,
    #[serde(default = "default_speed")]
    pub speed: f32,
    pub output_file: Option<String>,
}

fn default_speed() -> f32 {
    1.0
}

#[derive(Debug, Deserialize)]
pub struct SpeakFileRequest {
    pub text: String,
    pub output_path: String,
    #[serde(default = "default_speed")]
    pub speed: f32,
}

#[derive(Debug, Serialize)]
pub struct SpeakResponse {
    pub status: String,
    pub duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_file: Option<String>,
    pub voice: String,
    pub powered_by: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub status: String,
    pub error: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
    pub voice_loaded: bool,
    pub voice_name: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub tier: String,
    pub powered_by: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub healthy: bool,
}

#[derive(Debug, Serialize)]
pub struct InfoResponse {
    pub service: String,
    pub version: String,
    pub voice: String,
    pub tier: String,
    pub description: String,
    pub learn_more: String,
    pub upgrade_info: UpgradeInfo,
}

#[derive(Debug, Serialize)]
pub struct UpgradeInfo {
    pub standard: String,
    pub plus: String,
    pub pro: String,
}

pub async fn run_server(config: Config) -> anyhow::Result<()> {
    let tts_engine = Arc::new(TTSEngine::new(&config)?);

    let state = AppState {
        config: config.clone(),
        tts_engine,
        start_time: Instant::now(),
    };

    let app = Router::new()
        .route("/speak", post(handle_speak))
        .route("/speak_file", post(handle_speak_file))
        .route("/status", get(handle_status))
        .route("/health", get(handle_health))
        .route("/info", get(handle_info))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = format!("{}:{}", config.service.host, config.service.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Kemosabe TTS Lite listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

async fn handle_speak(
    State(state): State<AppState>,
    Json(req): Json<SpeakRequest>,
) -> Result<Json<SpeakResponse>, (StatusCode, Json<ErrorResponse>)> {
    let start = Instant::now();

    // Validate text length
    if req.text.len() > state.config.limits.max_text_length {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!(
                    "Text too long (max {} characters)",
                    state.config.limits.max_text_length
                ),
                code: "TEXT_TOO_LONG".to_string(),
            }),
        ));
    }

    // Validate speed
    if req.speed < state.config.voice.speed_min || req.speed > state.config.voice.speed_max {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!(
                    "Speed must be between {} and {}",
                    state.config.voice.speed_min, state.config.voice.speed_max
                ),
                code: "INVALID_SPEED".to_string(),
            }),
        ));
    }

    // Synthesize speech
    match state.tts_engine.synthesize(&req.text, req.speed).await {
        Ok(audio_data) => {
            // If output_file is specified, save to file
            if let Some(output_path) = req.output_file {
                if let Err(e) = crate::audio::save_wav(&audio_data, &output_path, state.config.audio.sample_rate) {
                    return Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ErrorResponse {
                            status: "error".to_string(),
                            error: format!("Failed to save audio file: {}", e),
                            code: "FILE_SAVE_ERROR".to_string(),
                        }),
                    ));
                }

                Ok(Json(SpeakResponse {
                    status: "success".to_string(),
                    duration_ms: start.elapsed().as_millis() as u64,
                    audio_file: Some(output_path),
                    voice: state.config.voice.name.clone(),
                    powered_by: state.config.branding.powered_by.clone(),
                }))
            } else {
                // Play audio
                if let Err(e) = crate::audio::play_audio(&audio_data, state.config.audio.sample_rate) {
                    return Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ErrorResponse {
                            status: "error".to_string(),
                            error: format!("Failed to play audio: {}", e),
                            code: "PLAYBACK_ERROR".to_string(),
                        }),
                    ));
                }

                Ok(Json(SpeakResponse {
                    status: "success".to_string(),
                    duration_ms: start.elapsed().as_millis() as u64,
                    audio_file: None,
                    voice: state.config.voice.name.clone(),
                    powered_by: state.config.branding.powered_by.clone(),
                }))
            }
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!("Synthesis failed: {}", e),
                code: "SYNTHESIS_ERROR".to_string(),
            }),
        )),
    }
}

async fn handle_speak_file(
    State(state): State<AppState>,
    Json(req): Json<SpeakFileRequest>,
) -> Result<Json<SpeakResponse>, (StatusCode, Json<ErrorResponse>)> {
    let start = Instant::now();

    // Validate text length
    if req.text.len() > state.config.limits.max_text_length {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!(
                    "Text too long (max {} characters)",
                    state.config.limits.max_text_length
                ),
                code: "TEXT_TOO_LONG".to_string(),
            }),
        ));
    }

    // Synthesize and save
    match state.tts_engine.synthesize(&req.text, req.speed).await {
        Ok(audio_data) => {
            if let Err(e) = crate::audio::save_wav(&audio_data, &req.output_path, state.config.audio.sample_rate) {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse {
                        status: "error".to_string(),
                        error: format!("Failed to save audio file: {}", e),
                        code: "FILE_SAVE_ERROR".to_string(),
                    }),
                ));
            }

            Ok(Json(SpeakResponse {
                status: "success".to_string(),
                duration_ms: start.elapsed().as_millis() as u64,
                audio_file: Some(req.output_path),
                voice: state.config.voice.name.clone(),
                powered_by: state.config.branding.powered_by.clone(),
            }))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!("Synthesis failed: {}", e),
                code: "SYNTHESIS_ERROR".to_string(),
            }),
        )),
    }
}

async fn handle_status(State(state): State<AppState>) -> Json<StatusResponse> {
    Json(StatusResponse {
        status: "ready".to_string(),
        voice_loaded: state.tts_engine.is_loaded(),
        voice_name: state.config.voice.name.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: state.start_time.elapsed().as_secs(),
        tier: "lite".to_string(),
        powered_by: state.config.branding.powered_by.clone(),
    })
}

async fn handle_health() -> Json<HealthResponse> {
    Json(HealthResponse { healthy: true })
}

async fn handle_info(State(state): State<AppState>) -> Json<InfoResponse> {
    Json(InfoResponse {
        service: "Kemosabe TTS Lite".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        voice: state.config.voice.name.clone(),
        tier: "free".to_string(),
        description: "Simple, fast, reliable text-to-speech powered by Kemosabe technology".to_string(),
        learn_more: state.config.branding.learn_more_url.clone(),
        upgrade_info: UpgradeInfo {
            standard: "1 voice identity, philosophy toggle".to_string(),
            plus: "2 voice identities".to_string(),
            pro: "6 voice identities, full Council of Models".to_string(),
        },
    })
}
