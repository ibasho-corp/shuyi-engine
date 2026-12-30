//! A game's copy of the skill pack, in its `.claude/skills/` (ticket 2578):
//! which skills it holds ([`wanted`]), how it differs from this `shuyi`'s
//! pack ([`problems`], `shuyi skills --check`) and writing it again
//! ([`write`], `shuyi skills`).
//!
//! `shuyi new` and `shuyi add` copy the pack once; this keeps the copy
//! current when the game's engine moves. Only the folders named `shuyi-*`
//! are the engine's: any other is the game's own.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use super::{Pack, Skill, is_example, read_files};
use crate::catalog::{self, Catalog, SKILLS};

/// What the name of each of the engine's skills starts with.
const PREFIX: &str = "shuyi-";

/// Whether the game at `game` keeps skills: it has a `.claude/skills/`.
fn keeps_skills(game: &Path) -> bool {
    game.join(SKILLS).is_dir()
}

/// The skills of `pack` the game at `game` holds: every one but a module's,
/// the skill of each module its `Cargo.toml` turns on, and a module's
/// skill whose folder it already has. A `Cargo.toml` that doesn't read, or
/// names no `shuyi`, turns on none.
pub fn wanted<'a>(pack: &'a Pack, catalog: &Catalog, game: &Path) -> Vec<&'a Skill> {
    let on = fs::read_to_string(game.join("Cargo.toml"))
        .ok()
        .and_then(|manifest| catalog::features_on(&manifest).ok())
        .unwrap_or_default();
    pack.skills
        .iter()
        .filter(|skill| {
            !catalog.is_module(&skill.name)
                || on.iter().any(|f| f == catalog::feature_of(&skill.name))
                || game.join(SKILLS).join(&skill.name).is_dir()
        })
        .collect()
}

/// The names of the game's `shuyi-*` skill folders, in order.
fn held(game: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(game.join(SKILLS))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(PREFIX))
        .collect();
    names.sort();
    names
}

/// The files of the game's folder of the skill `name`; none if it has no
/// such folder.
fn files_of(game: &Path, name: &str) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let dir = game.join(SKILLS).join(name);
    let mut files = BTreeMap::new();
    if dir.is_dir() {
        read_files(&dir, &dir, &mut files)?;
    }
    Ok(files)
}

/// Each skill the game wants, as its copy should be: without its worked
/// examples ([`Skill::without_examples`]) when the game's own copy of it
/// says so, or when another of the game's skills says so and this one holds
/// no example file (a skill new to the game); else whole.
fn copies(game: &Path, pack: &Pack, catalog: &Catalog) -> Result<Vec<Skill>, String> {
    let left_out = |name: &str| -> Result<bool, String> {
        let skill = Skill {
            name: name.to_owned(),
            files: files_of(game, name)?,
        };
        Ok(skill.left_out_examples())
    };
    let mut any = false;
    for name in held(game) {
        any |= left_out(&name)?;
    }
    wanted(pack, catalog, game)
        .into_iter()
        .map(|skill| {
            let has_example = files_of(game, &skill.name)?
                .keys()
                .any(|path| is_example(path));
            Ok(if left_out(&skill.name)? || (any && !has_example) {
                skill.without_examples()
            } else {
                skill.clone()
            })
        })
        .collect()
}

/// `bytes` with each `\r\n` made `\n`, if they are text.
fn lf(bytes: &[u8]) -> Vec<u8> {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.replace("\r\n", "\n").into_bytes(),
        Err(_) => bytes.to_vec(),
    }
}

