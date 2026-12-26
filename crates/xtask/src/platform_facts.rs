//! The platform facts (ticket 3365): what each device crate a backend is built on
//! calls on each system, the vendor's documentation of it, and what holds each
//! behavior the backend relies on, in `tools/platform-facts.ron`. `cargo xtask
//! check-platform-facts` checks them, in CI's `tickets` job: a sign-off and what
//! waits name tickets, so a docs push can change the check's answer, and a job
//! whose result such a push reuses can't run it (ticket 4239):
//!
//! 1. every crate of `tools/layers.ron`'s `devices` in `Cargo.lock` has an entry;
//! 2. a crate read ([`Entry::Read`]) is read at the version locked: a crate that moved
//!    is read again for what the new version calls, as CPAL 0.18 opened Windows'
//!    default device as a device of its own where the backend expected the endpoint;
//! 3. each of its facts names the vendor's documentation and at least one guard, and
//!    each guard is there: a test by its function's name, a CI cell by its name as a
//!    string in the Rust sources (where the gate that judges it names it), a sign-off
//!    by its ticket;
//! 4. what isn't read yet names the open ticket that reads it.
//!
//! Only crates in the lock are held: an entry of a crate that left it says nothing.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::layers::is_device;

/// Where the facts are, from the repository's root.
pub const FACTS: &str = "tools/platform-facts.ron";

/// The facts file.
#[derive(Debug, Deserialize)]
pub struct Facts {
    /// Each device crate, by its name in `Cargo.lock`.
    pub crates: BTreeMap<String, Entry>,
}

/// What is known of one device crate.
#[derive(Debug, Deserialize)]
pub enum Entry {
    /// Read against the systems' documentation, at `version`.
    Read {
        version: String,
        facts: Vec<Fact>,
        /// The systems it runs on not read yet, each with the open ticket that reads it.
        #[serde(default)]
        unread: Vec<(String, String)>,
    },
    /// Reached only through another entry's crate, whose facts are its own.
    Through(String),
    /// Calls nothing of a system (a decoder of bytes), and why that holds.
    NoSystem(String),
    /// The backend built on it is being replaced: the open ticket that removes it.
    Retiring(String),
    /// Not read yet: the open ticket that reads it.
    Unread(String),
}

/// One behavior of a system a backend relies on.
#[derive(Debug, Deserialize)]
pub struct Fact {
    /// `windows`, `linux`, `macos` or `web`.
    pub system: String,
    /// What the crate calls there, in the system's own names.
    pub calls: String,
    /// The vendor's documentation of it: links.
    pub documented: Vec<String>,
    /// What the backend relies on it for, or works around.
    pub relied_on: String,
    pub guards: Vec<Guard>,
}

/// What fails when a behavior the backend relies on stops holding.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub enum Guard {
    /// A test, by its function's name.
    Test(String),
    /// A cell of the sound gates, by its name.
    Cell(String),
    /// A person's sign-off, by the ticket that asked for it.
    SignOff(String),
}

/// What the check reads of the repository, so that its rules are tested alone.
pub struct Repo<'a> {
    /// Each crate in `Cargo.lock`, with every version locked.
    pub locked: &'a BTreeMap<String, Vec<String>>,
    /// Whether a guard is there.
    pub guarded: &'a dyn Fn(&Guard) -> bool,
    /// Whether a ticket is open.
    pub open: &'a dyn Fn(&str) -> bool,
}

/// `cargo xtask check-platform-facts`: the facts at `repo_root` against the device
/// crates `tools/layers.ron` names.
pub fn run_repo(repo_root: &Path) -> Vec<String> {
    let layers = fs::read_to_string(repo_root.join(crate::layers::LAYERS))
        .map_err(|e| format!("{}: {e}", crate::layers::LAYERS))
        .and_then(|text| crate::layers::parse_layers(&text));
    match layers {
        Ok(layers) => run(repo_root, &layers.devices),
        Err(e) => vec![e],
    }
}

