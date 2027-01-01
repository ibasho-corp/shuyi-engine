//! Whether a path an agent gives stays inside the folder it is read from
//! ([`inside`]): the check the MCP server makes on each output path of a
//! call before it runs the operation (`crate::mcp::path_fields`), and
//! `bake`'s on its `content` folder. The CLI keeps a person's paths as
//! given: a shell is theirs.
//!
//! Its rules are those of a bundle layer's paths (`check_path` in
//! `shuyi-assets`' `bundle.rs`), with a backslash read as a separator
//! instead of refused, as an agent on Windows writes one.
//!
//! Where a path leads says nothing of what is already there. A run that
//! empties a folder for its output asks [`emptiable`], or takes the folder
//! from [`readied`], whoever gave the path: a person or an agent.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::web::{is_under, resolved};

/// Why a path isn't one from its folder that stays inside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BadOutput {
    /// It is empty, or has an empty or `.` part (`a//b`, `./a`).
    Empty,
    /// It starts at a root, a drive or another machine (`/a`, `\a`,
    /// `C:`, `C:/a`, `\\host\a`).
    Absolute,
    /// It has a `..` part.
    Parent,
    /// A part has a `:`, which Windows reads as a drive or a file's
    /// stream.
    Colon,
}

impl fmt::Display for BadOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "it names no file: an empty path, or an empty or `.` part",
            Self::Absolute => {
                "it starts at a root, a drive or another machine: write it from the folder"
            }
            Self::Parent => "it has a `..` part, which may lead out of the folder",
            Self::Colon => "it has a `:`, which Windows reads as a drive or a stream",
        })
    }
}

/// Whether `given` is a path from its folder that stays inside it: not
/// empty, not absolute, with no `..`, `.`, empty or `:` part, its parts
/// split on `/` and `\` both.
pub(crate) fn inside(given: &str) -> Result<(), BadOutput> {
    if given.is_empty() {
        return Err(BadOutput::Empty);
    }
    if given.starts_with(['/', '\\']) {
        return Err(BadOutput::Absolute);
    }
    let first = given.split(['/', '\\']).next().unwrap_or(given);
    if matches!(first.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic()) {
        return Err(BadOutput::Absolute);
    }
    for part in given.split(['/', '\\']) {
        match part {
            ".." => return Err(BadOutput::Parent),
            "" | "." => return Err(BadOutput::Empty),
            _ if part.contains(':') => return Err(BadOutput::Colon),
            _ => {}
        }
    }
    Ok(())
}

/// Why a folder can't be emptied for a run's output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Unfit {
    /// It is the project's folder or holds it, as an empty path and `.` do.
    Project,
    /// It is, or holds, this `.git` or `Cargo.toml`.
    Keeps(PathBuf),
    /// It is a file.
    File,
    /// It holds files, and nothing says an earlier run made it.
    Unproven,
    /// Its path goes into this link and back out with `..`, which names one
    /// folder to the system and another on paper.
    Link(PathBuf),
    /// It can't be read, or emptied: why.
    Failed(String),
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project => f.write_str("is the project's folder, or holds it"),
            Self::Keeps(kept) => write!(f, "is or holds {}", kept.display()),
            Self::File => f.write_str("is a file, not a folder"),
            Self::Unproven => f.write_str("holds files, and nothing says an earlier run made it"),
            Self::Failed(why) => write!(f, "can't be emptied ({why})"),
            Self::Link(link) => write!(
                f,
                "is named through the link {} and a `..` after it, which don't say one folder",
                link.display()
            ),
        }
    }
}

/// What no output folder is or holds: a repository, or a package.
const KEPT: [&str; 2] = [".git", "Cargo.toml"];

/// The link a `..` of `path` leaves, if one does. A system that follows links
/// goes to the parent of the link's target, and [`resolved`] to the parent
/// of the link.
fn link_left(path: &Path) -> Option<PathBuf> {
    let mut at = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir {
            if fs::symlink_metadata(&at).is_ok_and(|found| found.is_symlink()) {
                return Some(at);
            }
            at.pop();
        } else {
            at.push(part);
        }
    }
    None
}

