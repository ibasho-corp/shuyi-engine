//! The pin files of the changes in flight ([`PrivateAssets::pin_dir`]), so
//! two pull requests never edit one pin line.
//!
//! [`PrivateAssets::pin_file`] is the **base**: it only moves forward, to a
//! commit on the private repository's `main`. A change in flight adds its
//! own `<pin_dir>/<branch>.rev`, which names the head of its private branch
//! (`--add`). The **effective pin**, what every build reads, is the base
//! merged with each pin file in file-name order ([`resolve`]). Once a
//! change is on the private `main`, `--fold` moves the base past it and
//! deletes its file. `--check` holds the rules.
//!
//! The order, the checks and the fold ask a [`History`], so they are tested
//! without git.

use std::fs;
use std::path::{Path, PathBuf};

use super::{git, git_with, no_access, parse_pin, put_at, read_pin, ready_to_pin};
use crate::project::PrivateAssets;

#[cfg(test)]
mod tests;

/// The private repository's `main`, as the checkout knows it.
const MAIN: &str = "origin/main";

/// Who makes the merges of the effective pin, and when: always the same,
/// so the same pins give the same commit on every machine.
const MERGER: [(&str, &str); 6] = [
    ("GIT_AUTHOR_NAME", "shuyi"),
    ("GIT_AUTHOR_EMAIL", "shuyi@localhost"),
    ("GIT_AUTHOR_DATE", "2000-01-01T00:00:00+0000"),
    ("GIT_COMMITTER_NAME", "shuyi"),
    ("GIT_COMMITTER_EMAIL", "shuyi@localhost"),
    ("GIT_COMMITTER_DATE", "2000-01-01T00:00:00+0000"),
];

/// What `private-assets` does with pin files, by its flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    /// Write the checkout's branch head into the branch's pin file.
    Add,
    /// Put the checkout that is there at the effective pin.
    Resolve,
    /// Hold the base pin and the pin files to their rules.
    Check {
        /// The ref whose merge base with `HEAD` has the old base pin.
        base: String,
    },
    /// Move the base past the pin files on the private `main`, and delete
    /// them.
    Fold,
}

/// The step `args` ask for; `None` when they ask for none, or the project
/// has no pin files.
pub(crate) fn parse(rules: &PrivateAssets, args: &[String]) -> Option<Step> {
    rules.pin_dir.as_ref()?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let check = |base: &str| Step::Check {
        base: base.to_owned(),
    };
    match args[..] {
        ["--add"] => Some(Step::Add),
        ["--resolve"] => Some(Step::Resolve),
        ["--fold"] => Some(Step::Fold),
        ["--check"] => Some(check(MAIN)),
        ["--check", "--base", base] => Some(check(base)),
        _ => None,
    }
}

/// Runs `step` in the project at `root`: what to print, or why it failed.
pub(crate) fn run(
    rules: &PrivateAssets,
    command: &str,
    root: &Path,
    step: &Step,
) -> Result<String, String> {
    match step {
        Step::Add => add(rules, command, root),
        Step::Resolve => {
            let checkout = checkout(rules, command, root)?;
            // What is here may do: offline, or in CI with no key left.
            let _ = git(&checkout, &["fetch", "--quiet", "origin"]);
            let base = read_pin(rules, root)?;
            let pins = read(rules, root)?;
            let at = resolve(rules, command, &checkout, &base, &pins)?;
            let with = made_of(&base, &pins);
            Ok(format!("{}/ is at {at}{with}", rules.checkout))
        }
        Step::Check { base } => check(rules, command, root, base),
        Step::Fold => fold(rules, command, root),
    }
}

/// A change's own pin file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pin {
    /// Its path in the project (`private.d/<branch>.rev`).
    file: String,
    /// The private branch it is named after.
    branch: String,
    /// The commit it names.
    commit: String,
}

