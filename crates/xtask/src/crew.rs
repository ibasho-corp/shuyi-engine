//! `cargo xtask crew [--check]` and `cargo xtask crew-pin --check`: the
//! engine pins a Shuyi Crew revision (ticket 3772, ADR-0214 §3).
//!
//! - [`PIN`], at the root, holds one full commit of Shuyi Crew's repository
//!   and a newline. Projects that pin the engine read it too, so its path and
//!   form are a promise (`docs/crew-pins.md`).
//! - `crew` installs the pinned `shuyi-crew` into `target/shuyi-crew/<rev>/`
//!   with `cargo install --locked --git … --rev <rev>`, once per revision,
//!   and prints the program's path on stdout, alone, for a script to take.
//!   `--check` installs nothing: it fails unless the install at the pin is
//!   there and is the pin's, as cargo recorded it in `.crates.toml`.
//! - `crew-pin --check` holds the ledger, [`LEDGER`], to the pin
//!   ([`ledger`]).
//!
//! There is no Cargo edge to Shuyi Crew while the pin is a revision: its
//! dependencies never enter the engine's lock, and `check-siblings` fails a
//! manifest naming its packages. Once Shuyi Crew ships versions the pin is a
//! version in `crates/xtask/Cargo.toml` and this goes (3775).

pub mod ledger;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The pin, from the repository's root.
pub const PIN: &str = "shuyi-crew.rev";

/// The ledger of pin moves, from the repository's root.
pub const LEDGER: &str = "docs/crew-pins.md";

/// Shuyi Crew's repository, which `crew` installs from.
pub const GIT: &str = "https://github.com/ibasho-corp/shuyi-crew";

/// The package `crew` installs, and its program's name.
const PACKAGE: &str = "shuyi-crew";

/// Where the installs go, one folder per revision, from the root.
const INSTALLS: &str = "target/shuyi-crew";

/// [`INSTALLS`] under `root`, joined part by part.
fn installs(root: &Path) -> PathBuf {
    INSTALLS
        .split('/')
        .fold(root.to_path_buf(), |path, part| path.join(part))
}

/// The commit `text` (a pin file's content) holds: 40 lowercase hex digits
/// and a newline, nothing else. A CRLF ending is read as a newline.
pub fn read_pin(text: &str) -> Result<String, String> {
    let Some(rev) = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
    else {
        return Err(format!("{PIN} must end with a newline"));
    };
    if rev.len() == 40 && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        Ok(rev.to_owned())
    } else {
        Err(format!(
            "{PIN} must hold one full commit of {GIT} (40 lowercase hex digits) and a newline, \
             not `{}`",
            rev.trim()
        ))
    }
}

/// The pinned commit of the repository at `root`.
pub fn pin(root: &Path) -> Result<String, String> {
    let text = fs::read_to_string(root.join(PIN)).map_err(|e| format!("{PIN}: {e}"))?;
    read_pin(&text)
}

/// The folder `cargo install --root` gets for `rev`.
pub fn install_root(root: &Path, rev: &str) -> PathBuf {
    installs(root).join(rev)
}

/// The installed program for `rev`.
pub fn program(root: &Path, rev: &str) -> PathBuf {
    install_root(root, rev)
        .join("bin")
        .join(format!("{PACKAGE}{}", std::env::consts::EXE_SUFFIX))
}

/// The commit cargo recorded installing `shuyi-crew` from, in an install
/// root's `.crates.toml`: its key reads `"shuyi-crew 0.1.0
/// (git+<url>?rev=<rev>#<commit>)"`.
pub fn installed_commit(crates_toml: &str) -> Option<String> {
    crates_toml.lines().find_map(|line| {
        let key = line.trim().strip_prefix('"')?;
        let rest = key.strip_prefix(PACKAGE)?.strip_prefix(' ')?;
        let (_, after) = rest.rsplit_once('#')?;
        let (commit, _) = after.split_once(')')?;
        Some(commit.to_owned())
    })
}

