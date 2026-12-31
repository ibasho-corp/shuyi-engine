//! Save slots: numbered slots and an autosave slot under a player's
//! profile, for any game with more than one save.
//!
//! A slot is two [`Storage`] keys: the save (`p1-save-3`, `p1-save-auto`)
//! and a small [`SlotHeader`] beside it, so a list of slots reads no save.
//! [`SaveSlots`] writes the save first and the header after it. A power cut
//! or a failed write between them leaves a whole save: with no header
//! ([`SlotState::Unreadable`]), or under the older one
//! ([`SlotRead::older_header`]). Both still load.
//!
//! **Nothing unreadable is written over** unless the game says the player
//! said yes ([`SaveSlots::overwrite`]): each slot's save is a
//! [`KeptSave`]. The [`SaveSlotsScreen`](crate::screens::save_slots) is
//! the screen over this.
//!
//! "Newest" is the slot written last ([`SaveSlots::newest`]), never a
//! clock's: each write takes the next number.
//!
//! ```
//! use serde::{Deserialize, Serialize};
//! use shuyi_core::save::SaveFormat;
//! use shuyi_ui::message_log::LogLine;
//! use shuyi_ui::profiles::ProfileId;
//! use shuyi_ui::saves::{SaveSlots, Slot, SlotHeader};
//! use shuyi_ui::storage::{KeepError, Kept, MemoryStorage};
//!
//! #[derive(Debug, PartialEq, Serialize, Deserialize)]
//! struct Run {
//!     version: u32,
//!     floor: u32,
//! }
//!
//! impl SaveFormat for Run {
//!     const NAME: &'static str = "Run";
//!     const VERSION: u32 = 1;
//! }
//!
//! let mut storage = MemoryStorage::new();
//! let mut slots = SaveSlots::<Run>::new(&mut storage, ProfileId::FIRST, 3);
//! let run = Run { version: 1, floor: 4 };
//! let label = LogLine::new("run.floor").with_arg("n", 4);
//! slots.write(Slot::Numbered(2), &run, SlotHeader::new(label, 3600))?;
//! assert_eq!(slots.newest()?, Some(Slot::Numbered(2)));
//! assert_eq!(slots.read(Slot::Numbered(2)).save, Kept::Save(run));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::prelude::*;
use alloc::collections::BTreeSet;
use core::fmt;
use core::marker::PhantomData;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use shuyi_assets::ron::write_save;
use shuyi_core::save::{SaveError, SaveFormat};
use shuyi_core::{StateHash, WallTime, state_hash};

use crate::message_log::LogLine;
use crate::profiles::{ProfileId, ProfileStore};
use crate::storage::{KeepError, Kept, KeptSave, Storage, StorageError};

/// The most numbered slots a game may have.
pub const MAX_SLOTS: u8 = 99;

/// One place a save is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Slot {
    /// A slot the player chooses, counted from 1.
    Numbered(u8),
    /// The slot the game saves into by itself
    /// ([`SaveSlots::autosave`]).
    Auto,
}

impl Slot {
    /// The key of its save, inside a profile: `save-3`, `save-auto`.
    pub fn key(self) -> String {
        match self {
            Self::Numbered(n) => format!("save-{n}"),
            Self::Auto => "save-auto".to_owned(),
        }
    }
}

/// What a list of slots shows of one save, kept beside it.
///
/// Kind 3 of ADR-0039: build it with [`SlotHeader::new`].
/// [`SaveSlots::write`] fills `version`, `written` and `save`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SlotHeader {
    /// The version of the save's format.
    pub version: u32,
    /// What the player reads to tell it from the others: a text key and
    /// its values.
    pub label: LogLine,
    /// How long it was played, in the game's steps; 0 shows no time.
    pub played_steps: u64,
    /// When it was written, for the player to read
    /// ([`Ctx::wall_time`](crate::Ctx::wall_time)): `None` where the
    /// platform gives no time, as in the test Harness.
    pub saved_at: Option<WallTime>,
    /// Which write of the profile's slots this was: the highest is the
    /// newest.
    pub written: u64,
    /// The hash of the save's text, so a header left from before a write
    /// is told.
    pub save: StateHash,
}

impl SlotHeader {
    /// The header of a save shown as `label`, played for `played_steps`.
    pub fn new(label: LogLine, played_steps: u64) -> Self {
        Self {
            version: 0,
            label,
            played_steps,
            saved_at: None,
            written: 0,
            save: StateHash::default(),
        }
    }

    /// The same header written at `at`: what
    /// [`Ctx::wall_time`](crate::Ctx::wall_time) gives.
    #[must_use]
    pub fn with_saved_at(mut self, at: Option<WallTime>) -> Self {
        self.saved_at = at;
        self
    }
}

/// What [`SaveSlots::list`] found in a slot, from its header alone.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SlotState {
    /// Nothing is saved there.
    Empty,
    /// A save of this build's version.
    Saved(SlotHeader),
    /// A save of an older version the format reads: loading it moves it up.
    Migratable(SlotHeader),
    /// A save of a version this build doesn't read: another build's.
    OtherVersion(u32),
    /// A save whose header is missing or damaged: why. The save itself may
    /// still load.
    Unreadable(SaveError),
}

