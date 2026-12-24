//! The games that no page a reader of the engine sees names (ticket 4725,
//! D-2026-12-24.3), until each is out. [`NAMES`] is the one list.
//!
//! - `cargo xtask check-docs` runs [`run`]: it fails on a file of
//!   [`READ`], or a path of one, that holds a name.
//! - `cargo xtask changelog` refuses a done ticket whose title, lines or
//!   migration block would put a name on the site, in `CHANGELOG.md` or in a
//!   Release's text.
//! - `cargo xtask changes` writes its feed through [`scrub`]: the commits'
//!   subjects and the entries already published can't be reworded.
//!
//! A message says where a name is and never the name: it may be copied where
//! people read it.

use std::fs;
use std::io::ErrorKind;
use std::ops::Range;
use std::path::Path;

/// Each game's name, as its words in lower case. It is found in any case,
/// with anything but a letter or a digit between the words (a space, a `-`,
/// a line's end and the next line's `///`) or with nothing between them.
const NAMES: &[&[&str]] = &[&["visions", "of", "shuyi"]];

/// What readers of the engine see: files, and folders whole.
const READ: &[&str] = &[
    "README.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "crates",
    "docs",
    "evals",
    "examples",
    "site",
    "skills",
    "templates",
];

/// The parts of [`READ`] that are the engine's own process and its history.
const PROCESS: &[&str] = &[
    "crates/xtask",
    "docs/adr",
    "docs/carve.md",
    "docs/decisions.md",
    "docs/releasing.md",
    "docs/research",
    "docs/standing-rules.md",
];

/// Checks every file of [`READ`] under `root` that git doesn't ignore, its
/// list read through `git`.
pub fn run(root: &Path, git: &dyn Fn(&[&str]) -> Result<String, String>) -> Vec<String> {
    let mut args = vec![
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ];
    args.extend(READ);
    let listed = match git(&args) {
        Ok(listed) => listed,
        Err(e) => return vec![e],
    };
    let mut errors = Vec::new();
    for file in listed.split('\0').filter(|f| !f.is_empty() && is_read(f)) {
        if names(file) {
            errors.push(format!(
                "{}: its path {WHY}: rename it",
                scrub(file.to_owned())
            ));
        }
        let bytes = match fs::read(root.join(file)) {
            Ok(bytes) => bytes,
            // Deleted, and not committed yet.
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => {
                errors.push(format!("{file}: {e}"));
                continue;
            }
        };
        // A picture or a sound isn't text.
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        for at in find(&text) {
            let line = text[..at.start].matches('\n').count() + 1;
            errors.push(format!(
                "{}:{line}: {WHY}: say \"the game\", or invent a name",
                scrub(file.to_owned())
            ));
        }
    }
    errors
}

/// Why a name is refused.
pub const WHY: &str = "names a game that isn't out yet, where readers of the engine see it \
                       (D-2026-12-24.3; the list is crates/xtask/src/unnamed.rs)";

/// Whether `file`, a path from the root, is one readers see.
fn is_read(file: &str) -> bool {
    !PROCESS.iter().any(|part| {
        file.strip_prefix(part)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// Whether `text` holds a name.
pub fn names(text: &str) -> bool {
    !find(text).is_empty()
}

/// `text` with each name replaced by "the game", or by `the-game` where the
/// name is written with a `-`, as in an address.
pub fn scrub(mut text: String) -> String {
    for at in find(&text).into_iter().rev() {
        let game = if text[at.clone()].contains('-') {
            "the-game"
        } else {
            "the game"
        };
        text.replace_range(at, game);
    }
    text
}

/// Where `text` holds a name, in order.
fn find(text: &str) -> Vec<Range<usize>> {
    let words = words(text);
    let mut found = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let len = NAMES.iter().find_map(|name| {
            let is =
                |range: &Range<usize>, word: &str| text[range.clone()].eq_ignore_ascii_case(word);
            if is(&words[at], &name.concat()) {
                return Some(1);
            }
            let window = words.get(at..at + name.len())?;
            window
                .iter()
                .zip(*name)
                .all(|(range, word)| is(range, word))
                .then_some(name.len())
        });
        if let Some(len) = len {
            found.push(words[at].start..words[at + len - 1].end);
        }
        at += len.unwrap_or(1);
    }
    found
}

/// The runs of letters and digits in `text`.
fn words(text: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices() {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                words.push(from..at);
                start = None;
            }
            _ => {}
        }
    }
    words.extend(start.map(|from| from..text.len()));
    words
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A folder of its own, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("xtask-unnamed-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The first name, its words joined by `between`.
    fn name(between: &str) -> String {
        NAMES[0].join(between)
    }

    #[test]
    fn a_name_is_found_however_it_is_written() {
        for between in [" ", "-", "_", "", "\n", "\r\n/// ", "** **"] {
            let text = format!("Made for {}, in Rust.", name(between));
            assert!(names(&text), "{between:?}");
            assert!(names(&text.to_uppercase()), "{between:?}");
        }
        assert!(names(&name(" ")));
        let [first, rest @ ..] = NAMES[0] else {
            panic!("a name has words");
        };
        for text in [
            String::new(),
            "Shuyi Engine".to_owned(),
            (*first).to_owned(),
            rest.join(" "),
            format!("{first} and {}", rest.join(" ")),
            format!("{}s", name(" ")),
        ] {
            assert!(!names(&text), "{text}");
        }
    }

    #[test]
    fn scrub_takes_every_name_out_and_nothing_else() {
        let text = format!(
            "é {} and `gh --repo o/{} x`; {}",
            name(" "),
            name("-"),
            name("")
        );
        let clean = scrub(text);
        assert_eq!(clean, "é the game and `gh --repo o/the-game x`; the game");
        assert_eq!(scrub(clean.clone()), clean);
    }

    #[test]
    fn a_file_a_reader_sees_fails_with_its_line_and_never_the_name() {
        let scratch = Scratch::new();
        let root = &scratch.0;
        let write = |file: &str, bytes: &[u8]| {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        let named = format!("One.\nTwo, {}\nthree.\n", name("\n"));
        for file in [
            "README.md",
            "docs/carve.md",
            "docs/adr/0001-a.md",
            "docs/carve.md.txt",
            "crates/xtask/src/a.rs",
            "crates/cli/src/a.rs",
        ] {
            write(file, named.as_bytes());
        }
        write("site/fine.md", b"The game.\n");
        write("site/a.png", &[0xff, 0xfe, 0]);
        let path = format!("site/{}.md", name("-"));
        write(&path, b"Fine.\n");
        let git = |args: &[&str]| {
            assert_eq!(args[0], "ls-files");
            assert!(args.ends_with(READ));
            Ok([
                "README.md",
                "docs/carve.md",
                "docs/adr/0001-a.md",
                "docs/carve.md.txt",
                "crates/xtask/src/a.rs",
                "crates/cli/src/a.rs",
                "site/fine.md",
                "site/a.png",
                "site/deleted.md",
                &path,
                "",
            ]
            .join("\0"))
        };
        let errors = run(root, &git);
        let at: Vec<&str> = errors
            .iter()
            .map(|e| e.split(": ").next().unwrap())
            .collect();
        assert_eq!(
            at,
            [
                "README.md:2",
                "docs/carve.md.txt:2",
                "crates/cli/src/a.rs:2",
                "site/the-game.md"
            ]
        );
        assert!(!errors.iter().any(|e| names(e)), "{errors:?}");
        assert_eq!(run(root, &|_| Err("no git".to_owned())), ["no git"]);
    }
}
