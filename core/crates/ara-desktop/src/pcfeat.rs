//! PC-only helpers that read things the user points at. Rules, learned from
//! reading how other agents guard file and clipboard access:
//! - only on a button press, never in the background;
//! - a hard size cap, cut on a character boundary, and the user is told;
//! - secret-looking parts are hidden before anything is shown or sent;
//! - the text goes into the message box first, so the user sees it before use.

use ara_cloud::shield::Shield;

/// Most characters taken from one clipboard read.
pub const CLIP_MAX_CHARS: usize = 8000;

#[derive(Debug, PartialEq, Eq)]
pub enum Clip {
    /// Nothing usable on the clipboard.
    Empty,
    Text {
        text: String,
        /// How many characters were cut off, 0 when none.
        cut: usize,
        /// How many secret-looking parts were hidden.
        hidden: usize,
    },
}

/// Clean one clipboard read: strip control characters, cap the length, hide
/// secret-looking parts. Fails closed: when in doubt a part is hidden, not shown.
pub fn prepare_clip(raw: &str) -> Clip {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        return Clip::Empty;
    }
    let total = cleaned.chars().count();
    let (kept, cut) = if total > CLIP_MAX_CHARS {
        (cleaned.chars().take(CLIP_MAX_CHARS).collect::<String>(), total - CLIP_MAX_CHARS)
    } else {
        (cleaned.to_string(), 0)
    };
    // Only secrets are hidden here: the user's own names and numbers stay as
    // they pasted them. (The cloud path redacts everything again on send.)
    let mut shield = Shield::new();
    let masked = shield.redact(&kept);
    let hidden = count_secret_marks(&masked);
    let text = if hidden > 0 { masked } else { kept };
    Clip::Text { text, cut, hidden }
}

fn count_secret_marks(s: &str) -> usize {
    s.matches("[SECRET_").count()
}

/// The message-box text for a clip: a heading line and the text in a fence.
pub fn clip_block(heading: &str, text: &str) -> String {
    format!("{heading}\n```\n{text}\n```\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_control_only_clipboard_is_empty() {
        assert_eq!(prepare_clip(""), Clip::Empty);
        assert_eq!(prepare_clip("  \n\t "), Clip::Empty);
        assert_eq!(prepare_clip("\u{0}\u{7}"), Clip::Empty);
    }

    #[test]
    fn plain_text_passes_unchanged_and_arabic_survives() {
        let c = prepare_clip("مرحبا\u{0} بالعالم\nسطر ثان");
        assert_eq!(c, Clip::Text { text: "مرحبا بالعالم\nسطر ثان".into(), cut: 0, hidden: 0 });
    }

    #[test]
    fn a_long_copy_is_cut_on_a_character_boundary_and_counted() {
        let raw = "ع".repeat(CLIP_MAX_CHARS + 25);
        match prepare_clip(&raw) {
            Clip::Text { text, cut, .. } => {
                assert_eq!(text.chars().count(), CLIP_MAX_CHARS);
                assert_eq!(cut, 25);
            }
            _ => panic!("expected text"),
        }
    }

    #[test]
    fn secret_looking_parts_are_hidden_but_ordinary_names_stay() {
        let key = format!("{}{}", "sk-", "abcdefghijklmnop1234");
        let raw = format!("Ahmed asked me to use {key} for the call");
        match prepare_clip(&raw) {
            Clip::Text { text, hidden, .. } => {
                assert_eq!(hidden, 1);
                assert!(!text.contains("abcdefghijklmnop1234"));
                assert!(text.contains("Ahmed"));
            }
            _ => panic!("expected text"),
        }
    }

    #[test]
    fn an_email_alone_is_not_treated_as_a_secret() {
        match prepare_clip("write to ali@example.com") {
            Clip::Text { text, hidden, .. } => {
                assert_eq!(hidden, 0);
                assert!(text.contains("ali@example.com"));
            }
            _ => panic!("expected text"),
        }
    }

    #[test]
    fn the_block_puts_the_text_in_a_fence_under_the_heading() {
        assert_eq!(clip_block("Copied:", "x"), "Copied:\n```\nx\n```\n");
    }
}
