//! A screen's help line in [`StyledText`]: hints shown or left out by the
//! screen's state, joined, lined up, and plain where a key cap would lie.

use crate::prelude::*;
use shuyi_assets::font::CellWidths;
use shuyi_assets::keymap::ActionSet;
use shuyi_assets::text::NO_BREAK_SPACE;

use super::{Device, HelpKeys, SEPARATOR, cursor_keys_styled, key_name};
use crate::Ctx;
use crate::GameData;
use crate::text::{StyledText, TextRole};

/// `text` as the player of `keys` is shown it: its key and arrows spans
/// as they are on the keyboard; on a controller, and where one says
/// [`HelpKeys::not_mapped`], plain text, so no key cap is drawn round a
/// pad's button or round words that name no key. A no-break space (a name
/// filled into text has them) reads as a space when it is compared.
pub fn for_player<A: ActionSet>(keys: HelpKeys<'_, A>, text: &StyledText) -> StyledText {
    let pad = matches!(keys.device(), Device::Pad(_));
    let mut out = StyledText::new();
    for span in text.spans() {
        let key = matches!(span.role, Some(TextRole::Key | TextRole::Arrows));
        let plain = key && (pad || spaced(&span.text) == keys.not_mapped());
        out.push(&span.text, if plain { None } else { span.role });
    }
    out
}

/// `name` with each no-break space as a space.
fn spaced(name: &str) -> String {
    name.replace(NO_BREAK_SPACE, " ")
}

/// A key's name (as [`key_name`] and its siblings give it) as one key
/// span, or plain text where [`for_player`] says.
pub fn key_styled<A: ActionSet>(keys: HelpKeys<'_, A>, name: &str) -> StyledText {
    let mut key = StyledText::new();
    key.push_key(name);
    for_player(keys, &key)
}

/// `parts` joined with [`SEPARATOR`], as a help line's hints are.
pub fn join_hints(parts: impl IntoIterator<Item = StyledText>) -> StyledText {
    let mut line = StyledText::new();
    for (i, part) in parts.into_iter().enumerate() {
        if i > 0 {
            line.push_plain(SEPARATOR);
        }
        line.append(&part);
    }
    line
}

/// The cell, counted from the line's start as `widths` measure it, where
/// hint `index` of `hints` starts once they are [joined](join_hints): the
/// cells of the hints before it and of their separators, a key cap's
/// extra cells included. It is counted from the hints themselves, so a
/// label that holds another hint's words can't confuse it.
pub fn hint_column(hints: &[StyledText], index: usize, widths: &CellWidths) -> usize {
    let before = hints.iter().take(index);
    let cells: usize = before.map(|h| h.width(widths)).sum();
    cells + index * StyledText::from(SEPARATOR).width(widths)
}

/// `hints` [joined](join_hints), the last one moved right to start in
/// cell `column`, with spaces in place of its separator; where it would
/// start there anyway or later, just joined. No hints give an empty line.
pub fn pad_last_hint(hints: &[StyledText], column: usize, widths: &CellWidths) -> StyledText {
    let Some((last, rest)) = hints.split_last() else {
        return StyledText::new();
    };
    if rest.is_empty() || hint_column(hints, rest.len(), widths) >= column {
        return join_hints(hints.iter().cloned());
    }
    let mut line = join_hints(rest.iter().cloned());
    let pad = column.saturating_sub(line.width(widths));
    line.push_plain(&" ".repeat(pad)).append(last);
    line
}

/// A screen's help line as an ordered list of hints: each hint the text
/// key of one `{Action} verb` (`"shop.hint.buy": "{Confirm} buy"`), and
/// whether the screen's state shows it. A hint the state doesn't allow is
/// left out of the line, so no second text is written for the line without
/// it. Each hint names its own keys, so a language may put the key after
/// the verb.
///
/// ```
/// use shuyi_ui::input::help_keys::HelpBar;
///
/// let holds_something = false;
/// let bar = HelpBar::new()
///     .hint("shop.hint.buy")
///     .hint_if("shop.hint.sell", holds_something)
///     .hint("shop.hint.leave");
/// assert_eq!(bar.hints()[1], ("shop.hint.sell", false));
/// // In a screen's picture: `bar.line(ctx)`.
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HelpBar {
    hints: Vec<(&'static str, bool)>,
}

impl HelpBar {
    /// A bar with no hints.
    pub fn new() -> Self {
        Self::default()
    }

    /// `self`, then the hint of text key `key`, shown.
    #[must_use]
    pub fn hint(self, key: &'static str) -> Self {
        self.hint_if(key, true)
    }

    /// `self`, then the hint of text key `key`, shown only if `shown`.
    #[must_use]
    pub fn hint_if(mut self, key: &'static str, shown: bool) -> Self {
        self.hints.push((key, shown));
        self
    }

    /// Every hint in order, with whether it is shown.
    pub fn hints(&self) -> &[(&'static str, bool)] {
        &self.hints
    }

    /// The line: each shown hint in `ctx`'s language with the player's
    /// keys in key spans ([`Ctx::text_styled`]), joined with
    /// [`SEPARATOR`], plain on a controller ([`for_player`]).
    pub fn line<G: GameData>(&self, ctx: &Ctx<G>) -> StyledText {
        let shown = self.hints.iter().filter(|(_, shown)| *shown);
        let line = join_hints(shown.map(|(key, _)| ctx.text_styled(key, &[])));
        for_player(ctx.help_keys(), &line)
    }
}

/// The keys of `text`, in order, a no-break space read as a space: each
/// span with a role. What a test of a view's hints compares with
/// [`spans_of`].
pub fn key_spans(text: &StyledText) -> Vec<String> {
    let keys = text.spans().iter().filter(|s| s.role.is_some());
    keys.map(|s| spaced(&s.text)).collect()
}

/// What [`key_spans`] reads from a keyboard's hint naming the keys of
/// `actions` in order, each as [`key_name`] gives it: an action by its
/// name in the keymap (`"Confirm"`), and `"Cursor"` for the cursor keys
/// (one span for the arrows, four for W A S D). For tests.
///
/// # Panics
///
/// If a name is no action of the game's and not `"Cursor"`.
pub fn spans_of<A: ActionSet>(keys: HelpKeys<'_, A>, actions: &[&str]) -> Vec<String> {
    let of = |name: &&str| {
        if let Some(action) = A::from_name(name) {
            return vec![key_name(keys, action)];
        }
        assert!(*name == crate::text::CURSOR, "no action {name:?}");
        key_spans(&cursor_keys_styled(keys))
    };
    actions.iter().flat_map(of).collect()
}

#[cfg(test)]
mod tests;