/// What [`SaveSlots::read`] found in a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlotRead<F> {
    /// The save, or why there is none.
    pub save: Kept<F>,
    /// The slot's header, if it reads.
    pub header: Option<SlotHeader>,
    /// The save is newer than its header, which a write left behind: what
    /// the header says is of the save before.
    pub older_header: bool,
}

/// A slot that holds a save, and its header as it reads.
type Held = (Slot, Result<SlotHeader, SaveError>);

/// The save slots of one profile, over the computer's storage.
///
/// ```
/// use shuyi_ui::profiles::ProfileStore;
/// use shuyi_ui::saves::{SaveSlots, SlotState};
/// # use serde::{Deserialize, Serialize};
/// # #[derive(Serialize, Deserialize)]
/// # struct Run { version: u32 }
/// # impl shuyi_core::save::SaveFormat for Run {
/// #     const NAME: &'static str = "Run";
/// #     const VERSION: u32 = 1;
/// # }
///
/// // In a game, `&mut ctx.storage`: the current profile's slots.
/// let mut storage = ProfileStore::default();
/// let slots = SaveSlots::<Run>::of(&mut storage, 3);
/// let listed = slots.list()?;
/// assert_eq!(listed.len(), 4, "the autosave and three");
/// assert!(listed.iter().all(|(_, state)| *state == SlotState::Empty));
/// # Ok::<(), shuyi_ui::storage::StorageError>(())
/// ```
#[non_exhaustive]
pub struct SaveSlots<'a, F> {
    storage: &'a mut dyn Storage,
    profile: ProfileId,
    count: u8,
    format: PhantomData<fn() -> F>,
}

impl<F> fmt::Debug for SaveSlots<'_, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("SaveSlots")
            .field("profile", &self.profile)
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

impl<'a, F: SaveFormat + Serialize + DeserializeOwned> SaveSlots<'a, F> {
    /// The `count` numbered slots (1 to [`MAX_SLOTS`]) and the autosave of
    /// `profile`. `storage` is the computer's, whose keys name their
    /// profile: with a [`ProfileStore`], use [`of`](Self::of).
    pub fn new(storage: &'a mut dyn Storage, profile: ProfileId, count: u8) -> Self {
        Self {
            storage,
            profile,
            count: count.clamp(1, MAX_SLOTS),
            format: PhantomData,
        }
    }

    /// The slots of `store`'s current profile.
    pub fn of(store: &'a mut ProfileStore, count: u8) -> Self {
        let profile = store.profile();
        Self::new(store.computer_mut(), profile, count)
    }

    /// Every slot, the autosave first, then by number.
    fn slots(&self) -> impl Iterator<Item = Slot> + use<F> {
        core::iter::once(Slot::Auto).chain((1..=self.count).map(Slot::Numbered))
    }

    fn has(&self, slot: Slot) -> bool {
        match slot {
            Slot::Numbered(n) => (1..=self.count).contains(&n),
            Slot::Auto => true,
        }
    }

    fn save_key(&self, slot: Slot) -> String {
        self.profile.key(&slot.key())
    }

    fn header_key(&self, slot: Slot) -> String {
        format!("{}-header", self.save_key(slot))
    }

    /// The header of `slot`: `None` if there is none, and why if it
    /// doesn't read.
    fn header(&self, slot: Slot) -> Result<Option<SlotHeader>, SaveError> {
        let unreadable = |e: &dyn fmt::Display| SaveError::Unreadable(e.to_string());
        let text = self.storage.read(&self.header_key(slot));
        text.map_err(|e| unreadable(&e))?
            .map(|text| ron::from_str(&text).map_err(|e| unreadable(&e)))
            .transpose()
    }

    /// The slots that hold a save, each with its header as it reads.
    fn saved(&self) -> Result<Vec<Held>, StorageError> {
        let keys: BTreeSet<String> = self.storage.list()?.into_iter().collect();
        let held = self
            .slots()
            .filter(|&s| keys.contains(&self.save_key(s)))
            .map(|slot| {
                let header = self.header(slot).and_then(|header| {
                    // check-text: not player text (why, for the log)
                    header.ok_or_else(|| SaveError::Unreadable("no header".to_owned()))
                });
                (slot, header)
            });
        Ok(held.collect())
    }

    /// Every slot and what its header says: the autosave first, then 1 to
    /// the count. It reads no save, and one slot's damage hides no other.
    ///
    /// # Errors
    ///
    /// The storage couldn't say what it holds.
    pub fn list(&self) -> Result<Vec<(Slot, SlotState)>, StorageError> {
        let mut saved = self.saved()?.into_iter().peekable();
        let state = |header: Result<SlotHeader, SaveError>| match header {
            Err(why) => SlotState::Unreadable(why),
            Ok(h) if h.version > F::VERSION || h.version < F::OLDEST => {
                SlotState::OtherVersion(h.version)
            }
            Ok(h) if h.version < F::VERSION => SlotState::Migratable(h),
            Ok(h) => SlotState::Saved(h),
        };
        Ok(self
            .slots()
            .map(|slot| {
                let held = saved.next_if(|(s, _)| *s == slot);
                (slot, held.map_or(SlotState::Empty, |(_, h)| state(h)))
            })
            .collect())
    }

