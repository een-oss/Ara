//! The record button's rules, kept apart from the microphone and the engine.
//!
//! Two things must hold whatever the platform does: the microphone opens only
//! because the user tapped the button, and what the engine hears is placed in
//! the chat input for review, never sent. The first rule is a small state
//! machine, so it can be tested without a microphone; the second is
//! `ara_voice::input::insert_transcript`, tested there.

/// Whether the microphone is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Recording,
}

/// Why nothing can be recorded, when nothing can.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// No engine in this build, or no microphone backend on this system.
    Engine,
    /// No pack installed: the engine would have no model to read.
    Pack,
}

/// What the app should do after a tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Open the microphone and start recording.
    StartRecording,
    /// Close the microphone and transcribe what was captured.
    StopAndTranscribe,
    /// Nothing to record with: say why instead of pretending.
    Unavailable(Missing),
}

/// The one way the microphone ever opens: a tap, with an engine and a model.
pub fn on_tap(state: State, engine_available: bool, pack_installed: bool) -> (State, Action) {
    if !engine_available {
        return (State::Idle, Action::Unavailable(Missing::Engine));
    }
    if !pack_installed {
        // Only refuse to start. A recording already running still stops, so a
        // pack removed mid-recording cannot leave the microphone open.
        return match state {
            State::Idle => (State::Idle, Action::Unavailable(Missing::Pack)),
            State::Recording => (State::Idle, Action::StopAndTranscribe),
        };
    }
    match state {
        State::Idle => (State::Recording, Action::StartRecording),
        State::Recording => (State::Idle, Action::StopAndTranscribe),
    }
}

/// The language tag to hand the engine: the app's own language when whisper
/// knows it, otherwise `auto` so it detects the language itself.
///
/// The phone does the same: its voice-language preference defaults to `auto`
/// and falls back to the UI language.
pub fn engine_language(ui_tag: &str) -> String {
    const WHISPER: &[&str] = &[
        "ar", "bn", "de", "el", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "ms", "nl",
        "pl", "pt", "ru", "sw", "tr", "uk", "ur", "vi", "zh",
    ];
    if WHISPER.contains(&ui_tag) {
        ui_tag.to_string()
    } else {
        "auto".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_tap_opens_the_microphone() {
        assert_eq!(
            on_tap(State::Idle, true, true),
            (State::Recording, Action::StartRecording)
        );
    }

    #[test]
    fn the_second_tap_closes_it_and_transcribes() {
        assert_eq!(
            on_tap(State::Recording, true, true),
            (State::Idle, Action::StopAndTranscribe)
        );
    }

    #[test]
    fn without_an_engine_nothing_opens() {
        assert_eq!(
            on_tap(State::Idle, false, true),
            (State::Idle, Action::Unavailable(Missing::Engine))
        );
        assert_eq!(
            on_tap(State::Recording, false, true),
            (State::Idle, Action::Unavailable(Missing::Engine))
        );
    }

    #[test]
    fn without_a_pack_nothing_opens() {
        assert_eq!(
            on_tap(State::Idle, true, false),
            (State::Idle, Action::Unavailable(Missing::Pack))
        );
    }

    #[test]
    fn a_running_recording_still_stops_when_the_pack_is_gone() {
        assert_eq!(
            on_tap(State::Recording, true, false),
            (State::Idle, Action::StopAndTranscribe)
        );
    }

    #[test]
    fn the_engine_gets_the_app_language_when_it_knows_it() {
        assert_eq!(engine_language("ar"), "ar");
        assert_eq!(engine_language("zh"), "zh");
        assert_eq!(engine_language("xx"), "auto");
        assert_eq!(engine_language(""), "auto");
    }
}
