//! `frame-png --gallery`: a game's states to look at while working, and
//! which of them changed since the last look.
//!
//! `shuyi.ron`'s `gallery` part names each state and holds the `frame-png`
//! arguments that make it, as `shots` does ([`crate::project::Shot`]), but
//! its pictures are kept and checked nowhere: [`draw`] writes
//! `<name>.png` in a folder git ignores ([`OUT_DIR`]) unless told another.
//! The files are the memory: before it writes one, it compares the new
//! pixels with those there, so a picture is [changed](Drawn::changed),
//! [new](Drawn::new) or [the same](Drawn::same), and only the first two
//! are written. With more than one of them, it also writes them on a sheet,
//! `changed.png`, each under its number in the [report](Drawn::report).
//!
//! An entry that fails (its arguments, its target, the game or its file)
//! is [named](Drawn::failed), and the others are still drawn.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::codec::{decode_png, encode_png};
use crate::contract;
use crate::game::{GameOption, GameTools};
use crate::project::{Project, Shot};

use super::kept::{Part, entry_options, first_difference};
use super::{Image, check_at, held_limit, sheet};

/// Where the pictures go unless `--out` says: a folder under `target/`,
/// which git ignores.
pub const OUT_DIR: &str = "target/shuyi/gallery";

/// The most pictures on one sheet of what changed.
pub const SHEET_TILES: usize = 12;

/// The part's name, as the errors give it.
const PART: &str = "shuyi.ron's `gallery`";

/// The first sheet's name; the next are `changed-2`, `changed-3`, ….
const SHEET: &str = "changed";

/// What [`draw`] drew, and how it compares with what was there.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Drawn {
    /// The folder the pictures are in, as given.
    pub out: PathBuf,
    /// The entries whose picture differs from the file that was there.
    pub changed: Vec<String>,
    /// The entries that had no file.
    pub new: Vec<String>,
    /// The entries whose picture is the file's, which is left as it is.
    pub same: Vec<String>,
    /// The entries that failed, each with why.
    pub failed: Vec<(String, String)>,
    /// The sheets of what changed, in [`Drawn::out`], in order.
    pub sheets: Vec<String>,
    /// What the changed and new pictures' summaries warn about, each once.
    pub warnings: Vec<String>,
}

impl Drawn {
    /// What `frame-png` prints of it: how many are the same, in one line,
    /// when nothing changed; else the `changed` and the `new` names (with
    /// their numbers on the sheet, if there is one), the count of the same,
    /// the sheets and the warnings. Nothing when every entry failed.
    pub fn report(&self) -> String {
        let out = self.out.display().to_string();
        let same = self.same.len();
        if self.changed.is_empty() && self.new.is_empty() {
            return if same == 0 {
                String::new()
            } else {
                format!("frame-png: same ({same}) → {out}")
            };
        }
        let mut lines = vec![format!("frame-png: → {out}")];
        let mut number = 0;
        for (group, names) in [("changed", &self.changed), ("new", &self.new)] {
            let listed: Vec<String> = names
                .iter()
                .map(|name| {
                    number += 1;
                    if self.sheets.is_empty() {
                        name.clone()
                    } else {
                        format!("{number} {name}")
                    }
                })
                .collect();
            if !listed.is_empty() {
                lines.push(format!("{group}: {}", listed.join(", ")));
            }
        }
        if same > 0 {
            lines.push(format!("same ({same})"));
        }
        if !self.sheets.is_empty() {
            let sheets: Vec<String> = self
                .sheets
                .iter()
                .map(|sheet| format!("{out}/{sheet}"))
                .collect();
            lines.push(format!("sheet: {}", sheets.join(", ")));
        }
        lines.extend(self.warnings.iter().map(|w| format!("warning: {w}")));
        lines.join("\n")
    }
}

/// Whether `name` may name an entry of `gallery`: a shot's name
/// ([`Shot::check_name`]) that is no sheet's.
///
/// # Errors
/// The name, and why it can't.
pub(crate) fn check_name(name: &str) -> Result<(), String> {
    Shot::check_name(name)?;
    if is_sheet(name) {
        return Err(format!(
            "`{name}` is the name of a sheet of what changed: take another"
        ));
    }
    Ok(())
}

/// Whether `<name>.png` is a sheet of what changed.
fn is_sheet(name: &str) -> bool {
    name == SHEET
        || name
            .strip_prefix("changed-")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `pattern`, a name or a start and `*`, names `name`.
fn matches(pattern: &str, name: &str) -> bool {
    pattern
        .strip_suffix('*')
        .map_or(pattern == name, |start| name.starts_with(start))
}

/// The entries of `gallery` that `only` names, all of them if it is empty,
/// in the part's order (by name).
fn choose<'a>(project: &'a Project, only: &[String]) -> Result<Vec<&'a str>, String> {
    let names: Vec<&str> = project.config.gallery.keys().map(String::as_str).collect();
    if names.is_empty() {
        return Err(format!("{PART} is empty or absent: name a state there"));
    }
    if let Some(unmatched) = only
        .iter()
        .find(|pattern| !names.iter().any(|name| matches(pattern, name)))
    {
        return Err(format!(
            "--only {unmatched}: {PART} has no such entry: it has {}",
            names.join(", ")
        ));
    }
    Ok(names
        .into_iter()
        .filter(|name| only.is_empty() || only.iter().any(|pattern| matches(pattern, name)))
        .collect())
}

