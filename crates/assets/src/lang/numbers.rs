//! How each language writes its numbers: reading a language's
//! `numbers.ron`, finding the [`Numbers`] a text's language has along its
//! chain, and the check that a text's styles are ones it can write.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use super::{DATA_FILE, Lang, LangCode, LangPack, NUMBERS_FILE, Source, SourceLang, UI_FILE, tag};
use crate::error::ContentError;
use crate::message::numbers::{ENGLISH, NumberStyle, Numbers, Style};
use crate::message::{ArgKind, Message, has_message_syntax};
use crate::palette::line_of_key;
use crate::ron::parse_ron_implicit_some;

/// Reads a language's `numbers.ron`, adding every problem to `errors`.
pub(super) fn read((file, source): Source<'_>, errors: &mut Vec<ContentError>) -> Option<Numbers> {
    let numbers: Numbers = parse_ron_implicit_some(file, source)
        .map_err(|e| errors.push(e))
        .ok()?;
    let problems = numbers.problems();
    let ok = problems.is_empty();
    errors.extend(problems.into_iter().map(|p| ContentError::new(file, p)));
    ok.then_some(numbers)
}

/// The numbers language `tag` has: the first along its shorter tags that
/// `own` gives, else [`ENGLISH`] for an English one. `None` for a language
/// with none.
pub(super) fn served<'n>(
    tag: &str,
    own: impl FnMut(&str) -> Option<&'n Numbers>,
) -> Option<&'n Numbers> {
    let english = || tag::ancestry(tag).any(|tag| tag == "en");
    tag::ancestry(tag)
        .find_map(own)
        .or_else(|| english().then_some(&ENGLISH))
}

/// The numbers `tag`'s own folder gives, the source's or a pack's.
fn own<'n>(
    tag: &str,
    (written_in, source): (&SourceLang, Option<&'n Numbers>),
    packs: &'n BTreeMap<LangCode, LangPack>,
) -> Option<&'n Numbers> {
    if tag == written_in.code.as_str() {
        source
    } else {
        packs.get(tag)?.numbers.as_ref()
    }
}

/// The style of a message as its text has it, for a problem.
fn written(style: Style) -> &'static str {
    match style {
        Style::Number(NumberStyle::CompactShort) => "::compact-short",
        Style::Number(_) => "a number's style",
        Style::Duration => "duration",
    }
}

/// What each style lacks of `numbers`, language `tag`'s: a file, or a field
/// of it.
fn lacks(style: Style, tag: &str, numbers: Option<&Numbers>) -> Option<String> {
    let written = written(style);
    let Some(numbers) = numbers else {
        return Some(format!(
            "{written} needs to know how {tag} writes numbers: add {tag}/{NUMBERS_FILE}"
        ));
    };
    let field = match style {
        _ if numbers.serves(style) => return None,
        Style::Duration => "duration",
        Style::Number(_) => "suffixes",
    };
    Some(format!(
        "{written} needs the {field} of {tag}'s {NUMBERS_FILE}, which has none"
    ))
}

/// Adds an error for each of `texts` (by key), in language `tag`, that has a
/// style its `numbers` can't write: in `file`, at its key's line of
/// `source`.
pub(super) fn check<'t>(
    (file, source): Source<'_>,
    texts: impl Iterator<Item = (&'t String, &'t String)>,
    (tag, numbers): (&str, Option<&Numbers>),
    errors: &mut Vec<ContentError>,
) {
    // The texts parsed once already, as they were read: again only one that
    // may have a style.
    let may_have = |text: &str| {
        (text.contains("number") || text.contains("duration")) && has_message_syntax(text)
    };
    for (key, text) in texts.filter(|(_, text)| may_have(text)) {
        let Ok(message) = Message::parse(text) else {
            continue;
        };
        let mut problems: Vec<String> = Vec::new();
        for arg in message.args() {
            let ArgKind::Styled(style) = arg.kind else {
                continue;
            };
            problems.extend(lacks(style, tag, numbers).filter(|p| !problems.contains(p)));
        }
        for problem in problems {
            let error = ContentError::new(file, format!("\"{key}\": {problem}"));
            errors.push(match line_of_key(source, key) {
                Some(line) => error.at(line, None),
                None => error,
            });
        }
    }
}

/// [`check`] of every language's texts, once all their numbers are read:
/// the source's screen text `english`, with the numbers of `source`, and
/// each of `packs`. `display` names a file, and `text_of` is its text.
pub(super) fn check_all<'f>(
    english: Option<&BTreeMap<String, String>>,
    source: (&SourceLang, Option<&Numbers>),
    packs: &BTreeMap<LangCode, LangPack>,
    (display, text_of): (impl Fn(&str) -> String, impl Fn(&str) -> Option<&'f str>),
    errors: &mut Vec<ContentError>,
) {
    let file = |tag: &str, name: &str| {
        let path = format!("{tag}/{name}");
        (display(&path), text_of(&path).unwrap_or_default())
    };
    if let Some(english) = english {
        let tag = source.0.code.as_str();
        let (shown, text) = file(tag, UI_FILE);
        let numbers = among(tag, source, packs);
        check((&shown, text), english.iter(), (tag, numbers), errors);
    }
    for (code, pack) in packs {
        let tag = code.as_str();
        let (ui, data) = (file(tag, UI_FILE), file(tag, DATA_FILE));
        let files = ((ui.0.as_str(), ui.1), Some((data.0.as_str(), data.1)));
        pack.check_styles(files, (tag, among(tag, source, packs)), errors);
    }
}

impl LangPack {
    /// How the pack writes numbers, its own `numbers.ron`: `None` without
    /// one ([`Lang::numbers_in`] looks further).
    pub fn numbers(&self) -> Option<&Numbers> {
        self.numbers.as_ref()
    }

    /// [`check`] of its screen text (`ui`) and its data text (`data`), each
    /// the file it was read from.
    pub(super) fn check_styles(
        &self,
        (ui, data): (Source<'_>, Option<Source<'_>>),
        (tag, numbers): (&str, Option<&Numbers>),
        errors: &mut Vec<ContentError>,
    ) {
        let texts = self.ui.iter().map(|(key, entry)| (key, &entry.text));
        check(ui, texts, (tag, numbers), errors);
        if let Some(data) = data {
            let texts = self.data.iter().map(|(key, entry)| (key, &entry.text));
            check(data, texts, (tag, numbers), errors);
        }
    }
}

/// The numbers of language `tag` among `packs` and the source's.
pub(super) fn among<'n>(
    tag: &str,
    source: (&SourceLang, Option<&'n Numbers>),
    packs: &'n BTreeMap<LangCode, LangPack>,
) -> Option<&'n Numbers> {
    served(tag, |tag| own(tag, source, packs))
}

impl Lang {
    /// These languages, the source writing its numbers as `numbers`: its
    /// folder's `numbers.ron`, for a game that builds its languages in code.
    /// Without them, the source writes them as English does.
    #[must_use]
    pub fn with_numbers(self, numbers: Numbers) -> Self {
        Self {
            numbers: Some(numbers),
            ..self
        }
    }

    /// How the language `tag` of a text ([`text_in`](Self::text_in)) writes
    /// numbers and durations: by the first `numbers.ron` of `tag` and its
    /// shorter tags, else, for an English one, the engine's own
    /// ([`ENGLISH`]), else the source's.
    pub fn numbers_in(&self, tag: &str) -> &Numbers {
        let source = (&self.written_in, self.numbers.as_ref());
        among(tag, source, &self.packs)
            .or(self.numbers.as_ref())
            .unwrap_or(&ENGLISH)
    }
}

#[cfg(test)]
mod tests;
