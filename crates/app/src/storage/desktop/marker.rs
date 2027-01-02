//! The marker of a move, [`MARKER`] in the new folder: which files the
//! move makes, and whether they are all there.
//!
//! It is only ever written at its end, so that one cut short still says
//! what was true before the cut: a list without its `end` was written
//! before any file was copied, and a `done` cut short is not done.
//!
//! ```text
//! storage-move 1
//! file settings.ron
//! file exports/slot-1.ron
//! end
//! done
//! ```

use std::io;
use std::path::{Component, Path, PathBuf};

/// The marker's name. Not a key's: it ends in neither `.ron` nor
/// `.ron.bak`.
pub(super) const MARKER: &str = "storage-move.txt";

/// The first line: the format and its version.
const HEAD: &str = "storage-move 1\n";
const FILE: &str = "file ";
const END: &str = "end\n";
/// What makes a whole list a finished move.
pub(super) const DONE: &[u8] = b"done\n";

/// Where a move is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum State {
    /// The marker isn't whole: no file was copied yet.
    Unwritten,
    /// Some of these files are copied, perhaps one of them in part. Every
    /// old file is still there.
    Copying(Vec<PathBuf>),
    /// Every file is copied and flushed. Old files may be gone.
    Done,
}

/// The marker of a move that makes `files`, in the state
/// [`State::Copying`]. A file whose name has no line of its own here is an
/// error.
pub(super) fn list(files: &[PathBuf]) -> io::Result<Vec<u8>> {
    let mut text = HEAD.to_owned();
    for file in files {
        let line = file.to_str().filter(|line| !line.contains('\n'));
        let line = line.ok_or_else(|| {
            // check-text: not player text (a line for the log)
            let why = format!("{} has a name a move can't list", file.display());
            io::Error::new(io::ErrorKind::InvalidData, why)
        })?;
        text.push_str(FILE);
        text.push_str(line);
        text.push('\n');
    }
    text.push_str(END);
    Ok(text.into_bytes())
}

/// What a marker says.
pub(super) fn read(marker: &[u8]) -> State {
    match read_list(marker) {
        None => State::Unwritten,
        Some((_, rest)) if rest == DONE => State::Done,
        Some((files, _)) => State::Copying(files),
    }
}

/// The files of a whole list, and what follows it. `None` too for a list
/// with a path that leaves the folder, which no move writes.
fn read_list(marker: &[u8]) -> Option<(Vec<PathBuf>, &[u8])> {
    let mut rest = marker.strip_prefix(HEAD.as_bytes())?;
    let mut files = Vec::new();
    loop {
        if let Some(after) = rest.strip_prefix(END.as_bytes()) {
            return Some((files, after));
        }
        let line = rest.strip_prefix(FILE.as_bytes())?;
        let length = line.iter().position(|&byte| byte == b'\n')?;
        let file = Path::new(std::str::from_utf8(&line[..length]).ok()?);
        let inside = |part| matches!(part, Component::Normal(_));
        if length == 0 || !file.components().all(inside) {
            return None;
        }
        files.push(file.to_owned());
        rest = &line[length + 1..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<PathBuf> {
        ["settings.ron", "end", "exports/slot-1.ron"]
            .map(PathBuf::from)
            .to_vec()
    }

    #[test]
    fn a_marker_cut_at_any_byte_says_what_was_true_before_the_cut() {
        let list = list(&files()).unwrap();
        let whole = [&list[..], DONE].concat();
        assert_eq!(read(&whole), State::Done);
        for cut in 0..whole.len() {
            let says = if cut < list.len() {
                State::Unwritten
            } else {
                State::Copying(files())
            };
            assert_eq!(read(&whole[..cut]), says, "{cut} bytes");
        }
        // A power cut can leave zeros for the bytes that weren't flushed.
        let zeros = [&list[..], &[0; DONE.len()]].concat();
        assert_eq!(read(&zeros), State::Copying(files()));
        assert_eq!(
            read(&[whole, b"more".to_vec()].concat()),
            State::Copying(files())
        );
    }

    #[test]
    fn a_marker_that_names_a_file_outside_the_folder_is_not_read() {
        for path in ["../settings.ron", "/settings.ron", "a/../../b.ron", ""] {
            let marker = format!("{HEAD}{FILE}{path}\n{END}");
            assert_eq!(read(marker.as_bytes()), State::Unwritten, "{path:?}");
        }
    }

    #[test]
    fn a_name_with_a_line_break_cannot_be_listed() {
        assert!(list(&[PathBuf::from("a\nb.ron")]).is_err());
    }
}
