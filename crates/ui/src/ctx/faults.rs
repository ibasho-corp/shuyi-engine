//! The faults of a text a screen asks [`Ctx`] for, collected when a tool
//! asks: `check` draws every screen a game lists and names each one.

use shuyi_assets::lang::Lang;
use shuyi_assets::message::{self, ArgKind, ArgRef, ToArg};

use super::{Ctx, GameData};
use crate::prelude::*;

/// The text a [`TextFault`] is in: a key's, or one handed to
/// [`Ctx::fill_text`], which has no key.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextSource {
    /// The text of this key.
    Key(String),
    /// This text.
    Text(String),
}

/// What was wrong with a text a screen asked for
/// ([`Ctx::collect_text_faults`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextFault {
    /// The source text lacks the key: the screen shows the key itself.
    MissingKey {
        /// The key.
        key: String,
    },
    /// Nothing fills a `{name}`: the player reads it as written.
    Unfilled {
        /// The text it is in.
        source: TextSource,
        /// The placeholder's name.
        placeholder: String,
        /// The names the screen passed.
        given: Vec<String>,
    },
    /// A plural or selectordinal has no number to choose by: no value, or
    /// text that reads as a whole number, which always picks `other`.
    PluralWithNoNumber {
        /// The text it is in.
        source: TextSource,
        /// The plural's name.
        placeholder: String,
        /// The names the screen passed.
        given: Vec<String>,
    },
}

/// The text being filled, borrowed until a fault is made of it.
#[derive(Clone, Copy)]
pub(super) enum Filled<'a> {
    Key(&'a str),
    Text(&'a str),
}

impl Filled<'_> {
    pub(super) fn source(self) -> TextSource {
        match self {
            Self::Key(key) => TextSource::Key(key.to_owned()),
            Self::Text(text) => TextSource::Text(text.to_owned()),
        }
    }
}

impl<G: GameData> Ctx<G> {
    /// Collects the faults of the text asked for from now on, rather than
    /// panic at a key the source text lacks: what a tool that draws a
    /// screen to check it turns on. What is drawn doesn't change, but a
    /// missing key shows as itself, as in a release build.
    pub fn collect_text_faults(&mut self) {
        self.faults.get_mut().get_or_insert_default();
    }

    /// The faults collected since the last call, each once, in the order
    /// found; none unless [`collect_text_faults`](Self::collect_text_faults)
    /// was called.
    pub fn take_text_faults(&mut self) -> Vec<TextFault> {
        let found = self.faults.get_mut().as_mut();
        found.map(core::mem::take).unwrap_or_default()
    }

    /// Whether faults are collected.
    pub(super) fn collects_faults(&self) -> bool {
        self.faults.borrow().is_some()
    }

    /// Keeps `fault`, once, while faults are collected.
    pub(super) fn fault(&self, fault: TextFault) {
        if let Some(faults) = self.faults.borrow_mut().as_mut()
            && !faults.contains(&fault)
        {
            faults.push(fault);
        }
    }

    /// The one check that `key` is in the source text `lang`: collected if
    /// it isn't, else a panic in a debug build.
    pub(super) fn check_key(&self, lang: &Lang, key: &str) {
        if !self.collects_faults() {
            debug_assert!(lang.has(key), "text key not in the source text: {key:?}");
        } else if !lang.has(key) {
            self.fault(TextFault::MissingKey {
                key: key.to_owned(),
            });
        }
    }

    /// Collects each plural of `form` that `value` gives no number, and
    /// answers their names.
    pub(super) fn plurals_with_no_number<'f, 'v>(
        &self,
        form: &message::Form<'f>,
        of: Filled<'_>,
        value: impl Fn(&str) -> Option<&'v dyn ToArg>,
        given: &[&str],
    ) -> Vec<&'f str> {
        let message::Form::Message(message) = form else {
            return Vec::new();
        };
        let mut without = Vec::new();
        for used in message.args() {
            if !matches!(used.kind, ArgKind::Plural { .. }) {
                continue;
            }
            let mut number = false;
            if let Some(value) = value(used.name) {
                value.with_arg_ref(&mut |value| {
                    number = match value {
                        ArgRef::Text(text) => text.parse::<i64>().is_err(),
                        _ => true,
                    };
                });
            }
            if !number {
                without.push(used.name);
                self.fault(TextFault::PluralWithNoNumber {
                    source: of.source(),
                    placeholder: used.name.to_owned(),
                    given: given.iter().map(|&name| name.to_owned()).collect(),
                });
            }
        }
        without
    }
}

#[cfg(test)]
mod tests;
