//! `cargo xtask sound-parity give-up`: takes everything of the sound
//! replacement out of the repository, at any stage until quad-snd is removed
//! (ADR-0068). Only Nick decides to: the `give-up-sound-replacement` skill
//! says what else that session does.
//!
//! `tools/sound-parity/footprint.ron` lists what the chain added. Without
//! `--apply` this only checks that the list still covers everything, which a
//! test does on every run, and CI's `sound-give-up` job does it for real.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

/// A RON file read as `T`, its path in the error: the light build's
/// `sound-parity` has this module alone (`light.rs`, ticket 3963).
pub(super) fn read_ron<T: for<'a> Deserialize<'a>>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The words only the chain's code uses.
const WORDS: &str = "sound-parity|sound_parity|sound_probe|sound-probe|SoundProbeBackend|in-house-sound|shuyi-sound|shuyi_sound";
/// What may keep naming the chain afterwards: the record of what happened,
/// the conflict report's fixture of merged PRs' files among it (ticket
/// 3571), and the weights it learned from them (3599).
const HISTORY: [&str; 7] = [
    "tickets/",
    "docs/adr/",
    "docs/research/",
    "docs/decisions.md",
    "docs/ROADMAP.md",
    crate::conflict_report::FIXTURE,
    crate::tickets::weights::WEIGHTS,
];
/// The lines that name the chain and stay, file and text: `shuyi-app` and
/// `shuyi` keep their features, doing nothing, so a game that turned one on
/// still builds (`check-modules` knows `shuyi`'s), and
/// the API check chooses it, so its name is held (ADR-0068 §8, ticket 2091),
/// and docs.rs's list is the API check's (ticket 2872). The API check's
/// lists of `shuyi-app`'s features are one name a line, so the kept line is
/// the name alone. CI's `tickets` job allows the same lines, on what giving up leaves.
pub(crate) const KEPT: [(&str, &str); 7] = [
    ("crates/app/Cargo.toml", "in-house-sound = []"),
    ("crates/shuyi/Cargo.toml", "in-house-sound = []"),
    ("crates/shuyi/Cargo.toml", r#"    "in-house-sound","#),
    ("crates/xtask/src/modules.rs", r#"    "in-house-sound","#),
    (
        "crates/app/Cargo.toml",
        r#"features = ["link", "capture", "in-house-sound", "system-languages", "dialogue", "net"]"#,
    ),
    (
        "crates/xtask/src/api.rs",
        r#"            "in-house-sound","#,
    ),
    (
        "crates/xtask/src/api/tests.rs",
        r#"            "in-house-sound","#,
    ),
];

/// `tools/sound-parity/footprint.ron`.
#[derive(Debug, Deserialize)]
struct Footprint {
    owned: Vec<String>,
    edits: Vec<Edit>,
}

/// One change to a file the chain shares with the rest of the engine.
#[derive(Debug, Deserialize)]
pub(crate) enum Edit {
    Replace {
        file: String,
        find: String,
        with: String,
    },
    Cut {
        file: String,
        from: String,
        to: String,
    },
}

impl Edit {
    fn file(&self) -> &str {
        match self {
            Self::Replace { file, .. } | Self::Cut { file, .. } => file,
        }
    }

    /// `text` with this edit made, or why it can't be: what it looks for must
    /// be there exactly once, so a list that has drifted fails loudly. What it
    /// looks for is read by key (`Pattern`), so a Dependabot bump of a pin or
    /// a version doesn't make it drift.
    pub(crate) fn apply(&self, text: &str) -> Result<String, String> {
        let once = |wanted: &str| {
            let found = Pattern::new(wanted).find_all(text);
            match found.as_slice() {
                [one] => Ok(*one),
                _ => Err(format!(
                    "{wanted:?} is there {} times, not once",
                    found.len()
                )),
            }
        };
        match self {
            Self::Replace { find, with, .. } => {
                let (start, end) = once(find)?;
                Ok(format!("{}{with}{}", &text[..start], &text[end..]))
            }
            Self::Cut { from, to, .. } => {
                let (start, _) = once(from)?;
                let (end, _) = once(to)?;
                if end < start {
                    return Err(format!("{to:?} comes before {from:?}"));
                }
                Ok(format!("{}{}", &text[..start], &text[end..]))
            }
        }
    }
}

/// What an edit looks for, with the parts a Dependabot bump moves left open,
/// so the footprint names an action or a dependency by its key alone (ticket
/// 2057):
/// - in a `uses: owner/action@` line, the pin and its comment after the `@`,
///   up to the end of the line;
/// - in `version = "…"`, what is between the quotes.
///
/// The footprint writes those parts empty. What fills them in the file is
/// kept as it is: nothing but the edit's own span changes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pattern(Vec<Piece>);

#[derive(Debug, PartialEq, Eq)]
enum Piece {
    Text(String),
    /// Anything up to, not including, the next line break or the end.
    RestOfLine,
    /// Anything up to, not including, the next `"`.
    Quoted,
}

impl Pattern {
    pub(crate) fn new(wanted: &str) -> Self {
        const USES: &str = "uses: ";
        const VERSION: &str = "version = \"";
        let mut pieces = Vec::new();
        let mut text = String::new();
        let mut rest = wanted;
        while !rest.is_empty() {
            let line_end = rest.find('\n').unwrap_or(rest.len());
            let pin = rest
                .strip_prefix(USES)
                .and_then(|_| rest[..line_end].find('@'));
            if let Some(at) = pin {
                text.push_str(&rest[..=at]);
                pieces.push(Piece::Text(std::mem::take(&mut text)));
                pieces.push(Piece::RestOfLine);
                rest = &rest[line_end..];
            } else if let Some(after) = rest.strip_prefix(VERSION) {
                text.push_str(VERSION);
                pieces.push(Piece::Text(std::mem::take(&mut text)));
                pieces.push(Piece::Quoted);
                rest = &after[after.find('"').unwrap_or(after.len())..];
            } else {
                let next = rest.chars().next().map_or(1, char::len_utf8);
                text.push_str(&rest[..next]);
                rest = &rest[next..];
            }
        }
        if !text.is_empty() {
            pieces.push(Piece::Text(text));
        }
        Self(pieces)
    }

    /// Where it starts and ends in `text`, each place it is.
    pub(crate) fn find_all(&self, text: &str) -> Vec<(usize, usize)> {
        let first = match self.0.first() {
            Some(Piece::Text(first)) => first.as_str(),
            _ => return Vec::new(),
        };
        text.match_indices(first)
            .filter_map(|(start, _)| self.end_at(text, start).map(|end| (start, end)))
            .collect()
    }

    /// Where it ends, if it is in `text` from `start`. An open part ends at its
    /// terminator, so there is one way to match at most.
    fn end_at(&self, text: &str, start: usize) -> Option<usize> {
        let mut at = start;
        for piece in &self.0 {
            let rest = &text[at..];
            at += match piece {
                Piece::Text(wanted) => rest.starts_with(wanted.as_str()).then_some(wanted.len())?,
                Piece::RestOfLine => rest.find('\n').unwrap_or(rest.len()),
                Piece::Quoted => rest.find('"')?,
            };
        }
        Some(at)
    }
}

/// Checks the footprint against the repository, and with `apply` takes it all
/// out: what is wrong, if anything. Nothing changes unless all of it is right.
pub(crate) fn run(root: &Path, apply: bool) -> Vec<String> {
    let footprint: Footprint = match read_ron(&root.join("tools/sound-parity/footprint.ron")) {
        Ok(footprint) => footprint,
        Err(e) => return vec![e],
    };
    let mut errors = Vec::new();
    let mut edited = BTreeMap::new();
    for edit in &footprint.edits {
        let file = edit.file().to_owned();
        let text = edited
            .remove(&file)
            .or_else(|| fs::read_to_string(root.join(&file)).ok());
        let Some(text) = text else {
            errors.push(format!("{file}: can't read it"));
            continue;
        };
        match edit.apply(&text) {
            Ok(after) => {
                edited.insert(file, after);
            }
            Err(e) => {
                errors.push(format!("{file}: {e}"));
                edited.insert(file, text);
            }
        }
    }
    for path in &footprint.owned {
        if !root.join(path).exists() {
            errors.push(format!("{path}: listed as the chain's, and not there"));
        }
    }
    match named(root) {
        Ok(files) => errors.extend(uncovered(&files, &footprint.owned, &edited)),
        Err(e) => errors.push(e),
    }
    if !apply || !errors.is_empty() {
        return errors;
    }
    for (file, text) in &edited {
        if let Err(e) = fs::write(root.join(file), text) {
            errors.push(format!("{file}: {e}"));
        }
    }
    for path in &footprint.owned {
        let full = root.join(path);
        let removed = if full.is_dir() {
            fs::remove_dir_all(&full)
        } else {
            fs::remove_file(&full)
        };
        if let Err(e) = removed {
            errors.push(format!("{path}: {e}"));
        }
    }
    errors
}

/// The files that name a word of the chain.
fn named(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["grep", "-l", "-I", "--untracked", "-E", WORDS])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git grep: {e}"))?;
    // 1 is `git grep`'s way of saying it found nothing.
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(format!(
            "git grep: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().map(str::to_owned).collect())
}

/// Which of `files` would still name the chain once `owned` is gone and
/// `edited` is written, the record of what happened aside.
pub(crate) fn uncovered(
    files: &[String],
    owned: &[String],
    edited: &BTreeMap<String, String>,
) -> Vec<String> {
    let words: Vec<&str> = WORDS.split('|').collect();
    files
        .iter()
        .filter(|file| !HISTORY.iter().any(|kept| file.starts_with(kept)))
        .filter(|file| {
            !owned
                .iter()
                .any(|path| *file == path || file.starts_with(&format!("{path}/")))
        })
        .filter(|file| {
            edited.get(*file).is_none_or(|text| {
                text.lines()
                    .filter(|line| !KEPT.contains(&(file.as_str(), *line)))
                    .any(|line| words.iter().any(|word| line.contains(word)))
            })
        })
        .map(|file| {
            format!(
                "{file} names the sound replacement and tools/sound-parity/footprint.ron doesn't \
                 cover it: add it, so giving up takes it out (ADR-0068)"
            )
        })
        .collect()
}
