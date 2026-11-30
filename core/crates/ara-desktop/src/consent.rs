//! Consent gate for the online mode (ARA Cloud).
//!
//! Rule: nothing is sent to the network before the user accepts the warning
//! in this session. A cancelled, dismissed or abandoned dialog sends nothing
//! and drops the pending text from the gate.

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    /// Go ahead and send this text now.
    Send(String),
    /// Show the warning first; the text is held, not sent.
    AskConsent,
}

#[derive(Default)]
pub struct ConsentGate {
    granted: bool,
    pending: Option<String>,
}

impl ConsentGate {
    pub fn granted(&self) -> bool {
        self.granted
    }

    /// The user wants to send `text` with the selected model.
    pub fn request(&mut self, text: String, is_cloud: bool) -> Decision {
        if !is_cloud || self.granted {
            return Decision::Send(text);
        }
        self.pending = Some(text);
        Decision::AskConsent
    }

    /// The user answered the dialog. Returns the text to send on acceptance.
    pub fn answer(&mut self, accepted: bool) -> Option<String> {
        let pending = self.pending.take();
        if accepted {
            self.granted = true;
            pending
        } else {
            None
        }
    }

    /// Model switched, chat changed or dialog dismissed otherwise: drop the held text.
    pub fn abandon(&mut self) {
        self.pending = None;
    }

    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_models_never_ask() {
        let mut g = ConsentGate::default();
        assert_eq!(g.request("hi".into(), false), Decision::Send("hi".into()));
        assert!(!g.granted());
    }

    #[test]
    fn cloud_holds_text_until_accepted() {
        let mut g = ConsentGate::default();
        assert_eq!(g.request("secret".into(), true), Decision::AskConsent);
        assert!(g.has_pending());
        assert!(!g.granted());
        assert_eq!(g.answer(true), Some("secret".into()));
        assert!(g.granted());
        assert!(!g.has_pending());
    }

    #[test]
    fn cancel_sends_nothing_and_stays_ungranted() {
        let mut g = ConsentGate::default();
        g.request("secret".into(), true);
        assert_eq!(g.answer(false), None);
        assert!(!g.granted());
        assert!(!g.has_pending());
        // Asking again still asks.
        assert_eq!(g.request("again".into(), true), Decision::AskConsent);
    }

    #[test]
    fn abandon_drops_pending_and_late_accept_sends_nothing() {
        let mut g = ConsentGate::default();
        g.request("secret".into(), true);
        g.abandon();
        assert!(!g.has_pending());
        // A late "accept" grants consent for later sends but replays nothing.
        assert_eq!(g.answer(true), None);
    }

    #[test]
    fn grant_lasts_for_the_session() {
        let mut g = ConsentGate::default();
        g.request("a".into(), true);
        g.answer(true);
        assert_eq!(g.request("b".into(), true), Decision::Send("b".into()));
    }

    #[test]
    fn newer_request_replaces_held_text() {
        let mut g = ConsentGate::default();
        g.request("first".into(), true);
        g.request("second".into(), true);
        assert_eq!(g.answer(true), Some("second".into()));
    }
}
