//! Small amount of markdown that matters in a chat answer.
//!
//! The bubble is a single text run, so there is no bold or italic styling to
//! apply. What this does instead is take the syntax out of the way: fence lines
//! and language tags disappear (a message containing a fence is shown in the
//! monospace font), headings lose their `#`s, bullets become a bullet
//! character, quotes lose the `>`, and emphasis and inline-code markers are
//! removed while their text stays.

/// Returns the text to show and whether it is code-shaped.
pub fn render(text: &str) -> (String, bool) {
    let mono = text.contains("```");
    let mut out: Vec<String> = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            // A fence line itself is not content; the language tag goes with it.
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            // Inside code, every character is content.
            out.push(line.to_string());
            continue;
        }
        if let Some(l) = block(line) {
            out.push(l);
        }
    }
    let joined = out.join("\n").trim_matches('\n').to_string();
    (squeeze_blank_lines(&joined), mono)
}

/// One line of prose: drop the block markers and the inline markers.
fn block(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    // A horizontal rule is not a line of text.
    if !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|c| c == '-' || c == '*' || c == '_' || c == ' ')
        && trimmed.chars().filter(|c| *c != ' ').count() >= 3
    {
        return None;
    }
    // Heading: "# Title" -> "Title".
    let heading = trimmed.trim_start_matches('#');
    let body = if heading.len() < trimmed.len() && heading.starts_with(' ') {
        heading.trim_start()
    } else {
        trimmed
    };
    // Quote: "> text" -> "text".
    let body = body.strip_prefix("> ").unwrap_or(body);
    // Bullet: "- text" / "* text" / "+ text" -> "• text".
    let mut out = String::new();
    let bullet = ["- ", "* ", "+ "]
        .iter()
        .find(|m| body.starts_with(*m))
        .map(|m| &body[m.len()..]);
    if let Some(rest) = bullet {
        out.push_str(indent);
        out.push_str("• ");
        out.push_str(&inline(rest));
        return Some(out);
    }
    out.push_str(indent);
    out.push_str(&inline(body));
    Some(out)
}

/// Remove emphasis and inline-code markers, keeping the text between them.
fn inline(s: &str) -> String {
    let mut t = s.to_string();
    for marker in ["**", "__", "~~"] {
        if t.matches(marker).count() >= 2 {
            t = t.replace(marker, "");
        }
    }
    // A single * is emphasis when it comes in a pair; an odd one is left alone
    // so arithmetic survives. Underscores are left alone entirely: snake_case
    // names are far more common in answers than _emphasis_.
    if t.matches('*').count() >= 2 && t.matches('*').count() % 2 == 0 {
        t = t.replace('*', "");
    }
    if t.matches('`').count() >= 2 && t.matches('`').count() % 2 == 0 {
        t = t.replace('`', "");
    }
    t
}

/// Markdown answers often leave a blank line where a rule or a fence was.
fn squeeze_blank_lines(s: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for line in s.lines() {
        if line.trim().is_empty() && out.last().map(|l: &&str| l.trim().is_empty()) == Some(true) {
            continue;
        }
        out.push(line);
    }
    out.join("\n").trim_matches('\n').to_string()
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
        assert_eq!(text, "plain answer with inline code");
        // An unterminated fence still shows the content and reads as code.
        let (text, mono) = render("```\nunfinished");
        assert!(mono);
        assert_eq!(text, "unfinished");
    }

    #[test]
    fn keeps_code_verbatim_but_cleans_prose() {
        let (text, mono) = render("**Note** the *list*:\n- one\n- two\n```py\nx = a * b  # keep\n```");
        assert!(mono);
        assert_eq!(text, "Note the list:\n• one\n• two\nx = a * b  # keep");
    }

    #[test]
    fn headings_quotes_and_rules() {
        let (text, mono) = render("## Plan\n\n---\n> quoted line\n1. first\nsnake_case_name stays");
        assert!(!mono);
        // The rule line is gone and the blank line it left behind collapsed to one.
        assert_eq!(text, "Plan\n\nquoted line\n1. first\nsnake_case_name stays");
    }

    #[test]
    fn odd_asterisk_is_left_alone() {
        let (text, _) = render("2 * 3 = 6");
        assert_eq!(text, "2 * 3 = 6");
    }
}