/// `folder`, absolute with its `.` and `..` worked out, if a run of the
/// project at `project` may empty it for its output: no `..` of it leaves a
/// link, so it is the folder a write to `folder` reaches, it isn't the project's
/// folder and doesn't hold it, neither is nor holds a `.git` or a
/// `Cargo.toml`, and is missing, empty, or one `made_here` says an earlier
/// run made. Removes nothing.
pub(crate) fn emptiable(
    project: &Path,
    folder: &Path,
    made_here: impl FnOnce(&Path) -> bool,
) -> Result<PathBuf, Unfit> {
    if let Some(link) = link_left(folder) {
        return Err(Unfit::Link(link));
    }
    let folder = resolved(folder);
    // As written, and as the disk has it: a link, or another letter case.
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| resolved(path));
    if is_under(project, &folder) || real(project).starts_with(real(&folder)) {
        return Err(Unfit::Project);
    }
    if folder.file_name().is_some_and(is_kept) {
        return Err(Unfit::Keeps(folder));
    }
    let failed = |e: io::Error| Unfit::Failed(e.to_string());
    match fs::metadata(&folder) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(folder),
        Err(e) => return Err(failed(e)),
        Ok(found) if !found.is_dir() => return Err(Unfit::File),
        Ok(_) => {}
    }
    if let Some(kept) = kept_below(&folder).map_err(failed)? {
        return Err(Unfit::Keeps(kept));
    }
    let empty = fs::read_dir(&folder).map_err(failed)?.next().is_none();
    if empty || made_here(&folder) {
        Ok(folder)
    } else {
        Err(Unfit::Unproven)
    }
}

/// Removes `folder` with all it holds, if [`emptiable`] allows it, and
/// answers where to make it anew. An empty folder stays: its parent may not
/// let it be made again.
pub(crate) fn readied(
    project: &Path,
    folder: &Path,
    made_here: impl FnOnce(&Path) -> bool,
) -> Result<PathBuf, Unfit> {
    let folder = emptiable(project, folder, made_here)?;
    if fs::read_dir(&folder).is_ok_and(|mut held| held.next().is_some()) {
        fs::remove_dir_all(&folder).map_err(|e| Unfit::Failed(e.to_string()))?;
    }
    Ok(folder)
}

/// Whether `name` is one of [`KEPT`], in any letter case.
fn is_kept(name: &std::ffi::OsStr) -> bool {
    KEPT.iter().any(|kept| name.eq_ignore_ascii_case(kept))
}

/// The first of [`KEPT`] anywhere under `folder`. A link isn't followed, as
/// removing the folder wouldn't follow it either.
pub(crate) fn kept_below(folder: &Path) -> io::Result<Option<PathBuf>> {
    let mut todo = vec![folder.to_path_buf()];
    while let Some(at) = todo.pop() {
        for entry in fs::read_dir(at)? {
            let entry = entry?;
            if is_kept(&entry.file_name()) {
                return Ok(Some(entry.path()));
            }
            if entry.file_type()?.is_dir() {
                todo.push(entry.path());
            }
        }
    }
    Ok(None)
}

