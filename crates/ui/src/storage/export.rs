//! A profile as a file the player keeps: the file's name
//! ([`export_name`]), the profile's name read back out of it ([`name_in`],
//! [`unique_name`]), and what a screen keeps to say where the file went
//! ([`ExportNotice`]).
//!
//! What a file holds is a save bundle ([`bundle`](super::bundle)); handing
//! it to the player is [`Ctx::offer_file`].

use crate::prelude::*;
use alloc::collections::VecDeque;

use crate::ctx::{Ctx, GameData, PROFILE_NUMBERED_TEXT};
use crate::player_files::Offered;
use crate::profiles::{MAX_NAME_CHARS, MAX_PROFILES, ProfileId};

/// The word before a number that a file's name may end in, after the
/// profile's number, and that [`name_in`] leaves out.
const SLOT_WORD: &str = "slot";

/// The name of the file of the profile `id` named `name`:
/// `<prefix>-<name>-<id>.ron`, and `…-<id>-<suffix>.ron` with a `suffix`
/// that isn't empty (a game's `slot-04`, say).
///
/// The name is lower case with a `-` for each run of spaces, and every
/// character but `a`-`z` and a digit is left out, so it is a file name on
/// every system; the profile's number keeps apart names with none of
/// those. `prefix` and `suffix` are written as given.
///
/// ```
/// use shuyi_ui::profiles::ProfileId;
/// use shuyi_ui::storage::export::{export_name, name_in};
///
/// let file = export_name("my-farm", "Odo Kai", ProfileId::FIRST, "");
/// assert_eq!(file, "my-farm-odo-kai-1.ron");
/// assert_eq!(name_in("my-farm", &file), "Odo Kai");
/// ```
pub fn export_name(prefix: &str, name: &str, id: ProfileId, suffix: &str) -> String {
    let safe = safe_name(name);
    let name = if safe.is_empty() {
        String::new()
    } else {
        format!("-{safe}")
    };
    let suffix = if suffix.is_empty() {
        String::new()
    } else {
        format!("-{suffix}")
    };
    // check-text: not player text (a file name)
    format!("{prefix}{name}-{}{suffix}.ron", id.get())
}

/// `name` in lower case with a `-` for each run of spaces, and only
/// `a`-`z`, digits and those `-`.
fn safe_name(name: &str) -> String {
    let mut safe = String::new();
    for word in name.split_whitespace() {
        let word: String = word
            .chars()
            .map(|c| c.to_ascii_lowercase())
            .filter(char::is_ascii_alphanumeric)
            .collect();
        if word.is_empty() {
            continue;
        }
        if !safe.is_empty() {
            safe.push('-');
        }
        safe.push_str(&word);
    }
    safe
}

/// The profile's name in an exported file's name, as [`export_name`] wrote
/// it with `prefix`: `my-farm-odo-kai-2.ron` (or `…-2-slot-04 (3).ron`)
/// gives `Odo Kai`. Each word is capitalized, at most
/// [`MAX_NAME_CHARS`] in all. Empty if the file names none, or doesn't
/// start with `prefix`. A suffix other than `slot-<number>` is read as
/// part of the name. A name that ends in a number and `Slot` (`2 Slot`)
/// reads as a slot: the file doesn't tell them apart.
pub fn name_in(prefix: &str, file: &str) -> String {
    let stem = file.strip_suffix(".ron").unwrap_or(file);
    // The desktop's ` (2)` after a second file of one name.
    let stem = stem
        .rsplit_once(" (")
        .filter(|(_, n)| {
            n.strip_suffix(')')
                .is_some_and(|n| n.parse::<u32>().is_ok())
        })
        .map_or(stem, |(stem, _)| stem);
    let Some(rest) = stem
        .strip_prefix(prefix)
        .filter(|rest| rest.starts_with('-'))
    else {
        return String::new();
    };
    let number = |w: &&str| w.bytes().all(|b| b.is_ascii_digit());
    // The words are never empty.
    let mut words: Vec<&str> = rest.split('-').filter(|w| !w.is_empty()).collect();
    // A slot follows the profile's number: `My Slot` keeps its word.
    if let [.., id, slot, n] = words.as_slice()
        && *slot == SLOT_WORD
        && number(id)
        && number(n)
    {
        words.truncate(words.len() - 2);
    }
    // The profile's number.
    if words.last().is_some_and(number) {
        words.pop();
    }
    let words: Vec<String> = words.iter().map(|w| capitalized(w)).collect();
    let name: String = words.join(" ").chars().take(MAX_NAME_CHARS).collect();
    name.trim_end().to_owned()
}