/// What an effective pin was made of, for a summary: nothing with no pin
/// files.
pub(super) fn made_of(base: &str, pins: &[Pin]) -> String {
    if pins.is_empty() {
        return String::new();
    }
    let files: Vec<&str> = pins.iter().map(|pin| pin.file.as_str()).collect();
    format!("; the base pin {base} with {}", files.join(", "))
}

/// The pin files of the project at `root`, in file-name order: none when
/// the project has no folder for them, or it isn't there.
pub(super) fn read(rules: &PrivateAssets, root: &Path) -> Result<Vec<Pin>, String> {
    let Some(dir) = &rules.pin_dir else {
        return Ok(Vec::new());
    };
    let entries = match fs::read_dir(root.join(dir)) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{dir}: {e}")),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{dir}: {e}"))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    // A `.gitkeep` is no pin.
    names.retain(|name| !name.starts_with('.'));
    names.sort_unstable();
    names
        .into_iter()
        .map(|name| {
            let file = format!("{dir}/{name}");
            let Some(branch) = name.strip_suffix(".rev") else {
                return Err(format!("{file}: {dir}/ holds only <branch>.rev pin files"));
            };
            let text = fs::read_to_string(root.join(&file)).map_err(|e| format!("{file}: {e}"))?;
            Ok(Pin {
                commit: parse_pin(&file, &text)?,
                branch: branch.to_owned(),
                file,
            })
        })
        .collect()
}

/// A commit of the private `main`'s own line, and what it brought there.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Landing {
    /// The commit.
    commit: String,
    /// The commits that `main` holds since it, clean merges left out: they
    /// change nothing of their own.
    brought: Vec<String>,
}

/// What the private repository's history says.
trait History {
    /// Whether `old` is `new` or one of its ancestors; `None` when either
    /// isn't in the history.
    fn is_ancestor(&self, old: &str, new: &str) -> Option<bool>;
    /// The commit the private branch `name` is at, if there is one.
    fn branch_head(&self, name: &str) -> Option<String>;
    /// `main`'s own line after `base`, oldest first.
    fn landings(&self, base: &str) -> Result<Vec<Landing>, String>;

    /// Whether `commit` is on the private `main`.
    fn on_main(&self, commit: &str) -> bool {
        self.is_ancestor(commit, MAIN) == Some(true)
    }
}

/// The history of the private checkout.
struct Git<'a>(&'a Path);

impl Git<'_> {
    fn has(&self, commit: &str) -> bool {
        git(self.0, &["cat-file", "-e", &format!("{commit}^{{commit}}")]).is_ok()
    }

    /// The commits of `rows` (`rev-list --parents`) but the clean merges of
    /// two parents. A merge whose files aren't what git's own merge gives,
    /// by a conflict resolved or a change added, holds something of its own.
    fn changing(&self, rows: &str) -> Result<Vec<String>, String> {
        let mut changing = Vec::new();
        for row in rows.lines() {
            let commits: Vec<&str> = row.split_whitespace().collect();
            let Some(commit) = commits.first() else {
                continue;
            };
            let clean = commits.len() == 3 && {
                let show = ["show", "--remerge-diff", "--name-only", "--format=", commit];
                git(self.0, &show)?.is_empty()
            };
            if !clean {
                changing.push((*commit).to_owned());
            }
        }
        Ok(changing)
    }
}

impl History for Git<'_> {
    fn is_ancestor(&self, old: &str, new: &str) -> Option<bool> {
        (self.has(old) && self.has(new))
            .then(|| git(self.0, &["merge-base", "--is-ancestor", old, new]).is_ok())
    }

    fn branch_head(&self, name: &str) -> Option<String> {
        let name = format!("refs/remotes/origin/{name}^{{commit}}");
        git(self.0, &["rev-parse", "--verify", "--quiet", &name]).ok()
    }

    fn landings(&self, base: &str) -> Result<Vec<Landing>, String> {
        let range = format!("{base}..{MAIN}");
        let line = ["rev-list", "--first-parent", "--reverse", "--parents"];
        let line = git(self.0, &[&line[..], &[&range]].concat())?;
        let not_base = format!("^{base}");
        let mut landings = Vec::new();
        for row in line.lines() {
            let commits: Vec<&str> = row.split_whitespace().collect();
            let (commit, brought) = match commits[..] {
                [commit, before, _, ..] => {
                    let not_before = format!("^{before}");
                    let new = ["rev-list", "--parents", commit, &not_before, &not_base];
                    let new = git(self.0, &new)?;
                    (commit, self.changing(&new)?)
                }
                [commit, ..] => (commit, vec![commit.to_owned()]),
                [] => continue,
            };
            landings.push(Landing {
                commit: commit.to_owned(),
                brought,
            });
        }
        Ok(landings)
    }
}