/// Makes `at` a link to the folder `to`: a junction on Windows, which
/// needs no privilege.
#[cfg(test)]
pub(crate) fn link(to: &Path, at: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
    #[cfg(windows)]
    {
        // `mklink` reads a `/` as an option.
        let native = |path: &Path| path.components().collect::<PathBuf>();
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([native(at), native(to)])
            .output()
            .unwrap();
        assert!(made.status.success(), "mklink /J {}", at.display());
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{BadOutput, Unfit, emptiable, inside, link, readied};

    /// A new project's folder for test `name`, with a file of its own.
    fn project(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("shuyi-paths-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("files")).unwrap();
        fs::write(dir.join("files/data.ron"), "()").unwrap();
        dir
    }

    #[test]
    fn a_folder_that_is_missing_empty_or_proven_is_emptied() {
        let root = project("fit");
        let out = root.join("out");
        let never = |_: &Path| false;
        assert!(emptiable(&root, &out, never).unwrap().ends_with("out"));
        assert!(!out.exists(), "a check makes and removes nothing");
        fs::create_dir_all(&out).unwrap();
        readied(&root, &out, never).unwrap();
        assert!(out.is_dir(), "an empty folder stays");
        fs::create_dir_all(out.join("deep")).unwrap();
        fs::write(out.join("deep/old"), "old").unwrap();
        fs::write(out.join("marker"), "").unwrap();
        emptiable(&root, &out, |dir| dir.join("marker").is_file()).unwrap();
        assert!(out.join("deep/old").exists(), "a check removes nothing");
        readied(&root, &out, |dir| dir.join("marker").is_file()).unwrap();
        assert!(!out.exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_folder_that_must_stay_is_refused_and_untouched() {
        let root = project("unfit");
        let always = |_: &Path| true;
        for folder in [
            PathBuf::new(),
            root.join(""),
            root.join("."),
            root.join("files/.."),
            root.join(".."),
            root.clone(),
        ] {
            assert_eq!(
                readied(&root, &folder, always),
                Err(Unfit::Project),
                "{}",
                folder.display()
            );
        }
        for (name, kept) in [("repo", ".git"), ("crate", "deep/Cargo.toml")] {
            let held = root.join(name).join(kept);
            fs::create_dir_all(held.parent().unwrap()).unwrap();
            fs::write(&held, "").unwrap();
            let refused = readied(&root, &root.join(name), always).unwrap_err();
            assert!(matches!(refused, Unfit::Keeps(_)), "{refused}");
            assert!(held.is_file(), "{name}");
        }
        let git = root.join("repo/.git");
        assert!(matches!(readied(&root, &git, always), Err(Unfit::Keeps(_))));
        let file = root.join("files/data.ron");
        assert_eq!(readied(&root, &file, always), Err(Unfit::File));
        let unproven = readied(&root, &root.join("files"), |_| false);
        assert_eq!(unproven, Err(Unfit::Unproven));
        assert!(file.is_file() && git.is_file());
        for unfit in [
            Unfit::Project,
            Unfit::File,
            Unfit::Unproven,
            Unfit::Failed("locked".to_owned()),
        ] {
            assert_ne!(unfit.to_string(), "");
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_project_or_from_it_is_judged_both_ways() {
        use std::os::unix::fs::symlink;
        let root = project("link");
        let other = project("linked");
        let always = |_: &Path| true;
        // The folder leads to the project, though its path doesn't hold it.
        symlink(&root, other.join("back")).unwrap();
        let led = emptiable(&root, &other.join("back"), always);
        assert_eq!(led, Err(Unfit::Project));
        // The path holds the project, though the project leads elsewhere.
        fs::create_dir_all(root.join("holder")).unwrap();
        symlink(&other, root.join("holder/game")).unwrap();
        let held = emptiable(&root.join("holder/game"), &root.join("holder"), always);
        assert_eq!(held, Err(Unfit::Project));
        // A path through a file is no missing folder.
        let through = emptiable(&root, &root.join("files/data.ron/out"), always);
        assert!(matches!(through, Err(Unfit::Failed(_))), "{through:?}");
        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(&other).unwrap();
    }

    #[test]
    fn a_folder_named_through_a_link_and_back_is_never_emptied() {
        let root = project("back");
        let other = project("backed");
        // A system that follows the link reads `link/../voice` as `other`'s
        // `voice`, and on paper it is the project's.
        fs::create_dir_all(other.join("sub")).unwrap();
        link(&other.join("sub"), &root.join("link"));
        for held in [&root, &other] {
            fs::create_dir_all(held.join("voice")).unwrap();
            fs::write(held.join("voice/mine"), "mine").unwrap();
        }
        let named = root.join("link").join("..").join("voice");
        let refused = readied(&root, &named, |_| true).unwrap_err();
        assert!(matches!(refused, Unfit::Link(_)), "{refused}");
        assert!(refused.to_string().contains("link"), "{refused}");
        assert!(root.join("voice/mine").is_file() && other.join("voice/mine").is_file());
        // A `..` that leaves no link is worked out as before.
        let plain = root.join("files").join("..").join("voice");
        readied(&root, &plain, |_| true).unwrap();
        assert!(!root.join("voice").exists());
        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(&other).unwrap();
    }

    /// Each file of the crate that removes a whole folder outside its tests:
    /// how many times, and why none of those can remove a maker's files.
    /// A new one of a path someone gave goes through [`readied`].
    const REMOVES_FOLDERS: &[(&str, usize, &str)] = &[
        (
            "bench.rs",
            2,
            "a scenario's working folder, under the run's own `runs`",
        ),
        ("contract/paths.rs", 1, "`readied`, which checks the folder"),
        (
            "export.rs",
            1,
            "`fresh`: a folder the export names for itself inside its `out`",
        ),
        (
            "export/disclosure.rs",
            2,
            "what a refused export just made, and the folder of its web build",
        ),
        (
            "export/playdate.rs",
            2,
            "its own baked audio, moved out, and the `.pdx` it is about to make",
        ),
        (
            "export/recipient.rs",
            1,
            "a recipient's copy that `fresh` had just made",
        ),
        (
            "export/recipient/ledger.rs",
            2,
            "temporary folders of this process",
        ),
        (
            "export/try_package.rs",
            1,
            "its own run's folder under `target/try-package`, on drop",
        ),
        (
            "export/web.rs",
            1,
            "the package's folder it had just copied, on a refusal",
        ),
        ("repos/host.rs", 1, "a temporary folder, on drop"),
        (
            "skills/install.rs",
            1,
            "a game's `.claude/skills/shuyi-*`, the pack's copy, which `skills` writes anew",
        ),
        (
            "web.rs",
            3,
            "its staging folder, and what is in `web.dist` after `refuse_dist`",
        ),
        ("worktrees/seed.rs", 1, "its own `.seeding` staging folder"),
    ];

    /// `text` up to its first test module written in it: a `mod` declared
    /// for tests elsewhere (`mod tests;`) ends nothing.
    fn outside_tests(text: &str) -> &str {
        let marked = "\n#[cfg(test)]\nmod ";
        let inline = text.match_indices(marked).find(|&(at, _)| {
            let line = text[at + marked.len()..].lines().next();
            line.is_some_and(|line| line.ends_with('{'))
        });
        inline.map_or(text, |(at, _)| &text[..at])
    }

    /// Every `.rs` file under `dir` that isn't a test's, by its path from
    /// `src` with `/`.
    fn sources(src: &Path, dir: &Path, found: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                if entry.file_name() != "tests" {
                    sources(src, &path, found);
                }
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path
                    .file_stem()
                    .is_some_and(|stem| stem.to_string_lossy().ends_with("tests"))
            {
                let from = path.strip_prefix(src).unwrap().to_string_lossy();
                let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
                found.push((from.replace(std::path::MAIN_SEPARATOR, "/"), text));
            }
        }
    }

    #[test]
    fn a_whole_folder_is_removed_only_where_the_list_says_why_it_is_safe() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        sources(&src, &src, &mut found);
        let mut removes: Vec<(String, usize)> = found
            .into_iter()
            .filter_map(|(file, text)| {
                let count = outside_tests(&text)
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("//"))
                    .filter(|line| line.contains("remove_dir_all"))
                    .count();
                (count > 0).then_some((file, count))
            })
            .collect();
        removes.sort();
        let listed: Vec<(String, usize)> = REMOVES_FOLDERS
            .iter()
            .map(|&(file, count, _)| (file.to_owned(), count))
            .collect();
        assert_eq!(
            removes, listed,
            "a folder someone names is emptied by `contract::paths::readied`; another removal \
             is listed in REMOVES_FOLDERS with why it is safe"
        );
    }

    #[test]
    fn a_path_leaving_the_folder_is_refused() {
        let refused = [
            ("", BadOutput::Empty),
            (".", BadOutput::Empty),
            ("a//b", BadOutput::Empty),
            ("a/./b", BadOutput::Empty),
            ("a/", BadOutput::Empty),
            ("a/../b", BadOutput::Parent),
            ("..", BadOutput::Parent),
            ("a\\..\\..\\b", BadOutput::Parent),
            ("/a", BadOutput::Absolute),
            ("\\a", BadOutput::Absolute),
            ("C:", BadOutput::Absolute),
            ("C:/a", BadOutput::Absolute),
            ("c:\\a", BadOutput::Absolute),
            ("C:a", BadOutput::Absolute),
            ("\\\\h\\a", BadOutput::Absolute),
            ("//h/a", BadOutput::Absolute),
            ("a/b:c", BadOutput::Colon),
        ];
        for (path, why) in refused {
            assert_eq!(inside(path), Err(why), "{path:?}");
        }
    }

    #[test]
    fn a_path_inside_the_folder_is_taken() {
        for path in [
            "a",
            "a/b.gif",
            "a\\b.gif",
            "a.b/c",
            "clips/a.gif",
            "..a/b..",
            "a b/c",
        ] {
            assert_eq!(inside(path), Ok(()), "{path:?}");
        }
    }

    #[test]
    fn each_problem_says_what_it_is() {
        assert!(BadOutput::Parent.to_string().contains("`..`"));
        assert!(BadOutput::Absolute.to_string().contains("root"));
    }
}
