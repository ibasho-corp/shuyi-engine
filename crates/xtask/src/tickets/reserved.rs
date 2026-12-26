//! The guard of reserved numbers (ticket 3564): each ticket (`tickets/open/`,
//! `tickets/done/`) or ADR (`docs/adr/`) whose number the base doesn't have
//! needs its ref `refs/shuyi/ids/<kind>/<n>` on `origin`, and the ref's
//! commit must name the PR's head (`<owner>/<repo>:<branch>`): two forks'
//! PRs can share a branch's name. So a number picked by hand, or by an
//! older checkout's `next-id`, fails on the PR's first push, not on `main`
//! (`AGENTS.md` rule 14).
//!
//! The numbers are compared, not the paths: a ticket moved from `open/` to
//! `done/` keeps a number the base has, and a file renamed within the PR is
//! checked by its new number. With `--base` (CI) a failure is an error, and
//! refs that can't be read fail the files they would have cleared, so no
//! new number merges unchecked; a re-run of the job retries. Without it (the
//! local `gates --fast`), each is a warning.

use std::path::Path;

use crate::refs::{self, Ref};

use crate::ids::{self, IdKind};

/// The PR's head and the refs that reserve the new numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Reservations {
    /// `<owner>/<repo>:<branch>`.
    pub owner: String,
    pub refs: Vec<Held>,
}

/// A ref that reserves a number: its name, its commit and the owner the
/// commit names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Held {
    pub name: String,
    pub commit: String,
    pub owner: Option<String>,
}

/// A file whose number the base doesn't have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NewNumber {
    pub kind: IdKind,
    pub number: u32,
    pub path: String,
}

/// The guard's errors and warnings over the checkout at `root`, against
/// `base` (or where `HEAD` left `origin/main`). The PR's head is
/// `head_repo` (or `origin`'s repository) and `branch` (or the current
/// branch).
pub fn check(
    root: &Path,
    base: Option<&str>,
    head_repo: Option<&str>,
    branch: Option<&str>,
) -> (Vec<String>, Vec<String>) {
    let strict = base.is_some();
    let base_paths = match super::base_rev(root, base).and_then(|rev| ids::tree_paths(root, &rev)) {
        Ok(paths) => paths,
        Err(e) => {
            let message = format!("reserved numbers: the base can't be read ({e})");
            return if strict {
                (vec![message], Vec::new())
            } else {
                (Vec::new(), vec![message])
            };
        }
    };
    let local = match ids::listed_paths(root) {
        Ok(local) => local,
        Err(e) => {
            let message = format!("reserved numbers: the checkout can't be listed ({e})");
            return if strict {
                (vec![message], Vec::new())
            } else {
                (Vec::new(), vec![message])
            };
        }
    };
    let added = new_numbers(&local, &base_paths);
    if added.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let owner = head_repo
        .map_or_else(|| ids::origin_repo(root), |repo| Ok(repo.to_string()))
        .and_then(|repo| {
            let branch = branch.map_or_else(|| ids::current_branch(root), |b| Ok(b.to_string()))?;
            Ok(format!("{repo}:{branch}"))
        });
    let found = owner.and_then(|owner| {
        let wanted: Vec<String> = added.iter().map(|n| n.kind.ref_name(n.number)).collect();
        let held: Vec<Ref> = refs::reserved(root, ids::REF_PREFIX)?
            .into_iter()
            .filter(|r| wanted.contains(&r.name))
            .collect();
        let owners = refs::owners(root, &held)?;
        let refs = held
            .into_iter()
            .zip(owners)
            .map(|(r, owner)| Held {
                name: r.name,
                commit: r.commit,
                owner,
            })
            .collect();
        Ok(Reservations { owner, refs })
    });
    judge(&added, found.as_ref(), strict)
}