/// The base merged with each pin, in the order given: a pin the result
/// holds already is skipped, one that comes after it is taken as it is, and
/// `merge` makes the commit of any other from the result so far.
fn merged(
    base: &str,
    pins: &[Pin],
    history: &impl History,
    mut merge: impl FnMut(&str, &Pin) -> Result<String, String>,
) -> Result<String, String> {
    let mut at = base.to_owned();
    for pin in pins {
        if history.is_ancestor(&pin.commit, &at) == Some(true) {
            continue;
        }
        at = if history.is_ancestor(&at, &pin.commit) == Some(true) {
            pin.commit.clone()
        } else {
            merge(&at, pin)?
        };
    }
    Ok(at)
}

/// Puts the checkout at the effective pin, and returns its commit. A
/// checkout already there is left as it is, on its branch if any.
pub(super) fn resolve(
    rules: &PrivateAssets,
    command: &str,
    checkout: &Path,
    base: &str,
    pins: &[Pin],
) -> Result<String, String> {
    let name = &rules.checkout;
    let history = Git(checkout);
    let base_pin = (rules.pin_file.as_str(), base);
    let named = pins.iter().map(|p| (p.file.as_str(), p.commit.as_str()));
    for (file, commit) in std::iter::once(base_pin).chain(named) {
        if !history.has(commit) {
            // On no branch: a branch deleted, or pushed anew.
            let _ = git(checkout, &["fetch", "--quiet", "origin", commit]);
        }
        if !history.has(commit) {
            return Err(format!(
                "{file} names {commit}, which isn't in the private repository: push its \
                 branch there first"
            ));
        }
    }

    // Each merge made here names all the pins, so a second run knows the
    // checkout is there already and rebuilds nothing. A merge's message
    // names its branch, so the mark does too.
    let named = pins.iter().map(|p| format!("{}={}", p.branch, p.commit));
    let mark = format!("Shuyi-Pins: {base} {}", named.collect::<Vec<_>>().join(" "));
    let fresh = git(checkout, &["ls-files"])?.is_empty();
    if !fresh {
        let head = git(checkout, &["rev-parse", "HEAD"])?;
        let said = git(checkout, &["log", "-1", "--format=%B"])?;
        let holds = |pin: &Pin| history.is_ancestor(&pin.commit, &head) == Some(true);
        if said.lines().any(|line| line == mark) && pins.iter().all(holds) {
            return Ok(head);
        }
    }
    // Where a conflict puts the checkout back.
    let was = if fresh {
        base.to_owned()
    } else {
        git(checkout, &["symbolic-ref", "--quiet", "--short", "HEAD"])
            .or_else(|_| git(checkout, &["rev-parse", "HEAD"]))?
    };

    let mut clean = fresh;
    let at = merged(base, pins, &history, |at, pin| {
        if !clean {
            let changes = git(checkout, &["status", "--porcelain", "--untracked-files=no"])?;
            if !changes.is_empty() {
                return Err(format!(
                    "{name}/ has changes that aren't committed:\n{changes}\n\
                     commit and push them, then run this again"
                ));
            }
            clean = true;
        }
        git(checkout, &["checkout", "--quiet", "--detach", at])?;
        let said = format!("Merge the pin of {}\n\n{mark}", pin.branch);
        let merge = ["-c", "commit.gpgsign=false", "merge", "--quiet", "--no-ff"];
        let plain = ["--no-log", "--no-signoff", "-m", &said, &pin.commit];
        if let Err(e) = git_with(checkout, &[&merge[..], &plain[..]].concat(), &MERGER) {
            let files = git(checkout, &["diff", "--name-only", "--diff-filter=U"])?;
            let _ = git(checkout, &["merge", "--abort"]);
            git(checkout, &["checkout", "--quiet", &was, "--"])?;
            if files.is_empty() {
                return Err(format!(
                    "can't merge {} in {name}/\n  git said: {e}",
                    pin.file
                ));
            }
            return Err(format!(
                "{} conflicts with the base pin or a pin file before it, in:\n  {}\n\
                 on the private branch {}, merge the commit it conflicts with (that pin \
                 file's, or {}'s), commit and push, then run `{command} private-assets --add` \
                 and commit the pin file",
                pin.file,
                files.replace('\n', "\n  "),
                pin.branch,
                rules.pin_file
            ));
        }
        git(checkout, &["rev-parse", "HEAD"])
    })?;
    put_at(checkout, name, &at)?;
    Ok(at)
}

