//! Speech input: turning recorded audio into text the user reads before sending.
//!
//! The engine itself is not in this crate yet (whisper.cpp needs a C++ build and
//! is a separate, feature-flagged piece). What lives here is the part that must
//! never depend on the engine: the contract a transcriber has to meet, the rule
//! that a transcript lands in the chat input for review and is never sent by
//! itself, and the tidying applied to what the engine returns.

use ara_core_api::{AraError, AraResult};

/// Something that turns recorded audio into text.
pub trait Transcriber: Send + Sync {
    /// `wav` is a 16 kHz mono PCM WAV, the format whisper.cpp wants.
    /// `language` is a tag such as `"ar"`, `"en"` or `"auto"`.
    fn transcribe(&self, wav: &[u8], language: &str) -> AraResult<String>;
}

/// A transcriber that returns a fixed line.
///
/// Tests use it, and so does a build without the engine: it lets the review
/// path be exercised without pretending a real recording was understood.
pub struct StubTranscriber {
    pub text: String,
}

impl Transcriber for StubTranscriber {
    fn transcribe(&self, _wav: &[u8], _language: &str) -> AraResult<String> {
        Ok(self.text.clone())
    }
}

/// Whether this build has a speech engine compiled in.
pub fn engine_available() -> bool {
    cfg!(feature = "whisper")
}

/// Tidy what an engine returned: trim the ends and collapse runs of whitespace
/// (engines like to emit double spaces and a leading space).
pub fn clean_transcript(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Put a transcript into the chat input for review.
///
/// Text already in the box is kept and the transcript is appended after a
/// space, so a user who typed half a sentence does not lose it. An empty
/// transcript leaves the box alone. Nothing here sends: the user presses Send.
pub fn insert_transcript(existing: &str, transcript: &str) -> String {
    let said = clean_transcript(transcript);
    if said.is_empty() {
        return existing.to_string();
    }
    let typed = existing.trim_end();
    if typed.is_empty() {
        said
    } else {
        format!("{typed} {said}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transcript_lands_in_an_empty_box() {
        assert_eq!(insert_transcript("", "open the settings"), "open the settings");
    }

    #[test]
    fn typed_text_is_kept_before_the_transcript() {
        assert_eq!(
            insert_transcript("please", "open the settings"),
            "please open the settings"
        );
    }

    #[test]
    fn an_empty_transcript_changes_nothing() {
        assert_eq!(insert_transcript("please", "   "), "please");
        assert_eq!(insert_transcript("", ""), "");
    }

    #[test]
    fn the_engine_output_is_tidied() {
        assert_eq!(clean_transcript("  hello   there \n"), "hello there");
    }

    #[test]
    fn the_stub_returns_its_line_and_nothing_is_sent() {
        let stub = StubTranscriber { text: "  what time is it ".into() };
        let heard = stub.transcribe(&[], "en").expect("stub always answers");
        assert_eq!(insert_transcript("", &heard), "what time is it");
    }
}

/// Read a 16-bit PCM WAV into mono samples at 16 kHz.
///
/// The recorder produces this format, so anything else is refused rather than
/// quietly mis-transcribed: the engine assumes 16 kHz mono, and feeding it a
/// 44.1 kHz stereo file would produce nonsense.
pub fn wav_to_mono_f32(wav: &[u8]) -> AraResult<Vec<f32>> {
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return Err(AraError::InvalidInput("not a WAV file".into()));
    }
    let mut pos = 12usize;
    let mut channels = 0u16;
    let mut rate = 0u32;
    let mut bits = 0u16;
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= wav.len() {
        let id = &wav[pos..pos + 4];
        let size = u32::from_le_bytes([wav[pos + 4], wav[pos + 5], wav[pos + 6], wav[pos + 7]]) as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(wav.len());
        let body = &wav[start..end];
        if id == b"fmt " && body.len() >= 16 {
            channels = u16::from_le_bytes([body[2], body[3]]);
            rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            bits = u16::from_le_bytes([body[14], body[15]]);
        } else if id == b"data" {
            data = Some(body);
        }
        pos = start + size + (size & 1);
    }
    let data = data.ok_or_else(|| AraError::InvalidInput("the WAV file has no audio".into()))?;
    if channels == 0 {
        return Err(AraError::InvalidInput("the WAV file has no channel count".into()));
    }
    if bits != 16 {
        return Err(AraError::InvalidInput("the recording must be 16-bit".into()));
    }
    if rate != 16_000 {
        return Err(AraError::InvalidInput("the recording must be 16 kHz".into()));
    }
    let frame = 2 * channels as usize;
    let mut out = Vec::with_capacity(data.len() / frame);
    for chunk in data.chunks_exact(frame) {
        let mut sum = 0f32;
        for c in 0..channels as usize {
            let i = c * 2;
            let sample = i16::from_le_bytes([chunk[i], chunk[i + 1]]);
            sum += sample as f32 / 32_768.0;
        }
        out.push(sum / channels as f32);
    }
    Ok(out)
}

#[cfg(test)]
mod wav_tests {
    use super::*;

    /// A minimal 16-bit PCM WAV around the given samples.
    fn wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * 2 * channels as u32).to_le_bytes());
        out.extend_from_slice(&(2 * channels).to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn mono_samples_come_back_as_floats() {
        let pcm = wav_to_mono_f32(&wav(16_000, 1, &[0, 16_384, -16_384])).expect("readable");
        assert_eq!(pcm.len(), 3);
        assert!((pcm[0]).abs() < 1e-6);
        assert!((pcm[1] - 0.5).abs() < 1e-3);
        assert!((pcm[2] + 0.5).abs() < 1e-3);
    }

    #[test]
    fn stereo_is_mixed_to_one_channel() {
        let pcm = wav_to_mono_f32(&wav(16_000, 2, &[16_384, 0, 0, 16_384])).expect("readable");
        assert_eq!(pcm.len(), 2);
        assert!((pcm[0] - 0.25).abs() < 1e-3);
        assert!((pcm[1] - 0.25).abs() < 1e-3);
    }

    #[test]
    fn the_wrong_rate_is_refused() {
        let err = wav_to_mono_f32(&wav(44_100, 1, &[0, 1, 2]));
        assert!(matches!(err, Err(AraError::InvalidInput(_))));
    }

    #[test]
    fn something_that_is_not_a_wav_is_refused() {
        assert!(wav_to_mono_f32(b"hello").is_err());
    }
}

