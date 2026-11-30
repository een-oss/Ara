//! Speech input: turning recorded audio into text the user reads before sending.
//!
//! The engine itself is not in this crate yet (whisper.cpp needs a C++ build and
//! is a separate, feature-flagged piece). What lives here is the part that must
//! never depend on the engine: the contract a transcriber has to meet, the rule
//! that a transcript lands in the chat input for review and is never sent by
//! itself, and the tidying applied to what the engine returns.

use ara_core_api::AraResult;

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
