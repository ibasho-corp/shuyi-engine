//! Whether a path an agent gives stays inside the folder it is read from
//! ([`inside`]): the check the MCP server makes on each output path of a
//! call before it runs the operation (`crate::mcp::path_fields`), and
//! `bake`'s on its `content` folder. The CLI keeps a person's paths as
//! given: a shell is theirs.
//!
//! Its rules are those of a bundle layer's paths (`check_path` in
//! `shuyi-assets`' `bundle.rs`), with a backslash read as a separator
//! instead of refused, as an agent on Windows writes one.

use std::fmt;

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

#[cfg(test)]
mod tests {
    use super::{BadOutput, inside};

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