    /// The slot written last, by the headers that read: what a game's
    /// Continue opens. The same on every machine.
    ///
    /// # Errors
    ///
    /// The storage couldn't say what it holds.
    pub fn newest(&self) -> Result<Option<Slot>, StorageError> {
        let headers = self.saved()?.into_iter();
        Ok(headers
            .filter_map(|(slot, header)| Some((header.ok()?.written, slot)))
            .max()
            .map(|(_, slot)| slot))
    }

    /// The save in `slot`, read as [`KeptSave::read`] reads one, with its
    /// header. A number past the count holds nothing.
    pub fn read(&self, slot: Slot) -> SlotRead<F> {
        let mut read = SlotRead {
            save: Kept::Nothing,
            header: None,
            older_header: false,
        };
        if !self.has(slot) {
            return read;
        }
        let key = self.save_key(slot);
        read.header = self.header(slot).ok().flatten();
        read.save = KeptSave::<F>::new(key.clone()).read(self.storage);
        if let (Kept::Save(_), Some(header), Ok(Some(text))) =
            (&read.save, &read.header, self.storage.read(&key))
        {
            read.older_header = header.save != hash(&text);
        }
        read
    }

    /// Writes `save` into `slot`, then `header` beside it.
    ///
    /// # Errors
    ///
    /// The save kept is the old one or the new one after any of them.
    /// [`KeepError::WouldOverwrite`] for a slot whose save this build can't
    /// read, or a numbered one whose header is damaged: ask the player,
    /// then [`overwrite`](Self::overwrite). [`KeepError::NoSlot`],
    /// [`KeepError::Save`] and [`KeepError::Storage`].
    pub fn write(&mut self, slot: Slot, save: &F, header: SlotHeader) -> Result<(), KeepError> {
        // The autosave is the game's own: a header a power cut or damage
        // left it with stops no later one.
        if slot != Slot::Auto && self.has(slot) {
            let text = self.storage.read(&self.header_key(slot));
            let text = text.map_err(KeepError::Storage)?;
            if text.is_some_and(|t| ron::from_str::<SlotHeader>(&t).is_err()) {
                return Err(KeepError::WouldOverwrite);
            }
        }
        self.put(slot, save, header, false)
    }

    /// [`write`](Self::write) over whatever the slot holds: once the player
    /// said yes. A damaged save with a good copy before it keeps that copy.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoSlot`], [`KeepError::Save`] and
    /// [`KeepError::Storage`].
    pub fn overwrite(&mut self, slot: Slot, save: &F, header: SlotHeader) -> Result<(), KeepError> {
        self.put(slot, save, header, true)
    }

    /// [`write`](Self::write) into [`Slot::Auto`]: what a game calls where
    /// it wants, at a turn's end or a change of rooms. It never writes a
    /// slot the player chose.
    ///
    /// # Errors
    ///
    /// Those of [`write`](Self::write).
    pub fn autosave(&mut self, save: &F, header: SlotHeader) -> Result<(), KeepError> {
        self.write(Slot::Auto, save, header)
    }

    fn put(
        &mut self,
        slot: Slot,
        save: &F,
        mut header: SlotHeader,
        allowed: bool,
    ) -> Result<(), KeepError> {
        if !self.has(slot) {
            return Err(KeepError::NoSlot);
        }
        let saved = self.saved().map_err(KeepError::Storage)?;
        let last = saved.iter().filter_map(|(_, h)| h.as_ref().ok());
        let last = last.map(|h| h.written).max().unwrap_or(0);
        let text = write_save(save).map_err(KeepError::Save)?;
        header.version = F::VERSION;
        header.written = last.saturating_add(1);
        header.save = hash(&text);
        let written = ron::to_string(&header)
            .map_err(|e| KeepError::Save(SaveError::Unreadable(e.to_string())))?;
        let mut kept = KeptSave::<F>::new(self.save_key(slot));
        if allowed {
            kept.read(self.storage);
            kept.allow_overwrite();
        }
        kept.write(self.storage, save)?;
        let key = self.header_key(slot);
        self.storage
            .write(&key, &written)
            .map_err(KeepError::Storage)
    }

    /// Empties `slot`: its save first, so a cut in between leaves it
    /// [`Empty`](SlotState::Empty). Ask the player first.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoSlot`] and [`KeepError::Storage`].
    pub fn delete(&mut self, slot: Slot) -> Result<(), KeepError> {
        if !self.has(slot) {
            return Err(KeepError::NoSlot);
        }
        let (save, header) = (self.save_key(slot), self.header_key(slot));
        self.storage.delete(&save).map_err(KeepError::Storage)?;
        self.storage.delete(&header).map_err(KeepError::Storage)
    }
}

/// The hash of a save's text. A string always hashes.
fn hash(text: &str) -> StateHash {
    state_hash(text).unwrap_or_default()
}

#[cfg(test)]
mod tests;
