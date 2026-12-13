//! `cargo xtask next-id`: the next ticket id or ADR number that neither
//! `main`, an open PR nor a reservation has taken, reserved for this branch
//! (ticket 3564), and the check that no two ADRs share a number (ticket
//! 2052).
//!
//! Parallel sessions each took "the next number" from their own checkout,
//! so two of them took the same one. `next-id` reads the reserved refs
//! (`refs/shuyi/ids/<kind>/<n>` on `origin`), `origin/main`'s tree, this
//! checkout's files and every open PR's files (`gh pr list`), and takes
//! one past the highest it finds. A gap is never filled: a number once
//! given may still be linked from somewhere. Without `gh`, it warns that it
//! read the rest only.
//!
//! It then reserves the number by creating its ref
//! ([`shuyi_cli::refs::create`], ADR-0187 §1), naming this branch's PR to
//! come as the owner. A lost race takes the next number, at most
//! [`RETRIES`] times. A won ref is checked again: the open PRs' files, then
//! `origin/main` fetched anew, so a number that merged after the first read
//! (its ref pruned meanwhile) is let go and the next taken. Each reserving
//! run prunes the refs of its kind whose number is on `origin/main`. A push
//! refused for another reason (no rights, offline) prints the number with
//! a warning: the ticket lint's guard fails the PR until `next-id reserve`
//! succeeds ([`crate::tickets`]'s `reserved`).
//!
//! `check-docs` runs [`duplicate_adrs`]: two files of `docs/adr/` with one
//! number fail. CI runs it on the merge ref of each push, so the second PR
//! to take a number fails when its CI runs after the first one merged.
//! The index's rows are not read: a bot writes them on `main` from the
//! files (ticket 3565), and a PR may not edit them, so a row listed twice
//! on `main` is fixed by the PR that renumbers the file, after its merge
//! (ticket 3592).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use shuyi_cli::refs::{self, NotCreated, Ref};

/// The folders whose file names hold ticket ids.
pub const TICKET_DIRS: &[&str] = &["tickets/open", "tickets/done"];
/// The folder of the ADRs, and its index.
pub const ADR_DIR: &str = "docs/adr";
pub const ADR_INDEX: &str = "docs/adr/README.md";
/// Where the reserved numbers' refs live on `origin`.
pub const REF_PREFIX: &str = "refs/shuyi/ids/";
/// How many times a lost race is retried with the next number.
pub const RETRIES: usize = 5;
/// The most numbers one `--count` takes.
const MAX_COUNT: u32 = 9;

/// What `next-id` is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A ticket id in a block of `tickets/README.md`: its first two digits.
    Ticket(String),
    Adr,
}

impl Kind {
    /// The kind of number it gives.
    pub fn id(&self) -> IdKind {
        match self {
            Self::Ticket(_) => IdKind::Ticket,
            Self::Adr => IdKind::Adr,
        }
    }
}

/// A kind of number, as its ref names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdKind {
    Ticket,
    Adr,
}

impl IdKind {
    /// Both kinds.
    pub const ALL: [Self; 2] = [Self::Ticket, Self::Adr];

    /// Its word in a ref and on the command line: `ticket`, `adr`.
    pub fn word(self) -> &'static str {
        match self {
            Self::Ticket => "ticket",
            Self::Adr => "adr",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// The folders whose file names hold its numbers.
    pub fn dirs(self) -> &'static [&'static str] {
        match self {
            Self::Ticket => TICKET_DIRS,
            Self::Adr => &[ADR_DIR],
        }
    }

    /// The prefix of its refs: `refs/shuyi/ids/ticket/`.
    pub fn prefix(self) -> String {
        format!("{REF_PREFIX}{}/", self.word())
    }

    /// The ref that reserves `number`: `refs/shuyi/ids/adr/0170`.
    pub fn ref_name(self, number: u32) -> String {
        format!("{}{number:04}", self.prefix())
    }

    /// The number a ref of this kind reserves.
    pub fn ref_number(self, name: &str) -> Option<u32> {
        let digits = name.strip_prefix(&self.prefix())?;
        (digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse().ok())
            .flatten()
    }

    /// How a message names `number`: `ticket 3552`, `ADR-0170`.
    pub fn label(self, number: u32) -> String {
        match self {
            Self::Ticket => format!("ticket {number:04}"),
            Self::Adr => format!("ADR-{number:04}"),
        }
    }

    /// The numbers of this kind among `paths`, each with the first path
    /// that has it.
    pub fn numbers<'a>(self, paths: impl IntoIterator<Item = &'a String>) -> BTreeMap<u32, String> {
        let mut found = BTreeMap::new();
        for path in paths {
            if let Some(number) = file_in(path, self.dirs()).and_then(leading_number) {
                found.entry(number).or_insert_with(|| path.clone());
            }
        }
        found
    }
}

/// What `next-id` is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// `next-id ticket <block> | adr [--count <n>] [--dry-run]`.
    Next {
        kind: Kind,
        count: u32,
        dry_run: bool,
    },
    /// `next-id reserve ticket|adr <n> [--for <owner>/<repo>:<branch>]`.
    Reserve {
        kind: IdKind,
        number: u32,
        owner: Option<String>,
    },
}