/// The private checkout, or the command that makes it.
fn checkout(rules: &PrivateAssets, command: &str, root: &Path) -> Result<PathBuf, String> {
    let checkout = root.join(&rules.checkout);
    if !checkout.join(".git").exists() {
        return Err(format!(
            "{}/ isn't there: run `{command} private-assets` first",
            rules.checkout
        ));
    }
    Ok(checkout)
}

/// Writes the head of the checkout's branch into the branch's pin file,
/// once it is pushed. Refuses what `--pin` does: a change not committed, a
/// file with no credit.
fn add(rules: &PrivateAssets, command: &str, root: &Path) -> Result<String, String> {
    let dir = rules.pin_dir.as_deref().unwrap_or_default();
    let name = &rules.checkout;
    let checkout = ready_to_pin(rules, command, root)?;
    let branch = git(&checkout, &["symbolic-ref", "--quiet", "--short", "HEAD"]).map_err(|_| {
        format!(
            "{name}/ is on no branch: switch to this change's private branch \
             (`git -C {name} switch <branch>`), then run this again"
        )
    })?;
    if branch == "main" || branch.contains('/') {
        return Err(format!(
            "{name}/ is on `{branch}`: a pin file is named after a change's own private \
             branch, not main and with no `/`"
        ));
    }
    // Pruned: a branch deleted there pins nothing.
    git(&checkout, &["fetch", "--quiet", "--prune", "origin"])
        .map_err(|e| no_access(rules, &rules.url, &e))?;
    let history = Git(&checkout);
    let head = git(&checkout, &["rev-parse", "HEAD"])?;
    if history.branch_head(&branch).as_deref() != Some(&head) {
        return Err(format!(
            "commit {head} isn't pushed as the private branch {branch}: run \
             `git -C {name} push origin HEAD:refs/heads/{branch}`, then this again"
        ));
    }
    let base = read_pin(rules, root)?;
    if history.is_ancestor(&head, &base) == Some(true) {
        return Err(format!(
            "commit {head} is in the base pin {base} already: nothing to pin"
        ));
    }
    let file = format!("{dir}/{branch}.rev");
    fs::create_dir_all(root.join(dir)).map_err(|e| format!("{dir}: {e}"))?;
    fs::write(root.join(&file), format!("{head}\n")).map_err(|e| format!("{file}: {e}"))?;
    Ok(format!(
        "{file} now names {head}: commit it with your change, and leave {} alone",
        rules.pin_file
    ))
}