/// Each difference between the skills of the game at `game` and `pack`'s,
/// a line each, `.claude/skills/<skill>/<path>: <what>`, in order. None for
/// a game that keeps no skills. Line endings are no difference.
pub fn problems(game: &Path, pack: &Pack, catalog: &Catalog) -> Vec<String> {
    if !keeps_skills(game) {
        return Vec::new();
    }
    let copies = match copies(game, pack, catalog) {
        Ok(copies) => copies,
        Err(e) => return vec![e],
    };
    let mut problems = Vec::new();
    for copy in copies {
        let name = &copy.name;
        let has = match files_of(game, name) {
            Ok(has) => has,
            Err(e) => {
                problems.push(e);
                continue;
            }
        };
        for (path, bytes) in &copy.files {
            match has.get(path) {
                None => problems.push(format!("{SKILLS}/{name}/{path}: missing")),
                Some(own) if lf(own) != lf(bytes) => {
                    problems.push(format!("{SKILLS}/{name}/{path}: not this shuyi's"));
                }
                Some(_) => {}
            }
        }
        for path in has.keys().filter(|path| !copy.files.contains_key(*path)) {
            problems.push(format!("{SKILLS}/{name}/{path}: not in this shuyi's pack"));
        }
    }
    for name in held(game) {
        if pack.skill(&name).is_none() {
            problems.push(format!(
                "{SKILLS}/{name}/: this shuyi's pack has no such skill"
            ));
        }
    }
    problems.sort();
    problems
}

/// Removes the folder `dir`, if it is there.
fn remove(dir: &Path) -> Result<(), String> {
    if dir.is_dir() {
        fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

/// Writes each skill the game at `game` wants of `pack` into its
/// `.claude/skills/`, over its folder, and removes each `shuyi-*` folder
/// `pack` has no skill of. Returns what it wrote and removed, a line each.
/// A game that keeps no skills is left as it is.
pub fn write(game: &Path, pack: &Pack, catalog: &Catalog) -> Result<String, String> {
    if !keeps_skills(game) {
        return Ok(no_skills());
    }
    // Read whole before the first folder is removed: how each copy is made
    // depends on what the game holds.
    let copies = copies(game, pack, catalog)?;
    let skills = game.join(SKILLS);
    let mut report = String::new();
    for copy in copies {
        let dir = skills.join(&copy.name);
        remove(&dir)?;
        for (path, bytes) in &copy.files {
            let to: PathBuf = dir.join(path);
            let parent = to.parent().unwrap_or(&dir);
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            fs::write(&to, lf(bytes)).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        // Writing to a `String` can't fail.
        let _ = writeln!(report, "skills: wrote {SKILLS}/{}/", copy.name);
    }
    for name in held(game) {
        if pack.skill(&name).is_none() {
            remove(&skills.join(&name))?;
            let _ = writeln!(report, "skills: removed {SKILLS}/{name}/");
        }
    }
    Ok(report)
}

/// The line for a game that keeps no skills.
fn no_skills() -> String {
    format!("skills: this game keeps no skills ({SKILLS} isn't there): nothing to do\n")
}

/// `skills [--check]` on the game at `game`, with the pack this `shuyi`
/// embeds. The exit code is 0 when the copy is written or is this pack's, 1
/// when `--check` finds a difference or a file can't be read or written, 2
/// for wrong arguments.
pub(crate) fn main(game: &Path, args: &[String], command: &str) -> u8 {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => {
            eprintln!("usage: {command} skills [--check]");
            return 2;
        }
    };
    let catalog = match Catalog::embedded() {
        Ok(catalog) => catalog,
        Err(e) => {
            eprintln!("skills: {e}");
            return 1;
        }
    };
    let pack = &catalog.skills;
    if !check {
        return match write(game, pack, &catalog) {
            Ok(report) => {
                print!("{report}");
                0
            }
            Err(e) => {
                eprintln!("skills: {e}");
                1
            }
        };
    }
    if !keeps_skills(game) {
        print!("{}", no_skills());
        return 0;
    }
    let problems = problems(game, pack, &catalog);
    if problems.is_empty() {
        println!("skills: {SKILLS} is this shuyi's pack");
        return 0;
    }
    for problem in &problems {
        eprintln!("{problem}");
    }
    eprintln!(
        "skills: {} difference(s): `{command} skills` writes this shuyi's pack",
        problems.len()
    );
    1
}

#[cfg(test)]
mod tests;