/// Longest recording kept: five minutes. At 16 kHz mono that is about 19 MB of
/// samples, which is a recording nobody wants to review anyway and small enough
/// that a forgotten recording cannot grow without limit.
pub const MAX_RECORDING_SECONDS: u32 = 300;

/// How many samples a recording at `rate` may hold before it stops growing.
pub fn max_samples(rate: u32) -> usize {
    MAX_RECORDING_SECONDS as usize * rate as usize
}

/// Whether a recording at `rate` has reached the cap and must stop growing.
pub fn is_full(len: usize, rate: u32) -> bool {
    len >= max_samples(rate)
}

/// Wrap mono samples at 16 kHz in a 16-bit PCM WAV, the format the engine reads.
///
/// Samples are clamped to [-1, 1] before conversion, so a loud recording clips
/// instead of wrapping around into noise.
pub fn wav_from_mono_16k(samples: &[f32]) -> AraResult<Vec<u8>> {
    const RATE: u32 = 16_000;
    const CHANNELS: u16 = 1;
    const BITS: u16 = 16;
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&CHANNELS.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2 * CHANNELS as u32).to_le_bytes());
    out.extend_from_slice(&(2 * CHANNELS).to_le_bytes());
    out.extend_from_slice(&BITS.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let v = (clamped * 32_767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    Ok(out)
}

#[cfg(test)]
mod wav_round_trip_tests {
    use super::*;

    #[test]
    fn a_recording_survives_the_round_trip() {
        let samples = vec![0.0f32, 0.5, -0.5, 1.0];
        let wav = wav_from_mono_16k(&samples).expect("wav");
        let back = wav_to_mono_f32(&wav).expect("readable");
        assert_eq!(back.len(), samples.len());
        for (a, b) in samples.iter().zip(back.iter()) {
            assert!((a - b).abs() < 1e-3, "{a} vs {b}");
        }
    }

    #[test]
    fn a_recording_stops_growing_at_five_minutes() {
        assert_eq!(max_samples(16_000), 4_800_000);
        assert!(!is_full(4_799_999, 16_000));
        assert!(is_full(4_800_000, 16_000));
        assert!(is_full(4_800_001, 16_000));
    }

    #[test]
    fn the_cap_follows_the_device_rate() {
        // A 48 kHz device fills up three times as fast in the same wall time.
        assert_eq!(max_samples(48_000), 14_400_000);
        assert!(is_full(14_400_000, 48_000));
        assert!(!is_full(14_400_000, 96_000));
    }

    #[test]
    fn a_loud_sample_clips_instead_of_wrapping() {
        let wav = wav_from_mono_16k(&[2.0, -2.0]).expect("wav");
        let back = wav_to_mono_f32(&wav).expect("readable");
        assert!(back[0] > 0.99 && back[1] < -0.99);
    }
}