/// Whether the base pin may move from `old` to `new`: a note, if there is
/// something to say, or why not.
fn judge_base(
    rules: &PrivateAssets,
    old: Option<&str>,
    new: &str,
    history: &impl History,
) -> Result<Option<String>, String> {
    let file = &rules.pin_file;
    if old == Some(new) {
        return Ok(None);
    }
    let use_a_pin_file = "a change in flight leaves it alone and adds its own pin file \
                          (`private-assets --add`)";
    match history.is_ancestor(new, MAIN) {
        None => {
            return Err(format!(
                "{file} names {new}, which isn't in the private checkout's history: fetch \
                 all of it"
            ));
        }
        Some(false) => {
            return Err(format!(
                "{file} names {new}, which isn't on the private repository's main: \
                 {use_a_pin_file}"
            ));
        }
        Some(true) => {}
    }
    match old {
        None => Ok(Some(format!("{file} has its first pin, {new}"))),
        // The old one broke the rule: ancestry can't tell forward from back.
        Some(old) if !history.on_main(old) => Ok(Some(format!(
            "{file} moves to {new} from {old}, which isn't on the private main: taken as a \
             repair"
        ))),
        Some(old) if history.is_ancestor(old, new) == Some(true) => {
            Ok(Some(format!("{file} moves forward, {old} to {new}")))
        }
        Some(old) => Err(format!(
            "{file} moves back: {new} doesn't come after {old}, so the files between them \
             would be lost. Put it back: {use_a_pin_file}"
        )),
    }
}

/// Whether `pin` may stand beside the base pin `base`: a note, if there is
/// something to say, or why not.
fn judge_pin(base: &str, pin: &Pin, history: &impl History) -> Result<Option<String>, String> {
    let Pin {
        file,
        branch,
        commit,
    } = pin;
    match history.is_ancestor(commit, base) {
        None => {
            return Err(format!(
                "{file} names {commit}, which isn't in the private checkout's history: push \
                 its branch, and fetch"
            ));
        }
        Some(true) => {
            return Err(format!(
                "{file} names {commit}, which the base pin {base} holds already: delete the \
                 file"
            ));
        }
        Some(false) => {}
    }
    match history.branch_head(branch) {
        Some(head) if head == *commit => Ok(None),
        Some(head) if history.is_ancestor(commit, &head) == Some(true) => Ok(Some(format!(
            "{file} names {commit}, and its branch has moved on to {head}: `private-assets \
             --add` pins that"
        ))),
        // Its branch may be deleted, or begun again, once it is merged.
        _ if history.on_main(commit) => Ok(Some(format!(
            "{file} is on the private main: `private-assets --fold` takes it"
        ))),
        Some(_) => Err(format!(
            "{file} names {commit}, which isn't on the private branch {branch}: a pin file \
             names its own branch's head (`private-assets --add`)"
        )),
        None => Err(format!(
            "{file}: the private repository has no branch {branch}: a pin file is named \
             after its own branch (`private-assets --add`)"
        )),
    }
}

/// The base pin at the merge base of `base` and `HEAD`, the one this branch
/// started from: `None` when it had none yet.
fn old_pin(rules: &PrivateAssets, root: &Path, base: &str) -> Result<Option<String>, String> {
    let from = git(root, &["merge-base", base, "HEAD"]).map_err(|e| {
        let shallow = git(root, &["rev-parse", "--is-shallow-repository"]);
        if shallow.as_deref() == Ok("true") {
            format!(
                "no merge base of {base} and HEAD in this shallow checkout: fetch more of \
                 its history (`git fetch --unshallow origin`, or `fetch-depth: 0` in CI)"
            )
        } else if e.is_empty() {
            format!("{base} and HEAD have no merge base")
        } else {
            format!("can't compare with {base}\n  git said: {e}")
        }
    })?;
    let file = &rules.pin_file;
    if git(root, &["ls-tree", &from, "--", file])?.is_empty() {
        return Ok(None);
    }
    let text = git(root, &["show", &format!("{from}:./{file}")])?;
    if text.is_empty() {
        return Ok(None);
    }
    parse_pin(&format!("{file} at {from}"), &text).map(Some)
}

