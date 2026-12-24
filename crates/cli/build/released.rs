//! Which kind of build this `shuyi` is (ADR-0261): the release it was built
//! as, or `main`, and its commit. `build.rs` writes the two into the
//! program, and `new`'s default engine reads nothing else. One file for two
//! readers, each including it by `#[path]`: `build.rs`, and the tests.

/// What this build is.
#[derive(Debug, PartialEq, Eq)]
pub struct Built {
    /// Whether it is a release's: its version is then the crate's.
    pub released: bool,
    /// Its commit, 40 hex digits: a release always has it.
    pub commit: Option<String>,
}

/// The build that has:
///
/// - `vcs`: in a crate's package, the text of the `.cargo_vcs_info.json`
///   cargo puts at its root (empty when it is missing); `None` in a
///   checkout. A package is a release, dirty mark or not: the copies
///   `cargo xtask package-files` makes set it.
/// - `named`: `SHUYI_RELEASE_COMMIT`, which the workflow that builds a
///   release's archives sets to the release's commit; empty is unset.
/// - `fetched`: the commit of a checkout that can't move, if it is one.
pub fn built(
    vcs: Option<&str>,
    named: Option<&str>,
    fetched: Option<String>,
) -> Result<Built, String> {
    let release = |commit: &str| Built {
        released: true,
        commit: Some(commit.to_owned()),
    };
    if let Some(vcs) = vcs {
        return sha1(vcs).map(release).ok_or_else(|| {
            "this package of shuyi-cli names no commit: its .cargo_vcs_info.json, which \
             `cargo package` writes in a git checkout, is missing or has no `git.sha1` (ADR-0261)"
                .to_owned()
        });
    }
    match named.filter(|commit| !commit.is_empty()) {
        Some(commit) if is_commit(commit) => Ok(release(commit)),
        Some(other) => Err(format!(
            "SHUYI_RELEASE_COMMIT is no commit of 40 hex digits: {other}"
        )),
        None => Ok(Built {
            released: false,
            commit: fetched.filter(|commit| is_commit(commit)),
        }),
    }
}

/// The `sha1` of a `.cargo_vcs_info.json`.
fn sha1(vcs: &str) -> Option<&str> {
    let (_, after) = vcs.split_once("\"sha1\"")?;
    let commit = after.split('"').nth(1)?;
    is_commit(commit).then_some(commit)
}

fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit())
}