/// The files of `local` (a checkout's tickets and ADRs) whose number, of
/// their kind, `base`'s paths don't have.
pub(super) fn new_numbers(local: &[String], base: &[String]) -> Vec<NewNumber> {
    IdKind::ALL
        .into_iter()
        .flat_map(|kind| {
            let on_base = kind.numbers(base);
            kind.numbers(local)
                .into_iter()
                .filter(move |(number, _)| !on_base.contains_key(number))
                .map(move |(number, path)| NewNumber { kind, number, path })
        })
        .collect()
}

/// The guard over `added`, given the PR's head and the refs that reserve
/// their numbers with the owner each names (`found`), or why they couldn't
/// be read: errors when `strict`, else warnings.
pub(super) fn judge(
    added: &[NewNumber],
    found: Result<&Reservations, &String>,
    strict: bool,
) -> (Vec<String>, Vec<String>) {
    let problems: Vec<String> = match found {
        Err(e) => added
            .iter()
            .map(|n| {
                format!(
                    "{}: {} may not be reserved for this PR: the reservations can't be read \
                     ({e}); a re-run of the job retries",
                    n.path,
                    n.kind.label(n.number)
                )
            })
            .collect(),
        Ok(Reservations { owner, refs }) => added
            .iter()
            .filter_map(|n| {
                let name = n.kind.ref_name(n.number);
                let label = n.kind.label(n.number);
                let path = &n.path;
                match refs.iter().find(|held| held.name == name) {
                    Some(Held {
                        owner: Some(other), ..
                    }) if ids::same_owner(other, owner) => None,
                    Some(held) => Some(format!(
                        "{path}: {label} is reserved for {} ({name}): the number is another \
                         PR's; take a new one with `cargo xtask next-id {}` and renumber{}",
                        held.owner.as_deref().unwrap_or("no named owner"),
                        next_id_words(n),
                        rename_hint(held, owner, n)
                    )),
                    None => Some(format!(
                        "{path}: {label} is new and not reserved for this PR ({owner}); run \
                         `cargo xtask next-id reserve {} {:04} --for {}` (ticket 3564)",
                        n.kind.word(),
                        n.number,
                        quoted(owner)
                    )),
                }
            })
            .collect(),
    };
    if strict {
        (problems, Vec::new())
    } else {
        (Vec::new(), problems)
    }
}

/// When `held` names another branch of `owner`'s repository, which may be
/// this branch before a rename: how to move the reservation, the delete
/// leased on the commit found, so it never deletes a reservation made since.
fn rename_hint(held: &Held, owner: &str, n: &NewNumber) -> String {
    let same_repo = |a: &str, b: &str| match (a.split_once(':'), b.split_once(':')) {
        (Some((a, _)), Some((b, _))) => a.eq_ignore_ascii_case(b),
        _ => false,
    };
    if held
        .owner
        .as_deref()
        .is_some_and(|holder| same_repo(holder, owner))
    {
        format!(
            ". If that branch is this one before a rename, delete its ref (`git push \
             --force-with-lease={name}:{commit} origin :{name}`; if the lease fails, run the \
             lint again) and run `cargo xtask next-id reserve {} {:04}`",
            n.kind.word(),
            n.number,
            name = held.name,
            commit = held.commit,
        )
    } else {
        String::new()
    }
}