/// Checks the facts at `repo_root` against the locked device crates `devices` names.
pub fn run(repo_root: &Path, devices: &[String]) -> Vec<String> {
    let facts = fs::read_to_string(repo_root.join(FACTS))
        .map_err(|e| format!("{FACTS}: {e}"))
        .and_then(|text| ron::from_str::<Facts>(&text).map_err(|e| format!("{FACTS}: {e}")));
    let locked = fs::read_to_string(repo_root.join("Cargo.lock"))
        .map_err(|e| format!("Cargo.lock: {e}"))
        .and_then(|text| locked(&text));
    let (facts, locked) = match (facts, locked) {
        (Ok(facts), Ok(locked)) => (facts, locked),
        (facts, locked) => return facts.err().into_iter().chain(locked.err()).collect(),
    };
    let sources = rust_sources(&repo_root.join("crates"));
    let tickets = |folder: &str| -> Vec<String> {
        fs::read_dir(repo_root.join("tickets").join(folder))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect()
    };
    let (open, done) = (tickets("open"), tickets("done"));
    let named = |files: &[String], id: &str| files.iter().any(|f| f.starts_with(&format!("{id}-")));
    let guarded = |guard: &Guard| match guard {
        Guard::Test(name) => is_test(&sources, name),
        Guard::Cell(name) => sources.contains(&format!("\"{name}\"")),
        Guard::SignOff(id) => named(&open, id) || named(&done, id),
    };
    let is_open = |id: &str| named(&open, id);
    check(
        &facts,
        devices,
        &Repo {
            locked: &locked,
            guarded: &guarded,
            open: &is_open,
        },
    )
}

/// Each crate of `Cargo.lock`'s text, with every version locked.
pub fn locked(text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    #[derive(Deserialize)]
    struct Lock {
        package: Vec<Package>,
    }
    #[derive(Deserialize)]
    struct Package {
        name: String,
        version: String,
    }
    let lock: Lock = toml::from_str(text).map_err(|e| format!("Cargo.lock: {e}"))?;
    let mut locked: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for package in lock.package {
        locked
            .entry(package.name)
            .or_default()
            .push(package.version);
    }
    Ok(locked)
}

/// Whether `sources` declare a test named `name`: a line that starts `fn name(`,
/// under attributes of which one is `#[test]`. A function of that name that isn't a
/// test, or a test whose attribute went, isn't one; a name in a comment or a string
/// isn't either, as its line doesn't start with `fn`.
pub fn is_test(sources: &str, name: &str) -> bool {
    let declared = format!("fn {name}(");
    let lines: Vec<&str> = sources.lines().map(str::trim).collect();
    lines.iter().enumerate().any(|(at, line)| {
        line.starts_with(&declared)
            && lines[..at]
                .iter()
                .rev()
                .take_while(|above| above.starts_with("#["))
                .any(|above| *above == "#[test]")
    })
}

/// Every `.rs` file under `dir`, read and joined: where a test's function is looked for.
fn rust_sources(dir: &Path) -> String {
    let mut all = String::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                all.push_str(&fs::read_to_string(&path).unwrap_or_default());
            }
        }
    }
    all
}

/// Every problem of `facts` against the locked device crates `devices` names.
pub fn check(facts: &Facts, devices: &[String], repo: &Repo<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    for name in repo.locked.keys().filter(|name| is_device(name, devices)) {
        if !facts.crates.contains_key(name) {
            problems.push(format!(
                "{name} is a device crate in Cargo.lock with no entry in {FACTS}: read what it \
                 calls on each system in the vendor's documentation, and add its facts \
                 (ticket 3365)"
            ));
        }
    }
    // A crate no longer locked has nothing to hold: a backend given up takes its
    // crates out of the lock, and its entries may stay until the facts are tidied.
    for (name, entry) in facts
        .crates
        .iter()
        .filter(|(name, _)| repo.locked.contains_key(*name))
    {
        problems.extend(check_entry(name, entry, facts, repo));
    }
    problems
}

