//! [`KeptSave`]: one save of a game's own type in the player's
//! [`Storage`], read and written in one call each, and never written over
//! when it couldn't be read.

use super::{Storage, StorageError};
use crate::prelude::*;
use core::fmt;
use core::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_assets::ron::{read_save, write_save};
use shuyi_core::save::{SaveError, SaveFormat};

/// What a [`KeptSave`] found under its key.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kept<F> {
    /// Nothing is kept yet, as on a player's first run.
    Nothing,
    /// The save, of this version or of an older one its format reads
    /// ([`SaveFormat::upgrade`]); the next write keeps it in this version.
    Save(F),
    /// The save's text is damaged, and this is the one before it, from the
    /// copy the storage keeps ([`Storage::read_previous`]).
    Recovered(F),
    /// A save of a version this build doesn't read: [`SaveError::Newer`] or
    /// [`SaveError::TooOld`].
    OtherVersion(SaveError),
    /// The save's text is damaged, and there is no good copy.
    Damaged(SaveError),
    /// The storage couldn't be read: what is kept is unknown.
    Failed(StorageError),
}

impl<F> Kept<F> {
    /// The save to go on from, recovered or not, if there is one.
    pub fn into_save(self) -> Option<F> {
        match self {
            Self::Save(save) | Self::Recovered(save) => Some(save),
            _ => None,
        }
    }
}

/// Why a [`KeptSave`] wrote nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum KeepError {
    /// What is kept couldn't be read (the last read gave
    /// [`Kept::Recovered`], [`Kept::OtherVersion`], [`Kept::Damaged`] or
    /// [`Kept::Failed`]), and a write would lose it. The game goes on all
    /// the same with [`KeptSave::allow_overwrite`].
    WouldOverwrite,
    /// This build couldn't read the save back from its own text.
    Save(SaveError),
    /// The storage failed.
    Storage(StorageError),
    /// There is no such slot: a number that is 0, or past the count the
    /// game gave its [`SaveSlots`](crate::saves::SaveSlots).
    NoSlot,
}

// check-text: not player text (for the log)
impl fmt::Display for KeepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WouldOverwrite => {
                f.write_str("the save kept couldn't be read, so nothing is written over it")
            }
            Self::Save(e) => write!(f, "the save to write doesn't read back: {e}"),
            Self::Storage(e) => write!(f, "{e}"),
            Self::NoSlot => f.write_str("there is no such save slot"),
        }
    }
}

/// What a write does, by what the last read found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Nothing was read yet: a write reads first.
    NotRead,
    /// A write loses nothing, or the game allowed the loss.
    Open,
    /// A write would lose what is kept.
    Held,
    /// The same, with the copy before it in hand.
    HeldRecovered,
    /// The game goes on from the copy, which a write puts back first.
    GoingOn,
}

/// One save of format `F` in the player's storage, under one key: a call
/// reads it and a call writes it.
///
/// A save it couldn't read, whatever the reason, is never written over: a
/// [`write`](Self::write) after such a read is refused, until a later read
/// works or the game says [`allow_overwrite`](Self::allow_overwrite). So
/// keep the value from the read to the writes (in the game's own data, or
/// its screen); a write through a new one reads first. After a switch of
/// the player's profile, read again: the save under the key is another
/// player's.
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shuyi_core::save::SaveFormat;
/// use shuyi_ui::storage::{KeepError, Kept, KeptSave, MemoryStorage, Storage};
///
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// struct Best {
///     version: u32,
///     score: u32,
/// }
///
/// impl SaveFormat for Best {
///     const NAME: &'static str = "Best";
///     const VERSION: u32 = 1;
/// }
///
/// let mut storage = MemoryStorage::new();
/// let mut kept = KeptSave::<Best>::new("best");
/// assert_eq!(kept.read(&storage), Kept::Nothing);
/// let best = Best { version: Best::VERSION, score: 90 };
/// kept.write(&mut storage, &best)?;
/// assert_eq!(kept.read(&storage), Kept::Save(best));
///
/// // A newer build's save stays as it is.
/// storage.write("best", "(version:2,scores:[90])")?;
/// assert!(matches!(kept.read(&storage), Kept::OtherVersion(_)));
/// let best = Best { version: Best::VERSION, score: 1 };
/// assert_eq!(kept.write(&mut storage, &best), Err(KeepError::WouldOverwrite));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct KeptSave<F> {
    key: String,
    state: State,
    format: PhantomData<fn() -> F>,
}

