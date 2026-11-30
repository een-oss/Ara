//! Microphone capture for speech input.
//!
//! The microphone is opened only when the app asks for it, which happens only
//! after the user taps the record button, and it is closed as soon as recording
//! stops. Recordings stay in memory as 16 kHz mono samples: they are handed to
//! the engine and dropped, never written to disk.

use ara_core_api::{AraError, AraResult};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// 16 kHz mono, the rate whisper.cpp wants.
pub const SAMPLE_RATE: u32 = 16_000;

/// A recording in progress. Dropping it stops the microphone.
pub struct Recording {
    stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    /// The device's own rate, kept so finish() can resample to 16 kHz.
    source_rate: u32,
    /// Set when the five-minute cap stopped the recording early, so the app can
    /// say so instead of quietly dropping the end of what was said.
    capped: Arc<AtomicBool>,
}

impl Recording {
    /// Open the default microphone and start recording.
    pub fn start() -> AraResult<Self> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| AraError::Unsupported("no microphone is available".into()))?;
        let config = device
            .default_input_config()
            .map_err(|e| AraError::Internal(format!("microphone settings could not be read: {e}")))?;
        let channels = config.channels() as usize;
        let source_rate = config.sample_rate().0;
        let samples: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
        let capped = Arc::new(AtomicBool::new(false));
        let sink = Arc::clone(&samples);
        let hit_cap = Arc::clone(&capped);
        let limit = crate::input::max_samples(source_rate);
        let stream = device
            .build_input_stream(
                &config.config(),
                move |data: &[f32], _| {
                    if let Ok(mut sink) = sink.lock() {
                        if sink.len() >= limit {
                            // Five minutes is the cap: keep what was said first
                            // and let the app say the recording stopped there.
                            hit_cap.store(true, Ordering::Relaxed);
                            return;
                        }
                        // Mix to mono; the engine only takes one channel.
                        for frame in data.chunks(channels) {
                            let sum: f32 = frame.iter().copied().sum();
                            sink.push(sum / channels as f32);
                        }
                    }
                },
                |_e| {},
                None,
            )
            .map_err(|e| AraError::Internal(format!("microphone could not start: {e}")))?;
        stream
            .play()
            .map_err(|e| AraError::Internal(format!("microphone could not start: {e}")))?;
        Ok(Self { stream, samples, source_rate, capped })
    }

    /// Stop recording and take the samples, resampled to 16 kHz mono.
    pub fn finish(self) -> Vec<f32> {
        drop(self.stream);
        let raw = self.samples.lock().map(|s| s.clone()).unwrap_or_default();
        let mut out = resample_linear(&raw, self.source_rate, SAMPLE_RATE);
        out.truncate(crate::input::max_samples(SAMPLE_RATE));
        out
    }

    /// Whether the five-minute cap ended the recording before the user did.
    pub fn was_capped(&self) -> bool {
        self.capped.load(Ordering::Relaxed)
    }
}

/// Linear resampling to the engine's rate. Good enough for speech at these
/// rates; whisper.cpp tolerates the small artefacts.
pub fn resample_linear(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || input.is_empty() {
        return input.to_vec();
    }
    let ratio = from as f64 / to as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let a = input[idx.min(input.len() - 1)];
        let b = input[(idx + 1).min(input.len() - 1)];
        out.push(a + (b - a) * frac);
    }
    out
}