fn check_entry(name: &str, entry: &Entry, facts: &Facts, repo: &Repo<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    let ticket = |what: &str, id: &str| {
        (!(repo.open)(id)).then(|| {
            format!("{name} in {FACTS}: {what} ticket {id}, which isn't open: say what holds now")
        })
    };
    match entry {
        Entry::Read {
            version,
            facts,
            unread,
        } => {
            let versions = repo.locked.get(name).map_or(&[][..], Vec::as_slice);
            if let Some(moved) = versions.iter().find(|locked| *locked != version) {
                problems.push(format!(
                    "{name} is locked at {moved}, and {FACTS} read it at {version}: read the \
                     documentation again for what {moved} calls on each system, then change \
                     its facts and its version"
                ));
            }
            for (index, fact) in facts.iter().enumerate() {
                problems.extend(check_fact(name, index, fact, repo));
            }
            for (system, id) in unread {
                problems.extend(ticket(&format!("{system} is unread, read by"), id));
            }
        }
        Entry::Through(other) => {
            let read = matches!(facts.crates.get(other), Some(Entry::Read { .. }));
            if !read || !repo.locked.contains_key(other) {
                problems.push(format!(
                    "{name} in {FACTS} is reached through {other}, which isn't read there \
                     and locked"
                ));
            }
        }
        Entry::NoSystem(why) => {
            if why.trim().is_empty() {
                problems.push(format!(
                    "{name} in {FACTS}: say why it calls nothing of a system"
                ));
            }
        }
        Entry::Retiring(id) => problems.extend(ticket("retiring by", id)),
        Entry::Unread(id) => problems.extend(ticket("unread, read by", id)),
    }
    problems
}