impl<F> fmt::Debug for KeptSave<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("KeptSave")
            .field("key", &self.key)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl<F> KeptSave<F> {
    /// The save kept under `key` (`^[a-z0-9_-]{1,64}$`), not read yet.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            state: State::NotRead,
            format: PhantomData,
        }
    }

    /// The key it is kept under.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Lets the next writes replace what the last read couldn't give: call
    /// it when the player chose to start over, or to go on from a recovered
    /// save. Going on from one, the next write first puts the copy back
    /// ([`Storage::restore_previous`]), so there is a good save at every
    /// moment. The next [`read`](KeptSave::read) decides anew; before the
    /// first one this does nothing.
    pub fn allow_overwrite(&mut self) {
        self.state = match self.state {
            State::Held => State::Open,
            State::HeldRecovered => State::GoingOn,
            other => other,
        };
    }
}

impl<F: SaveFormat + Serialize + DeserializeOwned> KeptSave<F> {
    /// Reads what `storage` keeps.
    pub fn read(&mut self, storage: &dyn Storage) -> Kept<F> {
        let kept = self.find(storage);
        self.state = match kept {
            Kept::Nothing | Kept::Save(_) => State::Open,
            Kept::Recovered(_) => State::HeldRecovered,
            Kept::OtherVersion(_) | Kept::Damaged(_) | Kept::Failed(_) => State::Held,
        };
        kept
    }

    fn find(&self, storage: &dyn Storage) -> Kept<F> {
        let text = match storage.read(&self.key) {
            Ok(Some(text)) => text,
            Ok(None) => return Kept::Nothing,
            Err(e) => return Kept::Failed(e),
        };
        let damage = match read_save(&text) {
            Ok(save) => return Kept::Save(save),
            Err(e @ SaveError::Unreadable(_)) => e,
            Err(e) => return Kept::OtherVersion(e),
        };
        match storage.read_previous(&self.key) {
            Ok(previous) => previous
                .and_then(|text| read_save(&text).ok())
                .map_or(Kept::Damaged(damage), Kept::Recovered),
            // A copy may be there, for a later read.
            Err(e) => Kept::Failed(e),
        }
    }