/// Draws with `game` each entry of `project`'s `gallery` that `only` names
/// (all if empty; a name, or a start and `*`), into folder `out` (from the
/// project's root, if relative), and says what changed. It removes the
/// sheets of an earlier run, and writes new ones when more than one entry
/// changed or is new. Nothing outside `out` is written.
///
/// # Errors
/// No entry at all, an `only` that names none (with the names there are),
/// or a sheet that can't be removed or written. An entry's own error is
/// kept in [`Drawn::failed`].
pub fn draw(
    project: &Project,
    game: &dyn GameTools,
    only: &[String],
    out: &Path,
) -> Result<Drawn, String> {
    let chosen = choose(project, only)?;
    remove_sheets(&project.root.join(out))?;
    let mut drawn = Drawn {
        out: out.to_path_buf(),
        changed: Vec::new(),
        new: Vec::new(),
        same: Vec::new(),
        failed: Vec::new(),
        sheets: Vec::new(),
        warnings: Vec::new(),
    };
    let (mut changed, mut new) = (Vec::new(), Vec::new());
    let mut warned = Vec::new();
    for name in chosen {
        match draw_entry(project, game, name, out) {
            Ok(Entry::Same) => drawn.same.push(name.to_owned()),
            Ok(Entry::Written {
                was_there,
                image,
                warnings,
            }) => {
                for warning in warnings {
                    if !warned.contains(&warning) {
                        drawn.warnings.push(format!("{name}: {warning}"));
                        warned.push(warning);
                    }
                }
                if was_there {
                    drawn.changed.push(name.to_owned());
                    changed.push(image);
                } else {
                    drawn.new.push(name.to_owned());
                    new.push(image);
                }
            }
            Err(e) => drawn.failed.push((name.to_owned(), e)),
        }
    }
    changed.append(&mut new);
    if changed.len() > 1 {
        drawn.sheets = write_sheets(project, out, &changed)?;
    }
    Ok(drawn)
}

/// What became of one entry.
enum Entry {
    /// Its file holds its picture already.
    Same,
    /// Its picture was written, over a file or not.
    Written {
        was_there: bool,
        image: Image,
        warnings: Vec<String>,
    },
}

/// Draws entry `name`, and writes `<out>/<name>.png` unless it holds the
/// same pixels, however they are compressed.
fn draw_entry(
    project: &Project,
    game: &dyn GameTools,
    name: &str,
    out: &Path,
) -> Result<Entry, String> {
    let shown = out.display().to_string();
    let options: &[GameOption] = game.frame_options();
    let part = Part {
        name: PART,
        folder: &shown,
        one: "a gallery entry",
        root: "",
        entries: &project.config.gallery,
    };
    let mut options = entry_options(&part, name, options)?;
    // Its files to drop are the project's, wherever the tools run.
    options.script = check_at(&options.script, &project.root)?;
    let target = match options.target.as_deref() {
        None => None,
        Some(id) => Some(
            contract::target::profile(&project.config, &project.root, id)
                .map_err(|(_, e)| e)?
                .profile,
        ),
    };
    let shot = super::frame_of(&options, game, target.as_ref())?;
    let path = project.root.join(&options.out);
    let was_there = match fs::read(&path) {
        Ok(bytes) => {
            if holds(&bytes, &shot.image) {
                return Ok(Entry::Same);
            }
            true
        }
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let png = encode_png(shot.image.width, shot.image.height, &shot.image.rgba)?;
    super::write(&project.root, &options.out, &png)?;
    let warnings = [shot.warning, held_limit(&options.script)]
        .into_iter()
        .flatten()
        .collect();
    Ok(Entry::Written {
        was_there,
        image: shot.image,
        warnings,
    })
}

/// Whether the PNG of `bytes` is `want`, pixel for pixel.
fn holds(bytes: &[u8], want: &Image) -> bool {
    decode_png(bytes).is_ok_and(|(width, height, rgba)| {
        let have = Image {
            width,
            height,
            rgba,
        };
        (width, height) == (want.width, want.height) && first_difference(&have, want).is_none()
    })
}

/// Removes every sheet of an earlier run from folder `dir`, if it is there.
fn remove_sheets(dir: &Path) -> Result<(), String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let file = entry.file_name().to_string_lossy().into_owned();
        if file.strip_suffix(".png").is_some_and(is_sheet) {
            let path = entry.path();
            fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// Writes `images`, numbered from 1, on sheets of [`SHEET_TILES`] in folder
/// `out`; returns their files' names.
fn write_sheets(project: &Project, out: &Path, images: &[Image]) -> Result<Vec<String>, String> {
    let tiles: Vec<(&Image, String)> = (1_usize..)
        .zip(images)
        .map(|(number, image)| (image, number.to_string()))
        .collect();
    (1_usize..)
        .zip(tiles.chunks(SHEET_TILES))
        .map(|(page, tiles)| {
            let file = if page == 1 {
                format!("{SHEET}.png")
            } else {
                format!("{SHEET}-{page}.png")
            };
            let sheet = sheet::lay(tiles, None).map_err(|e| format!("{file}: {e}"))?;
            let png = encode_png(sheet.width, sheet.height, &sheet.rgba)?;
            super::write(&project.root, &out.join(&file), &png)?;
            Ok(file)
        })
        .collect()
}

#[cfg(test)]
mod tests;