impl Request {
    /// The request `args` make, or `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        if let [first, kind, number, rest @ ..] = args
            && first == "reserve"
        {
            let kind = IdKind::from_word(kind)?;
            let number = (number.len() == 4 && number.bytes().all(|b| b.is_ascii_digit()))
                .then(|| number.parse().ok())
                .flatten()?;
            let owner = match rest {
                [] => None,
                [flag, owner] if flag == "--for" && is_owner(owner) => Some(owner.clone()),
                _ => return None,
            };
            return Some(Self::Reserve {
                kind,
                number,
                owner,
            });
        }
        let (kind, rest) = match args {
            [kind, rest @ ..] if kind == "adr" => (Kind::Adr, rest),
            [kind, block, rest @ ..]
                if kind == "ticket"
                    && block.len() == 2
                    && block.bytes().all(|b| b.is_ascii_digit()) =>
            {
                (Kind::Ticket(block.clone()), rest)
            }
            _ => return None,
        };
        let mut count = 1;
        let mut dry_run = false;
        let mut flags = rest.iter();
        while let Some(flag) = flags.next() {
            match flag.as_str() {
                "--dry-run" => dry_run = true,
                "--count" => {
                    count = flags.next()?.parse().ok()?;
                    if !(1..=MAX_COUNT).contains(&count) {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        Some(Self::Next {
            kind,
            count,
            dry_run,
        })
    }
}

/// Whether `owner` has the form `<owner>/<repo>:<branch>`.
fn is_owner(owner: &str) -> bool {
    owner.split_once(':').is_some_and(|(repo, branch)| {
        !branch.is_empty()
            && repo
                .split_once('/')
                .is_some_and(|(o, r)| !o.is_empty() && !r.is_empty())
    })
}

/// Whether two owners (`<owner>/<repo>:<branch>`) name one PR head: the
/// repository's name as GitHub compares it, without case.
pub fn same_owner(a: &str, b: &str) -> bool {
    match (a.split_once(':'), b.split_once(':')) {
        (Some((repo_a, branch_a)), Some((repo_b, branch_b))) => {
            repo_a.eq_ignore_ascii_case(repo_b) && branch_a == branch_b
        }
        _ => a == b,
    }
}

/// An open PR as `next-id` and `tickets conflicts` read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenPr {
    pub number: u64,
    /// Its title, which names its ticket (`[NNNN] …`).
    pub title: String,
    /// Its head: `<owner>/<repo>:<branch>`.
    pub head: String,
    pub paths: Vec<String>,
    /// How many of its changed files `paths` lacks: `gh` lists at most 100.
    pub unlisted: u64,
}

/// A warning for each PR of `prs` whose files `gh` didn't all list: a
/// number among the others is not seen.
fn unlisted(prs: &[OpenPr]) -> Vec<String> {
    prs.iter()
        .filter(|pr| pr.unlisted > 0)
        .map(|pr| {
            format!(
                "open PR #{} changes {} files that `gh pr list` did not list; a number among \
                 them is not seen, so check its tickets and ADRs by hand",
                pr.number, pr.unlisted
            )
        })
        .collect()
}

/// Where a run reads and pushes: the checkout, whose `origin` holds `main`
/// and the refs, and how it lists the open PRs ([`gh_open_prs`] in a run,
/// a fixed list in a test).
pub struct Repo<'a> {
    pub root: &'a Path,
    pub open_prs: &'a dyn Fn() -> Result<Vec<OpenPr>, String>,
}

/// What a run gave: the numbers to print, its warnings and its errors.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub numbers: Vec<String>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Prints a run's outcome as `next-id` does, the form tools read
/// (`docs/ticket-commands.md`, ticket 3770): one number a line on `stdout`
/// and nothing else, each warning on `stderr` as `warning: …`. False when
/// the numbers couldn't be printed, which `stderr` then says with them,
/// as they are reserved.
pub fn print(out: &Outcome, stdout: &mut impl Write, stderr: &mut impl Write) -> bool {
    let printed = out
        .numbers
        .iter()
        .all(|number| writeln!(stdout, "{number}").is_ok())
        && stdout.flush().is_ok();
    for warning in &out.warnings {
        let _ = writeln!(stderr, "warning: {warning}");
    }
    if !printed {
        let _ = writeln!(
            stderr,
            "error: the numbers could not be printed: {}",
            out.numbers.join(", ")
        );
    }
    printed
}

/// `next-id <kind> [--count <n>] [--dry-run]`: the next `count` numbers of
/// `kind`, reserved for `owner` (this branch's PR to come) unless
/// `dry_run`. `owner` is an error when this checkout can't name one
/// (a detached `HEAD`): the numbers are then printed, not reserved.
pub fn run(
    repo: &Repo,
    kind: &Kind,
    count: u32,
    dry_run: bool,
    owner: Result<String, String>,
) -> Outcome {
    let mut out = Outcome::default();
    let id = kind.id();
    let held = match refs::reserved(repo.root, &id.prefix()) {
        Ok(held) => held,
        Err(e) => {
            out.warnings.push(format!(
                "{e}; the reserved numbers were not read, so one may be printed"
            ));
            Vec::new()
        }
    };
    if !dry_run && let Err(e) = fetch_main(repo.root) {
        out.warnings.push(e);
    }
    let (paths, warnings) = taken_paths(repo);
    out.warnings.extend(warnings);
    let mut taken: BTreeSet<u32> = id.numbers(&paths).into_keys().collect();
    taken.extend(held.iter().filter_map(|r| id.ref_number(&r.name)));
    let following = |taken: &BTreeSet<u32>, count: u32| -> Result<Vec<u32>, String> {
        let mut taken = taken.clone();
        (0..count)
            .map(|_| {
                let next = first_after(kind, &taken)?;
                taken.insert(next);
                Ok(next)
            })
            .collect()
    };
    let planned = match following(&taken, count) {
        Ok(planned) => planned,
        Err(e) => {
            out.errors.push(e);
            return out;
        }
    };
    let owner = match owner {
        Ok(owner) if !dry_run => owner,
        Ok(_) => {
            out.numbers = planned.iter().map(|n| format!("{n:04}")).collect();
            return out;
        }
        Err(why) => {
            out.numbers = planned.iter().map(|n| format!("{n:04}")).collect();
            out.warnings.push(format!("not reserved: {why}"));
            return out;
        }
    };
    for done in 0..count {
        match reserve_next(repo, kind, &owner, &mut taken, &mut out.warnings) {
            Ok(number) => out.numbers.push(format!("{number:04}")),
            Err(Stop::Refused(why)) => {
                // The rest may not fit the block any more: lost races moved
                // past it. Those that fit are printed, and the shortfall is
                // an error.
                let mut rest = Vec::new();
                for _ in done..count {
                    match first_after(kind, &taken) {
                        Ok(next) => {
                            taken.insert(next);
                            rest.push(format!("{next:04}"));
                        }
                        Err(e) => {
                            out.errors.push(format!(
                                "{e}: {} of the {count} numbers asked for were given",
                                out.numbers.len() + rest.len()
                            ));
                            break;
                        }
                    }
                }
                out.warnings.push(format!(
                    "not reserved: {why} ({}); the ticket lint fails a PR that adds an \
                     unreserved number until `cargo xtask next-id reserve {} <number>` succeeds",
                    rest.join(", "),
                    id.word()
                ));
                out.numbers.extend(rest);
                break;
            }
            Err(Stop::Failed(e)) => {
                out.errors.push(e);
                break;
            }
        }
    }
    prune(repo.root, id, &held);
    out
}

/// Why reserving stopped.
enum Stop {
    /// A push failed for a reason other than a lost race.
    Refused(String),
    /// [`RETRIES`] retries lost, or no number is left.
    Failed(String),
}

/// Reserves the first number of `kind` after `taken`, retrying a lost race
/// with the next one; each number tried joins `taken`. What the re-check
/// could not read, or a ref it could not let go, joins `warnings`.
fn reserve_next(
    repo: &Repo,
    kind: &Kind,
    owner: &str,
    taken: &mut BTreeSet<u32>,
    warnings: &mut Vec<String>,
) -> Result<u32, Stop> {
    let id = kind.id();
    let mut lost = Vec::new();
    loop {
        let number = first_after(kind, taken).map_err(Stop::Failed)?;
        taken.insert(number);
        let name = id.ref_name(number);
        match refs::create(repo.root, &name, owner) {
            Ok(created) => match recheck(repo, id, number, owner) {
                Recheck::Clear => return Ok(number),
                Recheck::Unchecked(why) => {
                    warnings.push(format!("{name} is kept, but {why}"));
                    return Ok(number);
                }
                Recheck::Held(holder) => {
                    warnings.extend(let_go(repo.root, &name, &created.commit));
                    lost.push(format!("{name} ({holder})"));
                }
            },
            Err(NotCreated::Lost) => lost.push(format!("{name} (reserved by another run)")),
            Err(NotCreated::Refused(why)) => {
                // Printed unreserved: it stays the next number.
                taken.remove(&number);
                return Err(Stop::Refused(why));
            }
        }
        if lost.len() > RETRIES {
            return Err(Stop::Failed(format!(
                "lost {} numbers in a row: {}; run it again",
                lost.len(),
                lost.join(", ")
            )));
        }
    }
}

/// What the re-check of a won ref found.
#[derive(Debug, PartialEq, Eq)]
enum Recheck {
    /// No one else holds the number.
    Clear,
    /// Another holds it: who.
    Held(String),
    /// It could not be checked again: why. The first read found it free.
    Unchecked(String),
}

/// Who holds `number` of `id` besides `owner`'s PR, read anew after its ref
/// was won: an open PR's file, else a file of `origin/main` fetched again.
/// The PRs come first: a PR that merges between the two reads is open at
/// the first or on `main` at the second. A read that fails is never taken
/// for a clear one.
fn recheck(repo: &Repo, id: IdKind, number: u32, owner: &str) -> Recheck {
    let mut unread = Vec::new();
    match (repo.open_prs)() {
        Ok(prs) => {
            if let Some(pr) = prs
                .iter()
                .filter(|pr| !same_owner(&pr.head, owner))
                .find(|pr| id.numbers(&pr.paths).contains_key(&number))
            {
                return Recheck::Held(format!("in open PR #{}", pr.number));
            }
            // A PR whose files `gh` didn't all list may hold it unseen.
            let cut: Vec<String> = prs
                .iter()
                .filter(|pr| pr.unlisted > 0 && !same_owner(&pr.head, owner))
                .map(|pr| format!("#{}", pr.number))
                .collect();
            if !cut.is_empty() {
                unread.push(format!(
                    "open PR {} changes more files than `gh` lists",
                    cut.join(", ")
                ));
            }
        }
        Err(e) => unread.push(format!("the open PRs were not read again ({e})")),
    }
    let main = fetch_main(repo.root).and_then(|()| main_paths(repo.root));
    match main {
        Ok(main) => {
            if let Some(path) = id.numbers(&main).get(&number) {
                return Recheck::Held(format!("on origin/main, {path}"));
            }
        }
        Err(e) => unread.push(format!("origin/main was not read again ({e})")),
    }
    if unread.is_empty() {
        Recheck::Clear
    } else {
        Recheck::Unchecked(format!(
            "{}; check the number is free, or delete the ref",
            unread.join("; ")
        ))
    }
}

/// Deletes `name`, won at `commit` for a number another holds, or says how
/// to: a ref left behind is never pruned when its number never reaches
/// `main`.
fn let_go(root: &Path, name: &str, commit: &str) -> Option<String> {
    refs::delete(root, name, commit).err().map(|e| {
        format!(
            "{e}: its deletion is not confirmed. Read it again (`git ls-remote origin \
             {name}`): if it still points at {commit}, it is this branch's, and `git push \
             --force-with-lease={name}:{commit} origin :{name}` deletes it; else it is \
             another reservation's, so leave it"
        )
    })
}

/// `next-id reserve <kind> <number>`: reserves `number` for `owner`, or
/// fails naming who holds it: `origin/main`, another open PR, or a ref of
/// another owner. `owner`'s own PR, and this checkout's files, hold
/// nothing. Gives what to print and the warnings.
///
/// # Errors
///
/// Who holds it, or why it could not be reserved.
pub fn reserve(
    repo: &Repo,
    id: IdKind,
    number: u32,
    owner: &str,
) -> Result<(String, Vec<String>), String> {
    let mut warnings = Vec::new();
    let label = id.label(number);
    let name = id.ref_name(number);
    fetch_main(repo.root)?;
    let main = main_paths(repo.root)?;
    if let Some(path) = id.numbers(&main).get(&number) {
        return Err(format!(
            "{label} is on origin/main ({path}); take a new one with `cargo xtask next-id`"
        ));
    }
    match (repo.open_prs)() {
        Ok(prs) => {
            warnings.extend(unlisted(&prs));
            if let Some((pr, path)) = prs
                .iter()
                .filter(|pr| !same_owner(&pr.head, owner))
                .find_map(|pr| Some((pr, id.numbers(&pr.paths).remove(&number)?)))
            {
                return Err(format!(
                    "{label} is in open PR #{} ({path}, from {}); take a new one with \
                     `cargo xtask next-id`",
                    pr.number, pr.head
                ));
            }
        }
        Err(e) => warnings.push(format!("{e}; the open PRs were not checked")),
    }
    let held = refs::reserved(repo.root, &id.prefix())?;
    let reserved = |held: &[Ref]| -> Option<Result<String, String>> {
        let found = held.iter().find(|r| r.name == name)?;
        Some(match refs::owners(repo.root, std::slice::from_ref(found)) {
            Ok(owners) => match owners.into_iter().next().flatten() {
                Some(other) if same_owner(&other, owner) => {
                    Ok(format!("{name} is already reserved for {other}"))
                }
                Some(other) => Err(format!(
                    "{label} is reserved for {other} ({name}): the number is another PR's; \
                     take a new one with `cargo xtask next-id`"
                )),
                None => Err(format!(
                    "{label} is reserved by {name}, which names no owner"
                )),
            },
            Err(e) => Err(format!(
                "{label} is reserved by {name}, whose owner can't be read: {e}"
            )),
        })
    };
    if let Some(answer) = reserved(&held) {
        // Already this owner's: checked again, as a new ref would be, since
        // a PR may have merged the number after the reads above.
        let said = answer?;
        return match recheck(repo, id, number, owner) {
            Recheck::Clear => Ok((said, warnings)),
            Recheck::Unchecked(why) => {
                warnings.push(format!("{name} is kept, but {why}"));
                Ok((said, warnings))
            }
            Recheck::Held(holder) => Err(format!(
                "{label} is {holder}, though {name} is reserved for {owner}; take a new one \
                 with `cargo xtask next-id`"
            )),
        };
    }
    let said = match refs::create(repo.root, &name, owner) {
        Ok(created) => match recheck(repo, id, number, owner) {
            Recheck::Clear => format!("reserved {name} for {owner}"),
            Recheck::Unchecked(why) => {
                warnings.push(format!("{name} is kept, but {why}"));
                format!("reserved {name} for {owner}")
            }
            Recheck::Held(holder) => {
                let left = let_go(repo.root, &name, &created.commit)
                    .map_or_else(String::new, |left| format!("; {left}"));
                return Err(format!(
                    "{label} is {holder}; take a new one with `cargo xtask next-id`{left}"
                ));
            }
        },
        Err(NotCreated::Lost) => {
            let held = refs::reserved(repo.root, &id.prefix())?;
            match reserved(&held) {
                Some(answer) => answer?,
                None => return Err(format!("{name} changed while it was created; run it again")),
            }
        }
        Err(NotCreated::Refused(why)) => return Err(format!("not reserved: {why}")),
    };
    prune(repo.root, id, &held);
    Ok((said, warnings))
}

/// Deletes the refs of `held` (one kind's) whose number is on
/// `origin/main`, each leased on the commit it was listed at. Another run
/// pruning the same ref, or no rights, only leaves it for a later run.
fn prune(root: &Path, id: IdKind, held: &[Ref]) {
    let Ok(main) = main_paths(root) else {
        return;
    };
    let on_main = id.numbers(&main);
    for r in held {
        if id
            .ref_number(&r.name)
            .is_some_and(|n| on_main.contains_key(&n))
        {
            let _ = refs::delete(root, &r.name, &r.commit);
        }
    }
}

/// The first number of `kind` after every one in `taken`: in a ticket's
/// block, `NN01` when it has none.
fn first_after(kind: &Kind, taken: &BTreeSet<u32>) -> Result<u32, String> {
    match kind {
        Kind::Ticket(block) => {
            let first: u32 = block.parse::<u32>().map_err(|e| e.to_string())? * 100;
            let next = taken
                .range(first..first + 100)
                .next_back()
                .map_or(first + 1, |highest| highest + 1);
            if next < first + 100 {
                Ok(next)
            } else {
                Err(format!(
                    "block {block}xx is full; pick another block (tickets/README.md)"
                ))
            }
        }
        Kind::Adr => {
            let highest = taken.last().copied().unwrap_or(0);
            if highest >= 9999 {
                return Err("no ADR number is left after 9999".to_string());
            }
            Ok(highest + 1)
        }
    }
}

/// The next ticket id in `block` (two digits) after every one among
/// `paths` (repository paths; only those in [`TICKET_DIRS`] count), or the
/// block's first, `NN01`, when it has none.
#[cfg(test)]
fn next_ticket_id(block: &str, paths: &[String]) -> Result<String, String> {
    let taken = IdKind::Ticket.numbers(paths).into_keys().collect();
    first_after(&Kind::Ticket(block.to_string()), &taken).map(|n| format!("{n:04}"))
}

/// The next ADR number after every one among `paths`.
#[cfg(test)]
fn next_adr_number(paths: &[String]) -> Result<String, String> {
    let taken = IdKind::Adr.numbers(paths).into_keys().collect();
    first_after(&Kind::Adr, &taken).map(|n| format!("{n:04}"))
}

/// The file name of `path` when its folder is one of `dirs`.
fn file_in<'a>(path: &'a str, dirs: &[&str]) -> Option<&'a str> {
    let (dir, name) = path.rsplit_once('/')?;
    dirs.contains(&dir).then_some(name)
}

