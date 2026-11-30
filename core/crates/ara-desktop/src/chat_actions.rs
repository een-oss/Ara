//! What a message's own buttons do, kept apart from the window.
//!
//! The phone offers a per-message menu (copy, share, speak, regenerate, edit and
//! resend, delete). The desktop has the same decisions here as plain functions:
//! given the messages and which button was pressed, say what should happen. The
//! window only carries it out, so the rules can be tested without a screen.
//!
//! One of the phone's entries is not here: Share is the Android share sheet,
//! which has no desktop equivalent worth faking. Speak is already the composer's
//! Read aloud button, which reads the newest reply.

/// One message as the rules see it: whose it is and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub mine: bool,
    pub text: String,
}

/// Which button was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Put the message's text on the system clipboard.
    Copy,
    /// Put a message of the user's back in the input, dropping it and what came
    /// after it, so they can change the wording before sending again.
    EditAndResend,
    /// Remove one message from the visible chat. Local only: the core keeps its
    /// own history, exactly as the phone does.
    Delete,
    /// Drop the newest answer and ask again for the same message.
    Regenerate,
}

/// What the window should do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Nothing to do: the button does not apply to this message.
    Nothing,
    /// Keep messages before `cut_from`, put `text` in the input, send nothing.
    PutInInput { text: String, cut_from: usize },
    /// Keep messages before `cut_from`, then send `text` again.
    Resend { text: String, cut_from: usize },
    /// Remove this one message.
    Delete { index: usize },
    /// Put this message's text on the clipboard.
    Copy { text: String },
}

/// Decide what a message button does.
pub fn plan(lines: &[Line], index: usize, kind: Kind) -> Plan {
    if index >= lines.len() {
        return Plan::Nothing;
    }
    match kind {
        Kind::Copy => Plan::Copy {
            text: lines[index].text.clone(),
        },
        Kind::EditAndResend => {
            if !lines[index].mine {
                // Editing an answer makes no sense: only the user's own words
                // go back into the input.
                return Plan::Nothing;
            }
            Plan::PutInInput {
                text: lines[index].text.clone(),
                cut_from: index,
            }
        }
        Kind::Delete => Plan::Delete { index },
        Kind::Regenerate => {
            // Only the newest answer can be regenerated: the phone shows the
            // entry only there, and asking again for an older answer would
            // throw away everything said since.
            if lines[index].mine || index + 1 != lines.len() {
                return Plan::Nothing;
            }
            match lines.iter().rposition(|l| l.mine) {
                Some(user) => Plan::Resend {
                    text: lines[user].text.clone(),
                    cut_from: user,
                },
                None => Plan::Nothing,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chat() -> Vec<Line> {
        vec![
            Line { mine: true, text: "first question".into() },
            Line { mine: false, text: "first answer".into() },
            Line { mine: true, text: "second question".into() },
            Line { mine: false, text: "second answer".into() },
        ]
    }

    #[test]
    fn copying_takes_that_messages_text() {
        assert_eq!(
            plan(&chat(), 1, Kind::Copy),
            Plan::Copy { text: "first answer".into() }
        );
    }

    #[test]
    fn editing_a_question_puts_it_back_in_the_input() {
        assert_eq!(
            plan(&chat(), 2, Kind::EditAndResend),
            Plan::PutInInput { text: "second question".into(), cut_from: 2 }
        );
    }

    #[test]
    fn editing_an_answer_does_nothing() {
        assert_eq!(plan(&chat(), 3, Kind::EditAndResend), Plan::Nothing);
    }

    #[test]
    fn deleting_removes_only_that_message() {
        assert_eq!(plan(&chat(), 1, Kind::Delete), Plan::Delete { index: 1 });
    }

    #[test]
    fn regenerating_the_newest_answer_asks_again() {
        assert_eq!(
            plan(&chat(), 3, Kind::Regenerate),
            Plan::Resend { text: "second question".into(), cut_from: 2 }
        );
    }

    #[test]
    fn regenerating_an_older_answer_does_nothing() {
        assert_eq!(plan(&chat(), 1, Kind::Regenerate), Plan::Nothing);
    }

    #[test]
    fn an_answer_with_no_question_before_it_does_nothing() {
        let lines = vec![Line { mine: false, text: "hello".into() }];
        assert_eq!(plan(&lines, 0, Kind::Regenerate), Plan::Nothing);
    }

    #[test]
    fn an_index_past_the_end_does_nothing() {
        for kind in [Kind::Copy, Kind::EditAndResend, Kind::Delete, Kind::Regenerate] {
            assert_eq!(plan(&chat(), 9, kind), Plan::Nothing);
        }
    }

    #[test]
    fn an_empty_chat_does_nothing() {
        assert_eq!(plan(&[], 0, Kind::Delete), Plan::Nothing);
    }
}
