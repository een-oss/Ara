//! Small amount of markdown that matters in a chat answer: fenced code blocks.
//! The bubble has one font, so a message containing a fence is shown monospace
//! with the fence lines removed. Inline emphasis is left as the model wrote it.

/// Returns the text to show and whether it is code-shaped.
pub fn render(text: &str) -> (String, bool) {
    if !text.contains("```") {
        return (text.to_string(), false);
    }
    let mut out = Vec::new();
    let mut fence_open = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            // A fence line itself is not content; the language tag goes with it.
            fence_open = !fence_open;
            continue;
        }
        out.push(line);
    }
    (out.join("\n").trim_matches('\n').to_string(), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strips_fences_and_flags_code() {
        let (text, mono) = render("Here:\n```rust\nfn main() {}\n```\nDone.");
        assert!(mono);
        assert_eq!(text, "Here:\nfn main() {}\nDone.");
        let (text, mono) = render("plain answer with `inline` code");
        assert!(!mono);
        assert_eq!(text, "plain answer with `inline` code");
        // An unterminated fence still shows the content and reads as code.
        let (text, mono) = render("```\nunfinished");
        assert!(mono);
        assert_eq!(text, "unfinished");
    }
}