/// `text` as one word of a POSIX shell, quoted: a branch's name may hold
/// `$`, `;` or a quote.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The `next-id` words that take a new number like `n`'s.
fn next_id_words(n: &NewNumber) -> String {
    match n.kind {
        IdKind::Ticket => format!("ticket {:02}", n.number / 100),
        IdKind::Adr => "adr".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_string()).collect()
    }

    const OWNER: &str = "ibasho-corp/shuyi-engine:t3601-x";

    fn base() -> Vec<String> {
        paths(&[
            "tickets/open/3501-a.md",
            "tickets/open/3502-b.md",
            "docs/adr/0000-template.md",
            "docs/adr/0010-c.md",
            "docs/adr/README.md",
        ])
    }

    fn found(refs: &[(&str, Option<&str>)]) -> Reservations {
        Reservations {
            owner: OWNER.to_string(),
            refs: refs
                .iter()
                .map(|(name, owner)| Held {
                    name: (*name).to_string(),
                    commit: "c0ffee".to_string(),
                    owner: owner.map(str::to_string),
                })
                .collect(),
        }
    }

    #[test]
    fn the_owner_is_one_quoted_word_of_the_command() {
        assert_eq!(quoted("o/r:fix-$USER;x"), "'o/r:fix-$USER;x'");
        assert_eq!(quoted("o/r:it's"), "'o/r:it'\\''s'");
        let mut reservations = found(&[]);
        reservations.owner = "fork/r:fix-$USER".to_string();
        let (errors, _) = judge(&added()[..1], Ok(&reservations), true);
        assert!(errors[0].contains("--for 'fork/r:fix-$USER'"), "{errors:?}");
    }

    #[test]
    fn a_new_ticket_and_a_new_adr_are_found_and_a_move_is_not() {
        let local = paths(&[
            "tickets/open/3501-a.md",
            // Moved from open/ to done/: its number is on the base.
            "tickets/done/3502-b.md",
            "tickets/open/3601-new.md",
            "docs/adr/0000-template.md",
            "docs/adr/0010-c.md",
            "docs/adr/0011-new.md",
            "docs/adr/README.md",
        ]);
        let added = new_numbers(&local, &base());
        assert_eq!(
            added,
            vec![
                NewNumber {
                    kind: IdKind::Ticket,
                    number: 3601,
                    path: "tickets/open/3601-new.md".into()
                },
                NewNumber {
                    kind: IdKind::Adr,
                    number: 11,
                    path: "docs/adr/0011-new.md".into()
                },
            ]
        );
    }

    #[test]
    fn a_file_renamed_within_the_pr_is_checked_by_its_new_number() {
        // 3502 became 3602: only the new number is new.
        let local = paths(&["tickets/open/3501-a.md", "tickets/open/3602-b.md"]);
        let added = new_numbers(&local, &base());
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].number, 3602);
    }

    fn added() -> Vec<NewNumber> {
        new_numbers(
            &paths(&["tickets/open/3601-new.md", "docs/adr/0011-new.md"]),
            &base(),
        )
    }

    #[test]
    fn unreserved_numbers_fail_naming_the_command() {
        let (errors, warnings) = judge(&added(), Ok(&found(&[])), true);
        assert_eq!(warnings, Vec::<String>::new());
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(
            errors[0].contains(&format!(
                "cargo xtask next-id reserve ticket 3601 --for '{OWNER}'"
            )),
            "{errors:?}"
        );
        assert!(
            errors[1].contains("cargo xtask next-id reserve adr 0011"),
            "{errors:?}"
        );
    }

    #[test]
    fn numbers_reserved_for_the_pr_pass() {
        let refs = [
            ("refs/shuyi/ids/ticket/3601", Some(OWNER)),
            // GitHub's names compare without case.
            (
                "refs/shuyi/ids/adr/0011",
                Some("Ibasho-Corp/Shuyi-Engine:t3601-x"),
            ),
        ];
        assert_eq!(
            judge(&added(), Ok(&found(&refs)), true),
            (Vec::new(), Vec::new())
        );
    }

    #[test]
    fn a_ref_of_another_branch_or_repository_fails_naming_it() {
        let refs = [
            (
                "refs/shuyi/ids/ticket/3601",
                Some("ibasho-corp/shuyi-engine:t3599-y"),
            ),
            // A fork's PR with the same branch's name.
            ("refs/shuyi/ids/adr/0011", Some("fork/shuyi-engine:t3601-x")),
        ];
        let (errors, _) = judge(&added(), Ok(&found(&refs)), true);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].contains("t3599-y"), "{errors:?}");
        // Another branch of this repository may be this one renamed.
        assert!(errors[0].contains("before a rename"), "{errors:?}");
        assert!(
            errors[0].contains("--force-with-lease=refs/shuyi/ids/ticket/3601:c0ffee"),
            "{errors:?}"
        );
        assert!(!errors[1].contains("before a rename"), "{errors:?}");
        assert!(errors[0].contains("next-id ticket 36"), "{errors:?}");
        assert!(errors[1].contains("fork/shuyi-engine"), "{errors:?}");
        let nameless = [("refs/shuyi/ids/ticket/3601", None)];
        let (errors, _) = judge(&added()[..1], Ok(&found(&nameless)), true);
        assert!(errors[0].contains("no named owner"), "{errors:?}");
    }

    #[test]
    fn unreadable_refs_fail_with_a_base_and_warn_without() {
        let offline = "`git ls-remote origin` failed (offline)".to_string();
        let (errors, warnings) = judge(&added(), Err(&offline), true);
        assert_eq!((errors.len(), warnings.len()), (2, 0), "{errors:?}");
        assert!(errors[0].contains("offline"), "{errors:?}");
        let (errors, warnings) = judge(&added(), Err(&offline), false);
        assert_eq!((errors.len(), warnings.len()), (0, 2), "{warnings:?}");
        let (errors, warnings) = judge(&added(), Ok(&found(&[])), false);
        assert_eq!((errors.len(), warnings.len()), (0, 2), "{warnings:?}");
    }

    #[test]
    fn nothing_new_reads_no_ref() {
        assert_eq!(new_numbers(&base(), &base()), Vec::new());
    }
}

