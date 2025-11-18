use anyhow::{Result, Context};
use hound;
use std::path::Path;

/// Play audio samples using the default audio device
/// For Windows, this would use DirectSound or WASAPI
/// For now, we'll use a simple implementation that saves to temp and plays
pub fn play_audio(samples: &[f32], sample_rate: u32) -> Result<()> {
    // For a production Windows service, you'd use DirectSound or WASAPI
    // For simplicity in this implementation, we save to a temp file and play it

    #[cfg(windows)]
    {
        let temp_path = std::env::temp_dir().join("kemosabe_tts_temp.wav");
        save_wav(samples, temp_path.to_str().unwrap(), sample_rate)?;

        // Use Windows Media Player or similar to play
        std::process::Command::new("cmd")
            .args(&["/C", "start", "/min", "", temp_path.to_str().unwrap()])
            .spawn()
            .context("Failed to play audio")?;
    }

    #[cfg(not(windows))]
    {
        tracing::warn!("Audio playback not supported on this platform");
    }

    Ok(())
}

/// Save audio samples to a WAV file
pub fn save_wav(samples: &[f32], output_path: &str, sample_rate: u32) -> Result<()> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(output_path, spec)
        .context("Failed to create WAV file")?;

    for &sample in samples {
        // Convert f32 [-1.0, 1.0] to i16
        let amplitude = i16::MAX as f32;
        let sample_i16 = (sample * amplitude) as i16;
        writer.write_sample(sample_i16)
            .context("Failed to write sample")?;
    }

    writer.finalize()
        .context("Failed to finalize WAV file")?;

    Ok(())
}

/// Convert i16 samples to f32 samples
pub fn i16_to_f32(samples: &[i16]) -> Vec<f32> {
    samples.iter()
        .map(|&s| s as f32 / i16::MAX as f32)
        .collect()
}

/// Convert f32 samples to i16 samples
pub fn f32_to_i16(samples: &[f32]) -> Vec<i16> {
    samples.iter()
        .map(|&s| (s * i16::MAX as f32) as i16)
        .collect()
}