fn check_fact(name: &str, index: usize, fact: &Fact, repo: &Repo<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    let which = format!("{name}'s fact {} ({}) in {FACTS}", index + 1, fact.system);
    if fact.calls.trim().is_empty() || fact.relied_on.trim().is_empty() {
        problems.push(format!(
            "{which}: say what the crate calls there and what the backend relies on it for"
        ));
    }
    if !fact
        .documented
        .iter()
        .any(|link| link.starts_with("https://"))
    {
        problems.push(format!(
            "{which} names no documentation: link the vendor's page"
        ));
    }
    if fact.guards.is_empty() {
        problems.push(format!(
            "{which} has no guard: a test, a sound gate's cell or a sign-off that fails when it \
             stops holding"
        ));
    }
    for guard in fact.guards.iter().filter(|guard| !(repo.guarded)(guard)) {
        problems.push(format!("{which}: its guard {guard:?} isn't there"));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(guards: Vec<Guard>) -> Fact {
        Fact {
            system: "windows".to_owned(),
            calls: "ActivateAudioInterfaceAsync".to_owned(),
            documented: vec!["https://learn.microsoft.com/".to_owned()],
            relied_on: "a default that moves is followed".to_owned(),
            guards,
        }
    }

    fn read(version: &str, facts: Vec<Fact>) -> Entry {
        Entry::Read {
            version: version.to_owned(),
            facts,
            unread: Vec::new(),
        }
    }

    fn problems(crates: Vec<(&str, Entry)>, locked: &[(&str, &str)]) -> Vec<String> {
        let facts = Facts {
            crates: crates
                .into_iter()
                .map(|(name, entry)| (name.to_owned(), entry))
                .collect(),
        };
        let mut lock: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, version) in locked {
            lock.entry((*name).to_owned())
                .or_default()
                .push((*version).to_owned());
        }
        let guarded = |guard: &Guard| !matches!(guard, Guard::Test(name) if name == "gone");
        let open = |id: &str| id == "3366";
        let devices = ["cpal".to_owned(), "quad-*".to_owned()];
        check(
            &facts,
            &devices,
            &Repo {
                locked: &lock,
                guarded: &guarded,
                open: &open,
            },
        )
    }

    fn guarded() -> Vec<Guard> {
        vec![Guard::Test("held".to_owned())]
    }

    #[test]
    fn a_device_crate_read_at_its_locked_version_with_its_guards_passes() {
        let crates = vec![
            ("cpal", read("0.18.2", vec![fact(guarded())])),
            ("quad-snd", Entry::Retiring("3366".to_owned())),
            ("alsa", Entry::Through("cpal".to_owned())),
        ];
        let locked = [
            ("cpal", "0.18.2"),
            ("quad-snd", "0.2.8"),
            ("alsa", "0.11.0"),
            ("serde", "1.0.0"),
        ];
        assert_eq!(problems(crates, &locked), Vec::<String>::new());
    }

    #[test]
    fn a_device_crate_with_no_entry_fails() {
        let found = problems(Vec::new(), &[("quad-snd", "0.2.8"), ("serde", "1.0.0")]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("quad-snd is a device crate"),
            "{found:?}"
        );
    }

    /// CPAL 0.18 opened Windows' default device as a device of its own where 0.17's
    /// backend had the endpoint: a crate that moves is read again (ticket 3365).
    #[test]
    fn a_crate_locked_at_another_version_than_was_read_fails() {
        let crates = vec![("cpal", read("0.17.0", vec![fact(guarded())]))];
        let found = problems(crates, &[("cpal", "0.18.2")]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("locked at 0.18.2"), "{found:?}");
    }

    #[test]
    fn a_fact_with_no_documentation_or_a_guard_not_there_fails() {
        let mut undocumented = fact(guarded());
        undocumented.documented = vec!["CPAL's docs".to_owned()];
        let unguarded = fact(Vec::new());
        let gone = fact(vec![Guard::Test("gone".to_owned())]);
        let crates = vec![("cpal", read("0.18.2", vec![undocumented, unguarded, gone]))];
        let found = problems(crates, &[("cpal", "0.18.2")]);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].contains("fact 1") && found[0].contains("no documentation"));
        assert!(found[1].contains("fact 2") && found[1].contains("no guard"));
        assert!(found[2].contains("fact 3") && found[2].contains("\"gone\""));
    }

    #[test]
    fn what_waits_names_an_open_ticket_and_a_crate_reached_through_a_read_one() {
        let unread_cpal = Entry::Read {
            version: "0.18.2".to_owned(),
            facts: vec![fact(guarded())],
            unread: vec![("linux".to_owned(), "3999".to_owned())],
        };
        let crates = vec![
            ("cpal", unread_cpal),
            ("quad-snd", Entry::Unread("3999".to_owned())),
            ("alsa", Entry::Through("nothing".to_owned())),
            ("lewton", Entry::NoSystem(" ".to_owned())),
        ];
        let locked = [
            ("cpal", "0.18.2"),
            ("quad-snd", "0.2.8"),
            ("alsa", "0.11.0"),
            ("lewton", "0.9.4"),
        ];
        let found = problems(crates, &locked);
        assert_eq!(found.len(), 4, "{found:?}");
        assert!(
            found
                .iter()
                .any(|p| p.starts_with("alsa") && p.contains("nothing"))
        );
        assert!(found.iter().any(|p| p.starts_with("lewton")));
        assert!(
            found
                .iter()
                .any(|p| p.starts_with("cpal") && p.contains("linux"))
        );
        assert!(
            found
                .iter()
                .any(|p| p.starts_with("quad-snd") && p.contains("3999"))
        );
    }

    /// A crate reached through another holds while that one is read and locked: an
    /// entry left of a crate gone from the lock is no facts for what stays.
    #[test]
    fn a_crate_reached_through_one_gone_from_the_lock_fails() {
        let crates = vec![
            ("cpal", read("0.18.2", vec![fact(guarded())])),
            ("alsa", Entry::Through("cpal".to_owned())),
        ];
        let found = problems(crates, &[("alsa", "0.11.0")]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("alsa") && found[0].contains("cpal"),
            "{found:?}"
        );
    }

    /// A test is a function under `#[test]`: not another function of its name, not
    /// one whose attribute went, not the name in a comment or a string.
    #[test]
    fn a_test_guard_is_a_function_under_a_test_attribute() {
        let sources = "pub fn run() {}\n\
                       /// says fn held() in a comment\n\
                       #[test]\n\
                       #[cfg(windows)]\n\
                       fn held() {}\n\
                       #[allow(dead_code)]\n\
                       fn untested() {}\n\
                       const NAMED: &str = \"fn named()\";\n";
        assert!(is_test(sources, "held"));
        assert!(!is_test(sources, "run"), "a function, not a test");
        assert!(!is_test(sources, "untested"), "its attribute isn't #[test]");
        assert!(!is_test(sources, "named"), "a string");
        assert!(!is_test(sources, "gone"));
    }

    /// A backend given up takes its crates out of the lock: their entries say nothing.
    #[test]
    fn an_entry_of_a_crate_no_longer_locked_is_not_held() {
        let crates = vec![
            (
                "cpal",
                read("0.17.0", vec![fact(vec![Guard::Test("gone".to_owned())])]),
            ),
            ("quad-snd", Entry::Retiring("1".to_owned())),
        ];
        assert_eq!(
            problems(crates, &[("serde", "1.0.0")]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_lock_reads_every_version_of_a_crate() {
        let text = "version = 4\n\n[[package]]\nname = \"one\"\nversion = \"1.0.0\"\n\n\
                    [[package]]\nname = \"one\"\nversion = \"2.0.0\"\n";
        let lock = locked(text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(lock["one"], ["1.0.0", "2.0.0"]);
    }
}
