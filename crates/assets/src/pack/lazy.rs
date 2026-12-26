//! A pack read whole, opened by its index ([`Pack::open_lazy`], ADR-0234):
//! opening it checks the header and the index alone, and each file is
//! checked and unpacked the first time it is read, then kept for the life of
//! the pack. A file the game never reads is never checked, unpacked or kept.
use crate::prelude::*;

use alloc::borrow::Cow;

use once_cell::race::OnceBox;

use super::{Entry, FileError, Pack, PackError, PackInfo, Problem, index, layout, unpack};
use crate::bundle::{Files, Layer, Unread};

/// What reading one file of a [`LazyPack`] gave: its bytes, unpacked, or why
/// they were refused.
type Slot<'a> = OnceBox<Result<Cow<'a, [u8]>, PackError>>;

/// A pack read whole, opened by its index ([`Pack::open_lazy`]): its bytes
/// (`'a`), its index, and one slot a file, set on the file's first read.
///
/// A file kept as it is borrows the pack's bytes; a compressed one is
/// unpacked into memory of its own on its first read, and kept. A file whose
/// bytes are refused (changed since the bake, or broken) reads as missing,
/// every time, and the layer's [`problems`](Layer::problems) list it once.
#[non_exhaustive]
pub struct LazyPack<'a> {
    info: PackInfo,
    /// Its files, in path order.
    entries: Vec<Entry>,
    /// The files' bytes: the pack after its header and index.
    data: &'a [u8],
    /// Each file's first read, in the order of `entries`.
    slots: Box<[Slot<'a>]>,
}

impl core::fmt::Debug for LazyPack<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LazyPack")
            .field("info", &self.info)
            .field("files", &self.entries.len())
            .finish_non_exhaustive()
    }
}

impl<'a> Pack<'a> {
    /// The pack `bytes`, opened by its header and index alone, if it is of
    /// this engine's [`VERSION`](super::VERSION), was baked with `stamp`,
    /// and its index holds together: what a game does with a pack it reads
    /// whole at start (ADR-0234). Each file is checked and unpacked the
    /// first time it is read ([`LazyPack::get`]), so a file changed in the
    /// pack is found then, not here, and every other file still reads.
    /// [`open`](Self::open) checks every file at once, for a tool.
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use shuyi_assets::bundle::Bundle;
    /// use shuyi_assets::pack::{self, Content, Pack, PackInfo};
    /// use shuyi_core::ContentHash;
    ///
    /// let info = PackInfo::new("my-game 1", None, ContentHash(1));
    /// let files = BTreeMap::from([("a.txt".to_owned(), Content::Raw(b"a".to_vec()))]);
    /// let bytes: &'static [u8] = pack::write(&info, &files).leak();
    /// let pack = Pack::open_lazy(bytes, "my-game 1").unwrap();
    /// assert_eq!(pack.get("a.txt"), Some(&b"a"[..]));
    /// let bundle = Bundle::new(vec![pack.into_layer("pack")]);
    /// assert_eq!(bundle.file("a.txt").as_deref(), Some("a"));
    /// ```
    ///
    /// # Errors
    ///
    /// As [`open`](Self::open)'s, but for a file's own bytes changed or
    /// broken, which only its read finds.
    pub fn open_lazy(bytes: &'a [u8], stamp: &str) -> Result<LazyPack<'a>, PackError> {
        let (listing, data) = index(bytes)?;
        if listing.info.stamp != stamp {
            return Err(PackError::Stamp {
                found: listing.info.stamp,
                expected: stamp.to_owned(),
            });
        }
        layout(&listing.entries, data.len())?;
        let slots = listing.entries.iter().map(|_| OnceBox::new()).collect();
        Ok(LazyPack {
            info: listing.info,
            entries: listing.entries,
            data,
            slots,
        })
    }
}

impl<'a> LazyPack<'a> {
    /// What the pack says of itself.
    pub fn info(&self) -> &PackInfo {
        &self.info
    }

    /// The paths of its files, in path order: read from the index alone.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|entry| entry.path.as_str())
    }

    /// The bytes of the file at `path`, unpacked, if the pack has it and
    /// its bytes are the ones baked: checked and unpacked on its first read,
    /// and kept for the next.
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.slot(self.find(path)?).as_deref().ok()
    }

    /// The place of the file at `path` in the index.
    fn find(&self, path: &str) -> Option<usize> {
        self.entries
            .binary_search_by(|entry| entry.path.as_str().cmp(path))
            .ok()
    }

    /// The file at `at`, read: checked and unpacked by the first read, which
    /// sets its slot, and the same for every read after.
    fn slot(&self, at: usize) -> &Result<Cow<'a, [u8]>, PackError> {
        self.slots[at].get_or_init(|| Box::new(unpack(&self.entries[at], self.data)))
    }
}

impl LazyPack<'static> {
    /// A bundle layer of the pack's files, shown as `name`, standing for the
    /// bundle it was baked from ([`Layer::standing_for`]). Its listings
    /// read the index alone; a file is checked and unpacked when the bundle
    /// first asks for it, and lent (`Cow::Borrowed`) from then on. The pack
    /// is kept for the rest of the run (leaked once, ADR-0128 §1), as a pack
    /// opened whole is ([`Pack::into_layer`]).
    pub fn into_layer(self, name: &'static str) -> Layer {
        let content = self.info.content;
        let files: &'static Self = Box::leak(Box::new(self));
        Layer::of(name, Files::Pack(files)).standing_for(content)
    }

    /// The bytes of the file at `path` as a layer reads them: lent once
    /// checked, [`Unread`] when they are refused, `None` when the pack has
    /// no such file.
    pub(crate) fn read(&'static self, path: &str) -> Option<Result<Cow<'static, [u8]>, Unread>> {
        let at = self.find(path)?;
        Some(match self.slot(at) {
            Ok(bytes) => Ok(Cow::Borrowed(&**bytes)),
            Err(_) => Err(Unread),
        })
    }

    /// Whether the pack has a file at `path`: read from the index alone.
    pub(crate) fn has(&self, path: &str) -> bool {
        self.find(path).is_some()
    }

    /// The paths of its files, sorted, for the life of the program.
    pub(crate) fn listed(&'static self) -> impl Iterator<Item = &'static str> {
        self.entries.iter().map(|entry| entry.path.as_str())
    }

    /// Every file read so far whose bytes were refused, once each, with
    /// why, in path order: for the backend to log. A file not read yet
    /// isn't one, whatever its bytes.
    pub(crate) fn problems(&'static self) -> Vec<Problem> {
        self.entries
            .iter()
            .zip(&self.slots)
            .filter_map(|(entry, slot)| match slot.get()? {
                Ok(_) => None,
                Err(error) => Some(Problem {
                    path: entry.path.as_str(),
                    error: FileError::Pack(error.clone()),
                }),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
