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

/// What the app should do after a tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Open the microphone and start recording.
    StartRecording,
    /// Close the microphone and transcribe what was captured.
    StopAndTranscribe,
    /// Nothing to record with: say so instead of pretending.
    Unavailable,
}

/// The one way the microphone ever opens: a tap, with an engine to feed.
pub fn on_tap(state: State, engine_available: bool) -> (State, Action) {
    if !engine_available {
        return (State::Idle, Action::Unavailable);
    }
    match state {
        State::Idle => (State::Recording, Action::StartRecording),
        State::Recording => (State::Idle, Action::StopAndTranscribe),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_tap_opens_the_microphone() {
        assert_eq!(
            on_tap(State::Idle, true),
            (State::Recording, Action::StartRecording)
        );
    }

    #[test]
    fn the_second_tap_closes_it_and_transcribes() {
        assert_eq!(
            on_tap(State::Recording, true),
            (State::Idle, Action::StopAndTranscribe)
        );
    }

    #[test]
    fn without_an_engine_nothing_opens() {
        assert_eq!(
            on_tap(State::Idle, false),
            (State::Idle, Action::Unavailable)
        );
        assert_eq!(
            on_tap(State::Recording, false),
            (State::Idle, Action::Unavailable)
        );
    }
}