    /// Writes `save`, once its text reads back.
    ///
    /// # Errors
    ///
    /// The storage holds what it held, or the new save, after any of them:
    /// [`KeepError::WouldOverwrite`] when the last read (this call's own, if
    /// there was none) couldn't give what is kept, [`KeepError::Save`] for a
    /// save this build couldn't read again, and [`KeepError::Storage`].
    pub fn write(&mut self, storage: &mut dyn Storage, save: &F) -> Result<(), KeepError> {
        if self.state == State::NotRead {
            self.read(storage);
        }
        if matches!(self.state, State::Held | State::HeldRecovered) {
            return Err(KeepError::WouldOverwrite);
        }
        let text = write_save(save).map_err(KeepError::Save)?;
        if self.state == State::GoingOn {
            // Else the write would copy the damaged text over the good copy.
            storage
                .restore_previous(&self.key)
                .map_err(KeepError::Storage)?;
            self.state = State::Open;
        }
        storage.write(&self.key, &text).map_err(KeepError::Storage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{FaultyStorage, MemoryStorage};
    use serde::Deserialize;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Toy {
        version: u32,
        gold: u32,
    }

    impl SaveFormat for Toy {
        const NAME: &'static str = "Toy";
        const VERSION: u32 = 2;
    }

    const KEY: &str = "slot";
    const DAMAGED: &str = "(gold: ";

    fn toy(gold: u32) -> Toy {
        Toy { version: 2, gold }
    }

    fn kept() -> KeptSave<Toy> {
        KeptSave::new(KEY)
    }

    /// A storage whose key was written each of `texts` in turn.
    fn holding(texts: &[&str]) -> MemoryStorage {
        let mut storage = MemoryStorage::new();
        for text in texts {
            storage.write(KEY, text).unwrap();
        }
        storage
    }

    fn text(storage: &dyn Storage) -> Option<String> {
        storage.read(KEY).unwrap()
    }

    #[test]
    fn a_save_reads_and_writes_in_one_call_each() {
        let mut storage = holding(&[]);
        let mut kept = kept();
        assert_eq!(kept.key(), KEY);
        assert_eq!(kept.read(&storage), Kept::Nothing);
        kept.write(&mut storage, &toy(1)).unwrap();
        assert_eq!(kept.read(&storage), Kept::Save(toy(1)));
        kept.write(&mut storage, &toy(2)).unwrap();
        assert_eq!(kept.read(&storage).into_save(), Some(toy(2)));
    }

    /// Each thing a read couldn't give has its own answer, and no write
    /// after it changes the stored text until the game allows it.
    #[test]
    fn what_could_not_be_read_is_told_apart_and_never_written_over() {
        type Case<'a> = (&'a [&'a str], fn(&Kept<Toy>) -> bool, Option<Toy>);

        let newer = SaveError::Newer { found: 3, reads: 2 };
        let older = SaveError::TooOld { found: 1, reads: 2 };
        let cases: [Case<'_>; 5] = [
            (
                &["(version:2,gold:5)", "(version:3)"],
                |k| matches!(k, Kept::OtherVersion(SaveError::Newer { .. })),
                None,
            ),
            (
                &["(version:2,gold:5)", "(version:1)"],
                |k| matches!(k, Kept::OtherVersion(SaveError::TooOld { .. })),
                None,
            ),
            (&[DAMAGED], |k| matches!(k, Kept::Damaged(_)), None),
            // Its copy is no save either.
            (
                &["(version:3)", DAMAGED],
                |k| matches!(k, Kept::Damaged(_)),
                None,
            ),
            (
                &["(version:2,gold:5)", DAMAGED],
                |k| matches!(k, Kept::Recovered(_)),
                Some(toy(5)),
            ),
        ];
        for (texts, is, save) in cases {
            let mut storage = holding(texts);
            let before = text(&storage);
            // Read first, or by the write itself.
            for read in [true, false] {
                let mut kept = kept();
                if read {
                    let found = kept.read(&storage);
                    assert!(is(&found), "{texts:?}: {found:?}");
                    assert_eq!(found.into_save(), save);
                } else {
                    // Nothing is known to be lost yet, so nothing is allowed.
                    kept.allow_overwrite();
                }
                for _ in 0..2 {
                    assert_eq!(
                        kept.write(&mut storage, &toy(9)),
                        Err(KeepError::WouldOverwrite),
                        "{texts:?}"
                    );
                }
                assert_eq!(text(&storage), before);
            }
            let mut kept = kept();
            kept.read(&storage);
            kept.allow_overwrite();
            kept.write(&mut storage, &toy(9)).unwrap();
            assert_eq!(kept.read(&storage), Kept::Save(toy(9)));
            kept.write(&mut storage, &toy(10)).unwrap();
        }
        let of = |text| kept().read(&holding(&[text]));
        assert_eq!(of("(version:3)"), Kept::OtherVersion(newer));
        assert_eq!(of("(version:1)"), Kept::OtherVersion(older));
    }

    /// A read that fails once holds the writes, and one that then works
    /// lets them through.
    #[test]
    fn a_failed_read_holds_the_writes_until_one_works() {
        let mut storage = FaultyStorage::over(holding(&["(version:2,gold:5)"]));
        let mut kept = kept();
        let down = StorageError::Backend("down".to_owned());
        assert_eq!(
            kept.read(&storage.clone().failing_reads()),
            Kept::Failed(down.clone())
        );
        assert_eq!(
            kept.write(&mut storage, &toy(1)),
            Err(KeepError::WouldOverwrite)
        );
        assert_eq!(text(&storage).as_deref(), Some("(version:2,gold:5)"));
        assert_eq!(kept.read(&storage), Kept::Save(toy(5)));
        let mut full = storage.clone().failing_writes();
        assert_eq!(
            kept.write(&mut full, &toy(6)),
            Err(KeepError::Storage(down))
        );
        kept.write(&mut storage, &toy(6)).unwrap();
        assert_eq!(kept.read(&storage), Kept::Save(toy(6)));
    }

    /// Going on from a recovered save, a write that fails at any step
    /// leaves a save that reads, and can be tried again.
    #[test]
    fn going_on_from_the_copy_never_loses_it() {
        for nth in [1, 2] {
            let mut storage =
                FaultyStorage::over(holding(&["(version:2,gold:5)", DAMAGED])).failing_write(nth);
            let mut kept = kept();
            assert_eq!(kept.read(&storage), Kept::Recovered(toy(5)));
            kept.allow_overwrite();
            assert!(kept.write(&mut storage, &toy(6)).is_err());
            assert_eq!(KeptSave::new(KEY).read(&storage).into_save(), Some(toy(5)));
            kept.write(&mut storage, &toy(6)).unwrap();
            assert_eq!(kept.read(&storage), Kept::Save(toy(6)));
            assert_eq!(
                storage.read_previous(KEY).unwrap().as_deref(),
                Some("(version:2,gold:5)")
            );
        }
    }

    /// A copy that couldn't be read may be a good one: the read failed, and
    /// the save isn't called damaged.
    #[test]
    fn a_copy_that_could_not_be_read_is_a_failed_read() {
        #[derive(Debug)]
        struct NoCopy;
        impl Storage for NoCopy {
            fn read(&self, _: &str) -> Result<Option<String>, StorageError> {
                Ok(Some(DAMAGED.to_owned()))
            }
            fn write(&mut self, _: &str, _: &str) -> Result<(), StorageError> {
                Ok(())
            }
            fn delete(&mut self, _: &str) -> Result<(), StorageError> {
                Ok(())
            }
            fn list(&self) -> Result<Vec<String>, StorageError> {
                Ok(Vec::new())
            }
            fn read_previous(&self, _: &str) -> Result<Option<String>, StorageError> {
                Err(StorageError::Backend("down".to_owned()))
            }
        }
        assert!(matches!(kept().read(&NoCopy), Kept::Failed(_)));
    }

    #[test]
    fn a_save_that_does_not_read_back_is_refused_and_the_stored_one_stays() {
        let mut storage = holding(&["(version:2,gold:5)"]);
        let old = Toy {
            version: 1,
            gold: 6,
        };
        let refused = kept().write(&mut storage, &old).unwrap_err();
        assert_eq!(
            refused,
            KeepError::Save(SaveError::TooOld { found: 1, reads: 2 })
        );
        assert_eq!(text(&storage).as_deref(), Some("(version:2,gold:5)"));
    }

    #[test]
    fn it_shows_its_key_and_its_errors_say_why() {
        let shown = format!("{:?}", kept());
        assert!(shown.contains("\"slot\""), "{shown}");
        assert_eq!(
            KeepError::WouldOverwrite.to_string(),
            "the save kept couldn't be read, so nothing is written over it"
        );
        assert_eq!(
            KeepError::Save(SaveError::Unreadable("why".to_owned())).to_string(),
            "the save to write doesn't read back: the save can't be read: why"
        );
        assert_eq!(
            KeepError::Storage(StorageError::Backend("full".to_owned())).to_string(),
            "storage error: full"
        );
    }

    /// A save whose version 1 named its gold `coins`.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Chain {
        version: u32,
        gold: u32,
    }

    impl SaveFormat for Chain {
        const NAME: &'static str = "Toy";
        const VERSION: u32 = 2;
        const OLDEST: u32 = 1;

        fn upgrade<'de, D: serde::Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
            #[derive(Deserialize)]
            #[serde(rename = "Toy")]
            struct V1 {
                coins: u32,
            }
            let gold = V1::deserialize(from)?.coins;
            Ok(Self { version: 2, gold })
        }
    }

    #[test]
    fn an_older_save_its_format_reads_is_the_save_and_a_write_makes_it_new() {
        let old = "(version:1,coins:5)";
        let mut storage = holding(&[old]);
        let mut kept = KeptSave::<Chain>::new(KEY);
        let save = Chain {
            version: 2,
            gold: 5,
        };
        assert_eq!(kept.read(&storage), Kept::Save(save.clone()));
        // Reading writes nothing.
        assert_eq!(text(&storage).as_deref(), Some(old));
        kept.write(&mut storage, &save).unwrap();
        assert_eq!(text(&storage).as_deref(), Some("(version:2,gold:5)"));
        // The copy before a damaged one reads the same way.
        let storage = holding(&[old, DAMAGED]);
        assert_eq!(kept.read(&storage), Kept::Recovered(save));
        let storage = holding(&["(version:0)"]);
        assert_eq!(
            kept.read(&storage),
            Kept::OtherVersion(SaveError::TooOld { found: 0, reads: 1 })
        );
    }
}