/// Holds the base pin and every pin file to their rules.
fn check(rules: &PrivateAssets, command: &str, root: &Path, base: &str) -> Result<String, String> {
    let old = old_pin(rules, root, base)?;
    let new = read_pin(rules, root)?;
    let pins = read(rules, root)?;
    let mut said = Vec::new();
    if old.as_ref() != Some(&new) || !pins.is_empty() {
        let checkout = checkout(rules, command, root)?;
        // Branches move and go; CI has no key left here, and its checkout is
        // new.
        let _ = git(&checkout, &["fetch", "--quiet", "--prune", "origin"]);
        let history = Git(&checkout);
        said.extend(judge_base(rules, old.as_deref(), &new, &history)?);
        for pin in &pins {
            said.extend(judge_pin(&new, pin, &history)?);
        }
    }
    let count = pins.len();
    said.push(format!(
        "{} and {count} pin file(s) are right",
        rules.pin_file
    ));
    Ok(said.join("\n"))
}

/// What a fold does.
#[derive(Debug, PartialEq, Eq)]
struct Folded {
    /// The base pin after it.
    base: String,
    /// The commit of the private `main` it stops before, if any: one no pin
    /// file here holds.
    stops_at: Option<String>,
}

/// How far the base may move: along the private `main`, as long as every
/// commit there came with one of `pins`. A commit no pin file of this
/// project names is a change its `main` may not have the code for.
fn folded(base: &str, pins: &[Pin], history: &impl History) -> Result<Folded, String> {
    let mut to = base.to_owned();
    for landing in history.landings(base)? {
        let stranger = landing.brought.iter().find(|commit| {
            !pins
                .iter()
                .any(|pin| history.is_ancestor(commit, &pin.commit) == Some(true))
        });
        if let Some(stranger) = stranger {
            return Ok(Folded {
                base: to,
                stops_at: Some(stranger.clone()),
            });
        }
        if history.is_ancestor(base, &landing.commit) == Some(true) {
            to = landing.commit;
        }
    }
    Ok(Folded {
        base: to,
        stops_at: None,
    })
}

/// Moves the base pin past the pin files that are on the private `main`,
/// and deletes them.
fn fold(rules: &PrivateAssets, command: &str, root: &Path) -> Result<String, String> {
    let file = &rules.pin_file;
    let pins = read(rules, root)?;
    if pins.is_empty() {
        return Ok("no pin files: nothing to fold".to_owned());
    }
    let base = read_pin(rules, root)?;
    let checkout = checkout(rules, command, root)?;
    // A stale checkout folds less, never wrong.
    let _ = git(&checkout, &["fetch", "--quiet", "origin"]);
    let history = Git(&checkout);
    if !history.on_main(&base) {
        return Err(format!(
            "{file} names {base}, which isn't on the private repository's main"
        ));
    }
    let to = folded(&base, &pins, &history)?;
    let mut said = Vec::new();
    if to.base != base {
        fs::write(root.join(file), format!("{}\n", to.base)).map_err(|e| format!("{file}: {e}"))?;
        said.push(format!("{file} now names {}", to.base));
    }
    for pin in &pins {
        let path = &pin.file;
        said.push(
            if history.is_ancestor(&pin.commit, &to.base) == Some(true) {
                fs::remove_file(root.join(path)).map_err(|e| format!("{path}: {e}"))?;
                format!("{path} is in it: deleted")
            } else if history.on_main(&pin.commit) {
                format!("{path} stays: it is on the private main, past where the base stops")
            } else {
                format!("{path} stays: it isn't on the private main")
            },
        );
    }
    if let Some(stranger) = to.stops_at {
        said.push(format!(
            "the base stops before {stranger} on the private main, which no pin file here \
             holds: a change whose pull request here isn't merged, one squashed there, or a \
             merge with changes of its own. \
             Once this project's code is ready for it, `{command} private-assets --pin` moves \
             the base over it; then delete the pin file of a squashed one"
        ));
    }
    Ok(said.join("\n"))
}