/// The number of a file named `NNNN-<slug>.md`.
pub fn leading_number(name: &str) -> Option<u32> {
    let digits = name.get(..4)?;
    let rest = name.get(4..)?;
    let markdown = Path::new(rest)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    (digits.bytes().all(|b| b.is_ascii_digit()) && rest.starts_with('-') && markdown)
        .then(|| digits.parse().ok())
        .flatten()
}

/// The PR head this checkout's branch will open: `origin`'s repository
/// (`<owner>/<repo>`) and the current branch.
///
/// # Errors
///
/// When `HEAD` is detached or `origin` has no URL.
pub fn checkout_owner(root: &Path) -> Result<String, String> {
    let branch = current_branch(root)?;
    Ok(format!("{}:{branch}", origin_repo(root)?))
}

/// The current branch's name.
///
/// # Errors
///
/// When `HEAD` is detached: no PR's head to name.
pub fn current_branch(root: &Path) -> Result<String, String> {
    // The full name, as `--short` may add `heads/` when a tag shares it.
    git_line(root, &["symbolic-ref", "-q", "HEAD"])
        .ok()
        .and_then(|full| full.strip_prefix("refs/heads/").map(str::to_string))
        .ok_or_else(|| "HEAD is detached; reserve from the branch that opens the PR".to_string())
}

