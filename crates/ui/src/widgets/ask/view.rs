//! What a question shows, as plain data: no cells, glyphs, colours or
//! positions. [`Ask::view`](super::Ask::view) builds it and a skin paints
//! it ([`super::glyph::paint`] today).

use crate::frame::hit::WidgetKey;
use crate::prelude::*;
use crate::text::StyledText;

/// A question, as it is this frame.
///
/// Kind 3 of ADR-0039: build it with [`AskView::new`] and assign the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AskView<T> {
    /// The question.
    pub text: String,
    /// The answers, in order; none for a question answered by its keys
    /// alone ([`keys`](Self::keys)).
    pub answers: Vec<AnswerView<T>>,
    /// The line naming the keys that answer (a yes/no's "f yes / d no"),
    /// shown instead of the answers, each key in a key span.
    pub keys: Option<StyledText>,
    /// The key the skin records the question's hit areas under (its box
    /// and its answers): the question's own ([`Ask::keyed`](super::Ask::keyed)).
    pub widget: WidgetKey,
}

impl<T> AskView<T> {
    /// The question `text` with `answers`, no line of keys, and the
    /// default widget key.
    pub fn new(text: impl Into<String>, answers: Vec<AnswerView<T>>) -> Self {
        Self {
            text: text.into(),
            answers,
            keys: None,
            widget: WidgetKey::default(),
        }
    }
}

impl<T: Copy> AskView<T> {
    /// The answer in focus, if answers are shown.
    pub fn focused(&self) -> Option<T> {
        self.answers.iter().find(|a| a.focused).map(|a| a.answer)
    }
}

/// One answer to a question.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnswerView<T> {
    /// Which answer it is.
    pub answer: T,
    /// Its name.
    pub label: String,
    /// Whether the cursor is on it.
    pub focused: bool,
}

impl<T> AnswerView<T> {
    /// `answer`, named `label`, without the cursor.
    pub fn new(answer: T, label: impl Into<String>) -> Self {
        Self {
            answer,
            label: label.into(),
            focused: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An answer a game's skin tests build, through its constructor.
    #[test]
    fn an_answer_starts_without_the_cursor() {
        let literal = AnswerView {
            answer: 3,
            label: "Three".to_owned(),
            focused: false,
        };
        assert_eq!(AnswerView::new(3, "Three"), literal);
    }
}
