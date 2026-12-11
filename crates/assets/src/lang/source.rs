//! The source text a pack's `data.ron` and `dialogue/` files translate:
//! the game's data text by key, every dialogue line and caption by key, and
//! the names table ([`SourceText`]); and the lookups that give each in a
//! language. The source text stays in the game's files; a lookup is handed
//! today's and returns a pack's text only when its entry was made from
//! exactly that.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use super::{Lang, LangCode};
use crate::dialogue::{DialogueTable, REPLY_SPEAKER, Step, caption_key};
use crate::names::Names;

/// What every key of a name of the names table starts with.
pub(super) const NAMES_PREFIX: &str = "names.";

/// The key of the name `id` of the names table: `names.<id>`.
pub fn names_key(id: &str) -> String {
    format!("{NAMES_PREFIX}{id}")
}

/// What kind of dialogue text a key is for: its length limit depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LineKind {
    /// A speech or narration line (one text box).
    Speech,
    /// One of the replies the player picks from (a menu row).
    Reply,
    /// A `@caption`.
    Caption,
}

/// One dialogue line or caption in English: a view the engine fills in
/// and a game reads (ADR-0039 kind 3), built with [`SourceLine::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceLine {
    /// The id of its scene.
    pub scene: String,
    /// Its text as written (tokens unexpanded).
    pub text: String,
    /// What it is.
    pub kind: LineKind,
    /// The stem of the `.dlg` file its scene is in (`ch01` for
    /// `ch01.dlg`); empty if the dialogue wasn't read from files.
    pub file: String,
}

impl SourceLine {
    /// The line `text`, of `kind`, in the scene `scene` of the file
    /// `file` (its stem; empty if not read from files).
    #[must_use]
    pub fn new(
        scene: impl Into<String>,
        text: impl Into<String>,
        kind: LineKind,
        file: impl Into<String>,
    ) -> Self {
        Self {
            scene: scene.into(),
            text: text.into(),
            kind,
            file: file.into(),
        }
    }
}

/// Today's English for everything `data.ron` and `dialogue/*.ron` can
/// translate, by key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceText {
    /// Data text by key: `names.<id>` for the names table, and whatever
    /// else the game hands over (`items.<id>.name`, say).
    pub data: BTreeMap<String, String>,
    /// Dialogue lines by line id, and captions by [`caption_key`].
    pub lines: BTreeMap<String, SourceLine>,
    /// The names table: what a name token in a pack's text may refer to.
    pub names: Names,
}

/// `ch01` for `story/ch01.dlg`.
fn file_stem(path: &str) -> &str {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.strip_suffix(".dlg").unwrap_or(name)
}