/// `origin`'s repository, `<owner>/<repo>` ([`repo_of`]).
///
/// # Errors
///
/// When `origin` has no URL.
pub fn origin_repo(root: &Path) -> Result<String, String> {
    git_line(root, &["remote", "get-url", "origin"]).map(|url| repo_of(&url))
}

/// The `<owner>/<repo>` a remote's URL names: after `github.com` for
/// GitHub's (`https://github.com/o/r.git`, `git@github.com:o/r`), else its
/// last two path segments.
pub fn repo_of(url: &str) -> String {
    let url = url.trim().trim_end_matches('/');
    let url = url.strip_suffix(".git").unwrap_or(url);
    if let Some((_, rest)) = url.split_once("github.com")
        && let Some(path) = rest.get(1..)
    {
        return path.to_string();
    }
    let mut parts = url.rsplit(['/', '\\', ':']);
    let repo = parts.next().unwrap_or_default();
    let owner = parts.next().unwrap_or_default();
    format!("{owner}/{repo}")
}

fn git_line(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("`git` did not run ({e})"))?;
    let line = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() && !line.is_empty() {
        Ok(line)
    } else {
        Err(format!(
            "`git {}` failed ({})",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Every taken path: `origin/main`'s, this checkout's and the open PRs'.
fn taken_paths(repo: &Repo) -> (Vec<String>, Vec<String>) {
    let mut paths = Vec::new();
    let mut warnings = Vec::new();
    match main_paths(repo.root) {
        Ok(found) => paths.extend(found),
        Err(e) => warnings.push(e),
    }
    paths.extend(local_paths(repo.root));
    match (repo.open_prs)() {
        Ok(prs) => {
            warnings.extend(unlisted(&prs));
            paths.extend(prs.into_iter().flat_map(|pr| pr.paths));
        }
        Err(e) => warnings.push(format!(
            "{e}; this reads `origin/main` and this checkout only, so a number an open PR \
             has taken may be printed"
        )),
    }
    (paths, warnings)
}

/// Fetches `origin`'s `main` into `origin/main`, so it is as it is now,
/// whatever `origin`'s configured fetch maps.
fn fetch_main(root: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .args([
            "fetch",
            "--no-tags",
            "-q",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
        ])
        .env("GIT_TERMINAL_PROMPT", "0")
        .current_dir(root)
        .output()
        .map_err(|e| format!("`git` did not run ({e})"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "`git fetch origin main` failed ({}); `origin/main` may be old",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// The paths of `origin/main`'s tickets and ADRs.
///
/// # Errors
///
/// When `origin/main` can't be read.
pub fn main_paths(root: &Path) -> Result<Vec<String>, String> {
    // In full: a tag named `origin/main` would come first.
    tree_paths(root, "refs/remotes/origin/main")
        .map_err(|e| format!("{e}; run `git fetch origin` first"))
}

/// The paths of `rev`'s tickets and ADRs.
///
/// # Errors
///
/// When `git ls-tree` fails.
pub fn tree_paths(root: &Path, rev: &str) -> Result<Vec<String>, String> {
    // `-z`: names as they are, not quoted when they hold non-ASCII bytes.
    let mut args = vec!["ls-tree", "-z", "--name-only", rev, "--"];
    let dirs: Vec<String> = TICKET_DIRS
        .iter()
        .chain(&[ADR_DIR])
        .map(|dir| format!("{dir}/"))
        .collect();
    args.extend(dirs.iter().map(String::as_str));
    let output = Command::new("git")
        .args(&args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("`git` did not run ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`git ls-tree {rev}` failed ({})",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect())
}

/// The paths of this checkout's tickets and ADRs, on disk.
///
/// # Errors
///
/// When a folder of them can't be listed: a guard must not take a folder
/// it couldn't read for an empty one.
pub fn listed_paths(root: &Path) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for dir in TICKET_DIRS.iter().chain(&[ADR_DIR]) {
        let entries =
            fs::read_dir(root.join(dir)).map_err(|e| format!("{dir} can't be listed: {e}"))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{dir} can't be listed: {e}"))?;
            paths.push(format!("{dir}/{}", entry.file_name().to_string_lossy()));
        }
    }
    Ok(paths)
}

/// The paths of this checkout's tickets and ADRs, on disk, skipping a
/// folder that can't be listed: a number it holds is only printed again.
pub fn local_paths(root: &Path) -> Vec<String> {
    TICKET_DIRS
        .iter()
        .chain(&[ADR_DIR])
        .flat_map(|dir| {
            fs::read_dir(root.join(dir))
                .into_iter()
                .flatten()
                .flatten()
                .map(move |entry| format!("{dir}/{}", entry.file_name().to_string_lossy()))
        })
        .collect()
}

/// The open PRs, by `gh pr list`.
///
/// # Errors
///
/// When `gh` doesn't run or fails.
pub fn gh_open_prs(root: &Path) -> Result<Vec<OpenPr>, String> {
    let output = Command::new("gh")
        .args([
            "pr",
            "list",
            "--state",
            "open",
            "--limit",
            "1000",
            "--json",
            "number,title,files,changedFiles,headRefName,headRepository,headRepositoryOwner",
        ])
        .current_dir(root)
        .output()
        .map_err(|e| format!("`gh` is not available ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh pr list` failed ({})",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    open_prs(&String::from_utf8_lossy(&output.stdout))
}

/// The PRs in `gh pr list --json number,title,files,changedFiles,
/// headRefName,headRepository,headRepositoryOwner`'s answer.
fn open_prs(json: &str) -> Result<Vec<OpenPr>, String> {
    let prs: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("`gh pr list` answered no JSON ({e})"))?;
    let text = |pr: &serde_json::Value, path: &[&str]| -> String {
        path.iter()
            .try_fold(pr, |value, key| value.get(key))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let paths = |pr: &serde_json::Value| -> Vec<String> {
        pr.get("files")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|file| file.get("path")?.as_str())
            .map(str::to_string)
            .collect()
    };
    Ok(prs
        .as_array()
        .into_iter()
        .flatten()
        .map(|pr| OpenPr {
            number: pr
                .get("number")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0),
            title: text(pr, &["title"]),
            head: format!(
                "{}/{}:{}",
                text(pr, &["headRepositoryOwner", "login"]),
                text(pr, &["headRepository", "name"]),
                text(pr, &["headRefName"])
            ),
            paths: paths(pr),
            unlisted: pr
                .get("changedFiles")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0)
                .saturating_sub(paths(pr).len() as u64),
        })
        .collect())
}

/// An error for each ADR number two files of `docs/adr/` share. The
/// index's table is not read: on a PR it is held to the base's
/// (`adr_index::guard_with`), so a row listed twice there could fail every PR,
/// the one that renumbers the file included, until the bot runs after
/// that PR's merge (ticket 3592). The bot writes one row a file, and its
/// run checks the table on `main`.
pub fn duplicate_adrs(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(ADR_DIR)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    check_adr_numbers(&names)
}

/// [`duplicate_adrs`] over the file names of `docs/adr/`.
fn check_adr_numbers(names: &[String]) -> Vec<String> {
    let mut files: BTreeMap<u32, Vec<&str>> = BTreeMap::new();
    for name in names {
        if let Some(number) = leading_number(name) {
            files.entry(number).or_default().push(name);
        }
    }
    files
        .iter()
        .filter(|(_, names)| names.len() > 1)
        .map(|(number, names)| {
            format!(
                "{ADR_DIR}: ADR-{number:04} is taken by {}; renumber the newer one \
                 (`cargo xtask next-id adr`) and its links",
                names.join(" and ")
            )
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod git_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_string()).collect()
    }

    fn request(list: &[&str]) -> Option<Request> {
        Request::parse(&paths(list))
    }

    fn next(kind: Kind, count: u32, dry_run: bool) -> Option<Request> {
        let request = Request::Next {
            kind,
            count,
            dry_run,
        };
        request.into()
    }

    #[test]
    fn parses_the_kinds_and_flags() {
        assert_eq!(request(&["adr"]), next(Kind::Adr, 1, false));
        let block = || Kind::Ticket("20".into());
        assert_eq!(request(&["ticket", "20"]), next(block(), 1, false));
        assert_eq!(
            request(&["ticket", "20", "--dry-run"]),
            next(block(), 1, true)
        );
        assert_eq!(
            request(&["ticket", "20", "--count", "3", "--dry-run"]),
            next(block(), 3, true)
        );
        assert_eq!(request(&["adr", "--count", "9"]), next(Kind::Adr, 9, false));
        for bad in [
            &["ticket", "2"][..],
            &["ticket", "2x"],
            &["ticket"],
            &["adr", "20"],
            &["adr", "--count"],
            &["adr", "--count", "0"],
            &["adr", "--count", "10"],
            &["adr", "--count", "x"],
            &["adr", "--force"],
        ] {
            assert_eq!(request(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn parses_the_reserve_form() {
        assert_eq!(
            request(&["reserve", "ticket", "3552"]),
            Some(Request::Reserve {
                kind: IdKind::Ticket,
                number: 3552,
                owner: None
            })
        );
        assert_eq!(
            request(&[
                "reserve",
                "adr",
                "0170",
                "--for",
                "fork/shuyi-engine:t3552-x"
            ]),
            Some(Request::Reserve {
                kind: IdKind::Adr,
                number: 170,
                owner: Some("fork/shuyi-engine:t3552-x".into())
            })
        );
        for bad in [
            &["reserve", "ticket"][..],
            &["reserve", "ticket", "355"],
            &["reserve", "adr", "170"],
            &["reserve", "story", "0170"],
            &["reserve", "adr", "0170", "--for"],
            &["reserve", "adr", "0170", "--for", "no-branch"],
            &["reserve", "adr", "0170", "--for", "norepo:b"],
            &["reserve", "adr", "0170", "--dry-run"],
        ] {
            assert_eq!(request(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn refs_name_their_kind_and_number() {
        assert_eq!(IdKind::Ticket.ref_name(3552), "refs/shuyi/ids/ticket/3552");
        assert_eq!(IdKind::Adr.ref_name(170), "refs/shuyi/ids/adr/0170");
        assert_eq!(IdKind::Adr.ref_number("refs/shuyi/ids/adr/0170"), Some(170));
        assert_eq!(IdKind::Adr.ref_number("refs/shuyi/ids/ticket/0170"), None);
        assert_eq!(
            IdKind::Ticket.ref_number("refs/shuyi/ids/ticket/35520"),
            None
        );
    }

    #[test]
    fn owners_compare_the_repository_without_case() {
        assert!(same_owner(
            "Ibasho-Corp/Shuyi-Engine:t1-a",
            "ibasho-corp/shuyi-engine:t1-a"
        ));
        assert!(!same_owner("o/r:t1-a", "o/r:t1-A"));
        assert!(!same_owner("fork/r:t1-a", "o/r:t1-a"));
    }

    #[test]
    fn a_remotes_url_names_its_repository() {
        assert_eq!(
            repo_of("https://github.com/ibasho-corp/shuyi-engine"),
            "ibasho-corp/shuyi-engine"
        );
        assert_eq!(repo_of("https://github.com/o/r.git\n"), "o/r");
        assert_eq!(repo_of("git@github.com:o/r.git"), "o/r");
        assert_eq!(repo_of("D:\\tmp\\x\\remote.git"), "x/remote");
        assert_eq!(repo_of("/tmp/x/remote.git/"), "x/remote");
    }

    /// The taken set with reserved numbers: a ref's number is skipped as a
    /// file's is, and with none `next-id` prints what it printed before
    /// reserving (ticket 3564).
    #[test]
    fn reserved_numbers_are_taken() {
        let found = paths(&["tickets/done/2001-a.md", "tickets/open/2007-b.md"]);
        let mut taken: BTreeSet<u32> = IdKind::Ticket.numbers(&found).into_keys().collect();
        let block = Kind::Ticket("20".into());
        assert_eq!(first_after(&block, &taken), Ok(2008));
        assert_eq!(next_ticket_id("20", &found), Ok("2008".into()));
        taken.insert(
            IdKind::Ticket
                .ref_number("refs/shuyi/ids/ticket/2010")
                .unwrap(),
        );
        assert_eq!(first_after(&block, &taken), Ok(2011));
    }

    #[test]
    fn open_prs_are_read_with_their_heads() {
        let prs = open_prs(
            r#"[{"number":7,"title":"[3552] X","headRefName":"t3552-x","headRepository":{"name":"shuyi-engine"},
                 "headRepositoryOwner":{"login":"fork"},"files":[{"path":"docs/adr/0090-b.md"}]},
                {"number":8,"files":[]}]"#,
        )
        .unwrap();
        assert_eq!(prs[0].number, 7);
        assert_eq!(prs[0].head, "fork/shuyi-engine:t3552-x");
        assert_eq!(
            (prs[0].title.as_str(), prs[1].title.as_str()),
            ("[3552] X", "")
        );
        assert_eq!(prs[0].paths, vec!["docs/adr/0090-b.md".to_string()]);
        assert_eq!(prs[1].paths, Vec::<String>::new());
        assert_eq!((prs[0].unlisted, prs[1].unlisted), (0, 0));
        // `gh` lists 100 files at most: the rest are counted, and warned of.
        let many = open_prs(r#"[{"number":9,"changedFiles":130,"files":[{"path":"a"}]}]"#).unwrap();
        assert_eq!(many[0].unlisted, 129);
        assert!(
            unlisted(&many)[0].contains("#9 changes 129 files"),
            "{many:?}"
        );
    }

    #[test]
    fn the_next_ticket_is_one_past_the_highest_in_its_block() {
        let found = paths(&[
            "tickets/done/2001-a.md",
            "tickets/open/2007-b.md",
            "tickets/done/2101-c.md",
            "tickets/open/1150-d.md",
        ]);
        assert_eq!(next_ticket_id("20", &found), Ok("2008".into()));
        assert_eq!(next_ticket_id("21", &found), Ok("2102".into()));
        assert_eq!(next_ticket_id("11", &found), Ok("1151".into()));
    }

    #[test]
    fn a_gap_is_never_filled() {
        let found = paths(&["tickets/done/2001-a.md", "tickets/done/2050-b.md"]);
        assert_eq!(next_ticket_id("20", &found), Ok("2051".into()));
    }

    #[test]
    fn an_open_prs_ticket_is_skipped() {
        let mut found = paths(&["tickets/open/2052-a.md"]);
        found.extend(
            open_prs(r#"[{"number":1,"files":[{"path":"tickets/open/2053-b.md"}]}]"#)
                .unwrap()
                .remove(0)
                .paths,
        );
        assert_eq!(next_ticket_id("20", &found), Ok("2054".into()));
    }

    #[test]
    fn an_empty_block_starts_at_01_and_a_full_one_fails() {
        assert_eq!(next_ticket_id("26", &[]), Ok("2601".into()));
        let full = paths(&["tickets/done/2699-z.md"]);
        assert!(next_ticket_id("26", &full).is_err());
        // `--count` past a block's end fails as a full block does.
        let near = paths(&["tickets/done/2697-z.md"]);
        let mut taken: BTreeSet<u32> = IdKind::Ticket.numbers(&near).into_keys().collect();
        let block = Kind::Ticket("26".into());
        taken.insert(first_after(&block, &taken).unwrap());
        taken.insert(first_after(&block, &taken).unwrap());
        assert!(first_after(&block, &taken).is_err());
    }

    #[test]
    fn only_ticket_folders_and_ticket_names_count() {
        let found = paths(&[
            "docs/adr/2090-x.md",
            "tickets/TEMPLATE.md",
            "tickets/open/20-x.md",
            "tickets/open/2003-a.txt",
            "tickets/open/2002-a.md",
        ]);
        assert_eq!(next_ticket_id("20", &found), Ok("2003".into()));
    }

    #[test]
    fn the_next_adr_is_one_past_the_highest() {
        let found = paths(&[
            "docs/adr/0000-template.md",
            "docs/adr/0089-a.md",
            "docs/adr/README.md",
            "docs/adr/0042-b.md",
            "tickets/open/2052-c.md",
        ]);
        assert_eq!(next_adr_number(&found), Ok("0090".into()));
        assert_eq!(next_adr_number(&[]), Ok("0001".into()));
    }

    #[test]
    fn an_open_prs_adr_is_skipped() {
        let mut found = paths(&["docs/adr/0089-a.md"]);
        found.extend(
            open_prs(
                r#"[{"number":7,"files":[{"path":"crates/x.rs"},{"path":"docs/adr/0090-b.md"}]},
                    {"number":8,"files":[]}]"#,
            )
            .unwrap()
            .into_iter()
            .flat_map(|pr| pr.paths),
        );
        assert_eq!(next_adr_number(&found), Ok("0091".into()));
    }

    #[test]
    fn gh_answering_no_json_is_an_error() {
        assert!(open_prs("not json").is_err());
    }

    #[test]
    fn two_adrs_with_one_number_are_named() {
        let names = paths(&["0089-x.md", "0090-a.md", "0090-b.md", "README.md"]);
        assert_eq!(
            check_adr_numbers(&names),
            vec![
                "docs/adr: ADR-0090 is taken by 0090-a.md and 0090-b.md; renumber the newer one \
                 (`cargo xtask next-id adr`) and its links"
                    .to_string()
            ]
        );
    }

    /// The PR that renumbers a file passes while the table it may not edit
    /// still lists the number twice (ticket 3592).
    #[test]
    fn the_renumbering_pr_passes_under_the_bots_stale_table() {
        let root = std::env::temp_dir().join(format!("xtask-ids-stale-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(ADR_DIR)).unwrap();
        for name in ["0089-x.md", "0090-a.md", "0091-b.md"] {
            fs::write(root.join(ADR_DIR).join(name), "# X\n").unwrap();
        }
        fs::write(
            root.join(ADR_INDEX),
            "| ADR | Title | Status |\n|---|---|---|\n\
             | [0089](0089-x.md) | X | Accepted |\n\
             | [0090](0090-a.md) | A | Accepted |\n\
             | [0090](0090-b.md) | B | Accepted |\n",
        )
        .unwrap();
        let errors = duplicate_adrs(&root);
        let _ = fs::remove_dir_all(&root);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn duplicates_are_found_in_a_temporary_adr_folder() {
        let root = std::env::temp_dir().join(format!("xtask-ids-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(ADR_DIR)).unwrap();
        for name in ["0090-a.md", "0090-b.md", "0091-c.md"] {
            fs::write(root.join(ADR_DIR).join(name), "# X\n").unwrap();
        }
        let errors = duplicate_adrs(&root);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("0090-a.md and 0090-b.md"), "{errors:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_repo_has_no_duplicate_adr() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = duplicate_adrs(repo_root);
        assert!(errors.is_empty(), "{errors:#?}");
    }
}