/// The guard over a real checkout and remote: no network.
#[cfg(test)]
mod git_tests {
    use crate::ids::git_tests::{Remote, git};

    use super::*;

    #[test]
    fn a_new_ticket_passes_once_reserved_for_its_branch() {
        let remote = Remote::new("guard");
        let a = remote.clone_as("a");
        let b = remote.clone_as("b");
        std::fs::write(a.join("tickets/open/3601-new.md"), "# x\n").unwrap();
        // Unreserved: a warning locally, an error against a base.
        let (errors, warnings) = check(&a, None, None, None);
        assert_eq!((errors.len(), warnings.len()), (0, 1), "{warnings:?}");
        let (errors, _) = check(&a, Some("origin/main"), None, None);
        assert_eq!(errors.len(), 1, "{errors:?}");
        // Reserved for another branch: fails, naming it.
        let other = format!("{}:tb", ids::origin_repo(&b).unwrap());
        refs::create(&b, "refs/shuyi/ids/ticket/3601", &other).unwrap();
        let (errors, _) = check(&a, Some("origin/main"), None, None);
        assert!(errors[0].contains(":tb"), "{errors:?}");
        for name in remote.refs() {
            git(&remote.bare(), &["update-ref", "-d", &name]);
        }
        // Reserved for this branch, as `next-id` does: passes.
        let mine = ids::checkout_owner(&a).unwrap();
        refs::create(&a, "refs/shuyi/ids/ticket/3601", &mine).unwrap();
        assert_eq!(
            check(&a, Some("origin/main"), None, None),
            (Vec::new(), Vec::new())
        );
        // The same branch's name in another repository fails.
        let (errors, _) = check(&a, Some("origin/main"), Some("fork/x"), Some("ta"));
        assert_eq!(errors.len(), 1, "{errors:?}");
    }

    #[test]
    fn refs_that_cant_be_read_fail_the_files_against_a_base() {
        let remote = Remote::new("guard-offline");
        let a = remote.clone_as("a");
        std::fs::write(a.join("docs/adr/0011-new.md"), "# x\n").unwrap();
        git(&a, &["remote", "set-url", "origin", "nowhere/remote.git"]);
        let (errors, _) = check(&a, Some("origin/main"), Some("o/r"), Some("ta"));
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("can't be read"), "{errors:?}");
        let (errors, warnings) = check(&a, None, Some("o/r"), Some("ta"));
        assert_eq!((errors.len(), warnings.len()), (0, 1), "{warnings:?}");
    }
}