/// Whether the install for `pin` is the pin's: `program` says whether its
/// program is there, `crates_toml` is its root's `.crates.toml` if any, and
/// `others` the revisions installed beside it. `Err` says what's wrong and
/// what to run.
pub fn compare(
    pin: &str,
    program: bool,
    crates_toml: Option<&str>,
    others: &[String],
) -> Result<(), String> {
    let short = &pin[..8.min(pin.len())];
    let fix = "run `cargo xtask crew`";
    if !program {
        let installed = if others.is_empty() {
            "none is installed".to_owned()
        } else {
            let others: Vec<&str> = others.iter().map(|o| &o[..8.min(o.len())]).collect();
            format!("installed: {}", others.join(", "))
        };
        return Err(format!(
            "the pinned Shuyi Crew ({short}, {PIN}) is not installed ({installed}): {fix}"
        ));
    }
    match crates_toml.and_then(installed_commit) {
        Some(commit) if commit == pin => Ok(()),
        Some(commit) => Err(format!(
            "{INSTALLS}/{pin}/ holds Shuyi Crew {commit}, not the pin {short}: {fix}"
        )),
        None => Err(format!(
            "{INSTALLS}/{pin}/ has no record of what cargo installed there: {fix}"
        )),
    }
}

/// [`compare`] on the install for `pin` under `root`, as it is on disk.
pub fn check(root: &Path, pin: &str) -> Result<(), String> {
    let crates_toml = fs::read_to_string(install_root(root, pin).join(".crates.toml")).ok();
    let others: Vec<String> = fs::read_dir(installs(root)).map_or_default(|dir| {
        let mut names: Vec<String> = dir
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name != pin)
            .collect();
        names.sort();
        names
    });
    compare(
        pin,
        program(root, pin).is_file(),
        crates_toml.as_deref(),
        &others,
    )
}

/// Installs `shuyi-crew` at `rev` from the repository `git` under `root`,
/// unless [`check`] passes already. Returns the program's path and whether
/// it installed anything.
pub fn install(root: &Path, rev: &str, git: &str) -> Result<(PathBuf, bool), String> {
    let program = program(root, rev);
    if check(root, rev).is_ok() {
        return Ok((program, false));
    }
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let into = install_root(root, rev);
    // `--force`: a folder left by an interrupted or a wrong install is
    // replaced, not refused.
    let status = Command::new(cargo)
        .args([
            "install", "--locked", "--force", "--git", git, "--rev", rev, "--root",
        ])
        .arg(&into)
        .arg(PACKAGE)
        .current_dir(root)
        .status()
        .map_err(|e| format!("cargo install did not run ({e})"))?;
    if !status.success() {
        return Err(format!(
            "cargo install of {PACKAGE} at {rev} from {git} failed ({status})"
        ));
    }
    check(root, rev)?;
    Ok((program, true))
}

/// What `crew` was asked.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub check: bool,
}

impl Options {
    /// `[--check]`; `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        match args {
            [] => Some(Options { check: false }),
            [flag] if flag == "--check" => Some(Options { check: true }),
            _ => None,
        }
    }
}

/// `crew` on the repository at `root`: the program's path (printed by the
/// caller), or the errors.
pub fn run(root: &Path, options: &Options) -> Result<PathBuf, String> {
    let rev = pin(root)?;
    if options.check {
        check(root, &rev)?;
        return Ok(program(root, &rev));
    }
    let (program, installed) = install(root, &rev, GIT)?;
    if installed {
        eprintln!("crew: installed Shuyi Crew {rev}");
    } else {
        eprintln!("crew: Shuyi Crew {rev} is installed already");
    }
    Ok(program)
}

/// `crew-pin --check` on the repository at `root`: the ledger against the
/// pin and the tickets.
pub fn check_ledger(root: &Path) -> Vec<String> {
    let rev = match pin(root) {
        Ok(rev) => rev,
        Err(e) => return vec![e],
    };
    let text = match fs::read_to_string(root.join(LEDGER)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{LEDGER}: {e}")],
    };
    let tickets = ticket_ids(root);
    ledger::check(&text, &rev, &|id| tickets.iter().any(|t| t == id))
        .into_iter()
        .map(|e| format!("{LEDGER}: {e}"))
        .collect()
}

/// The files a Crew pin PR changes without a row naming them: the pin, the
/// profile and the ledger.
const PIN_FILES: &[&str] = &[PIN, "shuyi-crew.ron", LEDGER];