/// `word` with its first letter in capitals.
fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// The name for a new profile made from `base` (what [`name_in`] read):
/// `base` if no profile has it, else with a number after it (cut short to
/// stay a name), else the engine's numbered name
/// ([`PROFILE_NUMBERED_TEXT`], `Player 2`). `None` with
/// [`MAX_PROFILES`] profiles already.
pub fn unique_name<G: GameData>(ctx: &Ctx<G>, base: &str) -> Option<String> {
    let profiles = ctx.profiles();
    if profiles.all().len() >= MAX_PROFILES {
        return None;
    }
    let free = |name: &String| profiles.clone().add(name).is_ok();
    let base = base.trim();
    let named = (!base.is_empty()).then(|| base.to_owned());
    // Fewer than `MAX_PROFILES` profiles take fewer names than either list
    // has: one of each is free.
    let numbered_base = (2..=MAX_PROFILES).filter(|_| !base.is_empty());
    let numbered_base = numbered_base.map(|n| with_number(base, n));
    let numbered = (1..=MAX_PROFILES).map(|n| ctx.text_with(PROFILE_NUMBERED_TEXT, &[("n", &n)]));
    named
        .into_iter()
        .chain(numbered_base)
        .chain(numbered)
        .find(free)
}

/// `base` with ` <n>` after it, `base` cut short to stay a name.
fn with_number(base: &str, n: usize) -> String {
    // check-text: not player text (a number after the player's own name)
    let number = format!(" {n}");
    let room = MAX_NAME_CHARS.saturating_sub(number.chars().count());
    let cut: String = base.chars().take(room).collect();
    format!("{}{number}", cut.trim_end())
}

/// Where an exported file went.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Exported {
    /// The browser downloaded the file called this.
    Downloaded(String),
    /// It was written in the exports folder under this name.
    Written(String),
    /// It couldn't be written.
    Failed,
}

/// What a screen keeps of its exports: the files offered, until the
/// platform says where each went, and the notice then.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExportNotice {
    /// The files offered and not yet heard of, the first offered first:
    /// the platform answers in that order.
    pending: VecDeque<String>,
    /// Where the last one went.
    shown: Option<Exported>,
}

impl ExportNotice {
    /// Nothing offered.
    pub fn new() -> Self {
        Self::default()
    }

    /// The file `file` was offered ([`Ctx::offer_file`]).
    pub fn offered(&mut self, file: impl Into<String>) {
        self.pending.push_back(file.into());
        self.shown = None;
    }

    /// The platform's answer: a download is named by the file offered, a
    /// written file by the last part of its path. Nothing if no file of
    /// this notice's is waiting for an answer.
    pub fn heard(&mut self, offered: &Offered) {
        let Some(pending) = self.pending.pop_front() else {
            return;
        };
        self.shown = Some(match offered {
            Offered::Downloaded => Exported::Downloaded(pending),
            Offered::Written(path) => Exported::Written(file_name(path).to_owned()),
            Offered::Failed(_) => Exported::Failed,
        });
    }

    /// The file couldn't be made (the profile's saves couldn't be read).
    pub fn failed(&mut self) {
        self.shown = Some(Exported::Failed);
    }

    /// Where the last file went, if the platform said.
    pub fn shown(&self) -> Option<&Exported> {
        self.shown.as_ref()
    }

    /// Forgets where it went (the player moved on). A file still waiting
    /// for its answer keeps waiting.
    pub fn clear(&mut self) {
        self.shown = None;
    }
}

/// The last part of `path`, after its last `/` or `\`: the name the file
/// was written as (`a (2).ron`).
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

#[cfg(test)]
mod tests;