/// Adds the captions of `steps` (of scene `scene`) to `lines`.
fn add_captions<D>(
    scene: &str,
    file: &str,
    steps: &[Step<D>],
    lines: &mut BTreeMap<String, SourceLine>,
) {
    for step in steps {
        match step {
            Step::Caption { text } => {
                let line = SourceLine {
                    scene: scene.to_owned(),
                    text: text.clone(),
                    kind: LineKind::Caption,
                    file: file.to_owned(),
                };
                lines.insert(caption_key(scene, text), line);
            }
            Step::Choice { options } => {
                for option in options {
                    add_captions(scene, file, &option.steps, lines);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                add_captions(scene, file, then, lines);
                add_captions(scene, file, otherwise, lines);
            }
            Step::Place { .. }
            | Step::Clear { .. }
            | Step::Say { .. }
            | Step::Narrate { .. }
            | Step::Music(_)
            | Step::Directive(_)
            | Step::Set { .. } => {}
        }
    }
}

impl SourceText {
    /// The data text `data` and the names table `names` (whose names are
    /// added to `data` by [`names_key`]), with no dialogue yet.
    pub fn new(mut data: BTreeMap<String, String>, names: Names) -> Self {
        for (id, value) in &names.names {
            data.insert(names_key(id), value.clone());
        }
        Self {
            data,
            lines: BTreeMap::new(),
            names,
        }
    }

    /// Adds every line, reply and caption of `dialogue`.
    pub fn add_dialogue<D>(&mut self, dialogue: &DialogueTable<D>) {
        for scene in dialogue.scenes.values() {
            let file = dialogue
                .files
                .get(&scene.id)
                .map_or("", |path| file_stem(path));
            for line in scene.lines() {
                let kind = if line.speaker == REPLY_SPEAKER {
                    LineKind::Reply
                } else {
                    LineKind::Speech
                };
                let source = SourceLine {
                    scene: scene.id.clone(),
                    text: line.text.to_owned(),
                    kind,
                    file: file.to_owned(),
                };
                self.lines.insert(line.id.as_str().to_owned(), source);
            }
            add_captions(&scene.id, file, &scene.steps, &mut self.lines);
        }
    }
}

impl Lang {
    /// `english` (today's source text) in language `code`: the first
    /// `data.ron` entry along [`chain`](Self::chain) for the key `key`
    /// gives that was made from exactly `english`; otherwise `english`. The
    /// key is only built when the chain has a pack.
    pub fn data_text<'a>(
        &'a self,
        code: &LangCode,
        key: impl FnOnce() -> String,
        english: &'a str,
    ) -> &'a str {
        self.data_text_in(code, key, english).0
    }

    /// [`data_text`](Self::data_text), with the tag of the language it is
    /// in: the pack's that gave it, else the source's. A message
    /// ([`Message`](crate::message::Message)) in it, a tip's text say,
    /// picks its plurals by that language's rules (ADR-0127).
    pub fn data_text_in<'a>(
        &'a self,
        code: &LangCode,
        key: impl FnOnce() -> String,
        english: &'a str,
    ) -> (&'a str, &'a str) {
        let source = self.source_lang().code.as_str();
        let mut packs = self.packs_along(code).peekable();
        if packs.peek().is_none() {
            return (english, source);
        }
        let key = key();
        packs
            .find_map(|(code, pack)| {
                let entry = pack
                    .data
                    .get(&key)
                    .filter(|entry| entry.source == english)?;
                Some((entry.text.as_str(), code.as_str()))
            })
            .unwrap_or((english, source))
    }

    /// The display name `id` of the names table in language `code`;
    /// `english` is its value in the table.
    pub fn name<'a>(&'a self, code: &LangCode, id: &str, english: &'a str) -> &'a str {
        self.data_text(code, || names_key(id), english)
    }

    /// The names table in language `code`: each name translated along
    /// [`chain`](Self::chain), the others as the source has them. What a
    /// name token in a line shown in `code` is filled from.
    pub fn names(&self, code: &LangCode, names: &Names) -> Names {
        if self.packs_along(code).next().is_none() {
            return names.clone();
        }
        let translated = |(id, english): (&String, &String)| {
            (id.clone(), self.name(code, id, english).to_owned())
        };
        Names {
            names: names.names.iter().map(translated).collect(),
        }
    }

    /// `english` in language `code`, for a text whose key isn't known
    /// where it is shown: the first pack along [`chain`](Self::chain) with
    /// an entry for a key starting with `prefix` whose source text is
    /// `english` today and was when the entry was made; otherwise
    /// `english`.
    pub fn found<'a>(&'a self, code: &LangCode, prefix: &str, english: &'a str) -> &'a str {
        let mut packs = self.packs_along(code).peekable();
        if packs.peek().is_none() {
            return english;
        }
        let end = format!("{prefix}\u{10ffff}");
        let keys = self
            .source
            .data
            .range(prefix.to_owned()..end)
            .filter(|&(_, today)| today == english);
        packs
            .find_map(|(_, pack)| {
                keys.clone()
                    .find_map(|(key, today)| pack.data.get(key).filter(|e| e.source == *today))
            })
            .map_or(english, |entry| entry.text.as_str())
    }
}