/// Reads a file as the PR's base has it: `Ok(None)` when the base has no
/// such file, `Err` when git couldn't say.
pub type AtBase<'a> = &'a dyn Fn(&str) -> Result<Option<String>, String>;

/// The errors of any PR that `changed` the ledger, whatever its kind (a
/// ticket that breaks a command moves the pin in its own PR): the base's
/// sections are kept as they were, and one move is added, from the base's
/// pin.
pub fn check_ledger_kept(root: &Path, changed: &[String], at_base: AtBase<'_>) -> Vec<String> {
    if !changed.iter().any(|file| file == LEDGER) {
        return Vec::new();
    }
    let text = match fs::read_to_string(root.join(LEDGER)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{LEDGER}: {e}")],
    };
    match at_base(LEDGER) {
        Ok(Some(base)) => ledger::check_kept(&base, &text)
            .into_iter()
            .map(|e| format!("{LEDGER}: {e}"))
            .collect(),
        Ok(None) => Vec::new(),
        Err(e) => vec![format!("{LEDGER}: the base's ledger couldn't be read: {e}")],
    }
}

/// The errors of a `Crew pin: <from> → <to>` PR on the repository at
/// `root`, which `changed` these files; `at_base` reads a file as the base
/// has it. The ledger's last section is that move ([`check_ledger_kept`]
/// holds the rest), and each file but [`PIN_FILES`] is a fix one of its
/// `fixed:` rows names in backticks, or the ticket a row adopts, new in
/// this PR: the PR carries nothing a ticket should.
pub fn check_pin_pr(
    root: &Path,
    from: &str,
    to: &str,
    changed: &[String],
    at_base: AtBase<'_>,
) -> Vec<String> {
    let text = match fs::read_to_string(root.join(LEDGER)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{LEDGER}: {e}")],
    };
    let mut errors: Vec<String> = ledger::check_title(&text, from, to)
        .into_iter()
        .map(|e| format!("{LEDGER}: {e}"))
        .collect();
    let fixed = ledger::fixed_paths(&text);
    let adopted = ledger::adopted(&text);
    // The ticket an `adopt → NNNN` row names, `tickets/open/NNNN-….md`,
    // written in this PR: an open ticket that was there is edited as any
    // ticket is, in a ticket-only PR.
    let adopted_name = |file: &str| {
        file.strip_prefix("tickets/open/")
            .filter(|name| {
                !name.contains('/') && Path::new(name).extension().is_some_and(|e| e == "md")
            })
            .and_then(|name| name.split_once('-'))
            .is_some_and(|(id, _)| adopted.iter().any(|a| a == id))
    };
    for file in changed {
        if PIN_FILES.contains(&file.as_str()) || fixed.iter().any(|path| path == file) {
            continue;
        }
        if adopted_name(file) {
            match at_base(file) {
                Ok(None) => continue,
                Ok(Some(_)) => {}
                Err(e) => {
                    errors.push(format!("`{file}`: the base couldn't be read: {e}"));
                    continue;
                }
            }
        }
        errors.push(format!(
            "a Crew pin PR changes `{file}`, which no `fixed:` row of {LEDGER}'s last section \
             names: name it in the row of the Shuyi Crew PR it answers, or make it a ticket's \
             work"
        ));
    }
    errors
}

/// The ids of every ticket, open or done (the first four characters of each
/// file name in `tickets/open/` and `tickets/done/`), and those that moved
/// to a sibling (`tools/moved-tickets.ron`), but a retired one: an old
/// `adopt → NNNN` still names a ticket that moved.
fn ticket_ids(root: &Path) -> Vec<String> {
    let mut ids: Vec<String> = ["tickets/open", "tickets/done"]
        .iter()
        .filter_map(|dir| fs::read_dir(root.join(dir)).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter_map(|name| name.get(..4).map(str::to_owned))
        .collect();
    ids.extend(moved_ids(
        &crate::tickets::read_moved(root).unwrap_or_default(),
    ));
    ids
}

/// The ids of `moved` that went to a sibling, where their tickets live on;
/// not a retired one, which went nowhere and so has no one to take a PR up.
fn moved_ids(moved: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    moved
        .iter()
        .filter(|(_, sibling)| sibling.as_str() != "retired")
        .map(|(id, _)| id.clone())
        .collect()
}
