//! Speech output for ARA.
//!
//! The phone reads a reply aloud with the device's own text-to-speech engine.
//! This crate does the same on Windows through SAPI, the speech engine that is
//! part of Windows itself: no model to download, no network call, and the
//! voices and languages available are exactly the ones installed in Windows.
//!
//! Speech *input* (whisper.cpp, a downloaded model pack) lives here too: the
//! engine and the microphone are behind the `whisper` feature, which the
//! shipped build keeps off until CI has compiled it.
//!
//! What is spoken is never the raw reply: [`clean_for_speech`] strips code
//! blocks, markdown punctuation and link targets first, so the voice does not
//! read asterisks and URLs aloud.

pub mod input;
pub mod packs;

/// Speech input through whisper.cpp. Off unless the `whisper` feature is on,
/// and the shipped build keeps it off until CI has compiled it.
#[cfg(feature = "whisper")]
pub mod engine;

/// The microphone. Windows only: the capture backend is WASAPI through cpal.
#[cfg(all(windows, feature = "whisper"))]
pub mod capture;

use ara_core_api::{AraError, AraResult};

#[cfg(windows)]
mod sapi;
#[cfg(not(windows))]
mod unsupported;

/// Longest text sent to the engine in one go. A very long reply would talk for
/// minutes; the user asked for a reply to be read, not a book.
pub const MAX_SPOKEN_CHARS: usize = 4000;

/// Whether this build can speak at all. On Windows that means the SAPI engine
/// could be created; on other systems ARA has no speech output yet.
pub fn is_supported() -> bool {
    #[cfg(windows)]
    {
        sapi::available()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Read `text` aloud. Returns as soon as the engine has started speaking, so a
/// long reply never blocks the UI.
pub fn speak(text: &str) -> AraResult<()> {
    let spoken = clean_for_speech(text);
    if spoken.is_empty() {
        return Err(AraError::InvalidInput("nothing to read".into()));
    }
    #[cfg(windows)]
    {
        sapi::speak(&spoken)
    }
    #[cfg(not(windows))]
    {
        let _ = spoken;
        unsupported::speak()
    }
}

/// Stop whatever is being read aloud.
pub fn stop() -> AraResult<()> {
    #[cfg(windows)]
    {
        sapi::stop()
    }
    #[cfg(not(windows))]
    {
        unsupported::stop()
    }
}

/// Turn a chat reply into the text a voice should read.
///
/// Removes fenced code blocks (a voice reading code aloud is noise), inline code
/// backticks, markdown emphasis and heading marks, list bullets, link syntax
/// (keeping the label, dropping the URL), and collapses runs of blank lines. The
/// result is capped at [`MAX_SPOKEN_CHARS`] on a word boundary.
pub fn clean_for_speech(text: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    let mut s = out;
    s = strip_inline_code(&s);
    s = strip_links(&s);
    s = strip_marks(&s);
    s = s.replace('\r', " ");
    let mut cleaned = String::with_capacity(s.len());
    let mut last_was_blank = false;
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !last_was_blank && !cleaned.is_empty() {
                cleaned.push('\n');
                last_was_blank = true;
            }
            continue;
        }
        last_was_blank = false;
        if !cleaned.is_empty() && !cleaned.ends_with('\n') {
            cleaned.push('\n');
        }
        cleaned.push_str(&squeeze_spaces(line));
    }
    let cleaned = cleaned.trim().to_string();
    cap_words(&cleaned, MAX_SPOKEN_CHARS)
}

/// One space where the removal of a link or code span left a gap.
fn squeeze_spaces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut prev_space = false;
    for ch in line.chars() {
        if ch == ' ' || ch == '\t' {
            if !prev_space {
                out.push(' ');
            }
            prev_space = true;
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out.trim_end().to_string()
}

fn strip_inline_code(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_code = false;
    for ch in s.chars() {
        if ch == '`' {
            in_code = !in_code;
            continue;
        }
        out.push(ch);
    }
    let _ = in_code;
    out
}

/// `[label](https://example.com)` becomes `label`; a bare URL is dropped.
fn strip_links(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '[' {
            if let Some(close) = find_char(&bytes, i + 1, ']') {
                if close + 1 < bytes.len() && bytes[close + 1] == '(' {
                    if let Some(paren) = find_char(&bytes, close + 2, ')') {
                        out.extend(&bytes[i + 1..close]);
                        i = paren + 1;
                        continue;
                    }
                }
            }
        }
        if (bytes[i] == 'h' || bytes[i] == 'H') && i + 4 <= bytes.len() {
            let rest: String = bytes[i..].iter().take(8).collect();
            let lower = rest.to_ascii_lowercase();
            if lower.starts_with("http://") || lower.starts_with("https://") {
                let mut j = i;
                while j < bytes.len() && !bytes[j].is_whitespace() {
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn find_char(chars: &[char], from: usize, needle: char) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Drop markdown punctuation that a voice would read as noise: `#`, `*`, `_`,
/// `>` at line starts, and bullets.
fn strip_marks(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for line in s.lines() {
        let mut line = line.trim_start();
        loop {
            let before = line;
            for prefix in ["### ", "## ", "# ", "> ", "- ", "* ", "+ ", "• "] {
                if let Some(rest) = line.strip_prefix(prefix) {
                    line = rest;
                    break;
                }
            }
            if line == before {
                break;
            }
        }
        let cleaned: String = line.chars().filter(|c| *c != '*' && *c != '_' && *c != '~').collect();
        out.push_str(&cleaned);
        out.push('\n');
    }
    out
}

fn cap_words(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut cut = String::new();
    for word in s.split_whitespace() {
        if cut.chars().count() + word.chars().count() + 1 > max {
            break;
        }
        if !cut.is_empty() {
            cut.push(' ');
        }
        cut.push_str(word);
    }
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_fenced_code_and_keeps_prose() {
        let text = "Here you go:\n```rust\nlet x = 1;\n```\nThat is all.";
        let spoken = clean_for_speech(text);
        assert_eq!(spoken, "Here you go:\nThat is all.");
    }

    #[test]
    fn strips_inline_code_backticks() {
        assert_eq!(clean_for_speech("Use `cargo test` first."), "Use cargo test first.");
    }

    #[test]
    fn keeps_link_label_drops_url() {
        let spoken = clean_for_speech("See [the guide](https://example.com/x) now.");
        assert_eq!(spoken, "See the guide now.");
    }

    #[test]
    fn drops_bare_urls() {
        let spoken = clean_for_speech("Open https://example.com/x for details.");
        assert_eq!(spoken, "Open for details.");
    }

    #[test]
    fn drops_headings_bullets_and_emphasis() {
        let text = "## Summary\n- first **item**\n- second _item_";
        assert_eq!(clean_for_speech(text), "Summary\nfirst item\nsecond item");
    }

    #[test]
    fn collapses_blank_lines() {
        assert_eq!(clean_for_speech("a\n\n\n\nb"), "a\nb");
    }

    #[test]
    fn caps_long_text_on_a_word_boundary() {
        let long = "word ".repeat(2000);
        let spoken = clean_for_speech(&long);
        assert!(spoken.chars().count() <= MAX_SPOKEN_CHARS + 1);
        assert!(spoken.ends_with('…'));
    }

    #[test]
    fn empty_text_cleans_to_empty() {
        assert_eq!(clean_for_speech("   \n\n  "), "");
    }
}
