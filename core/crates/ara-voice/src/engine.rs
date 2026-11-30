//! Speech input through whisper.cpp, the engine the phone uses.
//!
//! Off by default: the `whisper` feature is not in the shipped build until CI
//! has compiled it and it has run on Windows hardware. Everything the engine
//! needs from the app (the pack catalog, the transcript rule) lives outside
//! this module and is tested without it.

use std::path::Path;

use ara_core_api::{AraError, AraResult};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use crate::input::{clean_transcript, wav_to_mono_f32, Transcriber};

/// A transcriber backed by a whisper.cpp model pack on disk.
pub struct WhisperTranscriber {
    ctx: WhisperContext,
}

impl WhisperTranscriber {
    /// Load an installed pack. Nothing is downloaded here: the file is the one
    /// the user installed from the pack screen.
    pub fn load(model: &Path) -> AraResult<Self> {
        let ctx = WhisperContext::new_with_params(model, WhisperContextParameters::default())
            .map_err(|e| AraError::Internal(format!("speech model could not be loaded: {e}")))?;
        Ok(Self { ctx })
    }
}

impl Transcriber for WhisperTranscriber {
    fn transcribe(&self, wav: &[u8], language: &str) -> AraResult<String> {
        let pcm = wav_to_mono_f32(wav)?;
        if pcm.is_empty() {
            return Err(AraError::InvalidInput("the recording is empty".into()));
        }
        let mut state = self
            .ctx
            .create_state()
            .map_err(|e| AraError::Internal(format!("speech engine could not start: {e}")))?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        // "auto" lets the engine detect the language; anything else is a hint.
        params.set_language(if language == "auto" { None } else { Some(language) });
        params.set_translate(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_special(false);
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().min(8) as i32)
            .unwrap_or(2);
        params.set_n_threads(threads);
        state
            .full(params, &pcm)
            .map_err(|e| AraError::Internal(format!("speech engine failed: {e}")))?;
        let mut heard = String::new();
        for i in 0..state.full_n_segments() {
            if let Some(segment) = state.get_segment(i) {
                if let Ok(text) = segment.to_str() {
                    heard.push_str(text);
                }
            }
        }
        Ok(clean_transcript(&heard))
    }
}
