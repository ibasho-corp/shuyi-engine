//! Save versions: every save names the version of its format that wrote it.
//! A build reads its own version, and the older ones its format chose to
//! ([`SaveFormat::OLDEST`]), each moved up to its own by
//! [`SaveFormat::upgrade`]. Any other is refused. [`SaveHeader`] reads the
//! version of any save, even one whose other fields no longer parse, so the
//! refusal can say "another version" rather than "damaged" ([`SaveError`]).
//! What a save holds, and where it is kept, are the game's.
//!
//! `shuyi-assets` reads and writes a save's text (`ron::read_save` and
//! `ron::write_save`), and `shuyi-ui` keeps one in the player's storage
//! (`storage::KeptSave`).
//!
//! # A new version
//!
//! Raise [`VERSION`](SaveFormat::VERSION) for any change to the saved form,
//! a field added with `#[serde(default)]` too. To go on reading the saves
//! players have, keep the type as it was in a module of its own, `v1` for
//! version 1, never changed again: copies of the types it holds too, each
//! with the `#[serde(rename)]` of the name it was saved under. Then say how
//! it becomes the next version, and `upgrade` runs the steps from the save's
//! version on:
//!
//! ```
//! use serde::{Deserialize, Deserializer};
//! use shuyi_core::save::{SaveFormat, read_version};
//!
//! #[derive(Debug, PartialEq, Deserialize)]
//! struct Best {
//!     version: u32,
//!     /// Minutes and seconds: one count of seconds before version 3.
//!     time: (u32, u32),
//! }
//!
//! mod v1 {
//!     #[derive(serde::Deserialize)]
//!     #[serde(rename = "Best")]
//!     pub struct Best {
//!         pub secs: u32,
//!     }
//! }
//!
//! mod v2 {
//!     #[derive(serde::Deserialize)]
//!     #[serde(rename = "Best")]
//!     pub struct Best {
//!         /// `secs` before.
//!         pub seconds: u32,
//!     }
//! }
//!
//! impl From<v1::Best> for v2::Best {
//!     fn from(old: v1::Best) -> Self {
//!         Self { seconds: old.secs }
//!     }
//! }
//!
//! impl From<v2::Best> for Best {
//!     fn from(old: v2::Best) -> Self {
//!         let time = (old.seconds / 60, old.seconds % 60);
//!         Self { version: Self::VERSION, time }
//!     }
//! }
//!
//! impl SaveFormat for Best {
//!     const NAME: &'static str = "Best";
//!     const VERSION: u32 = 3;
//!     const OLDEST: u32 = 1;
//!
//!     fn upgrade<'de, D: Deserializer<'de>>(version: u32, from: D) -> Result<Self, D::Error> {
//!         let v2 = match version {
//!             1 => v1::Best::deserialize(from)?.into(),
//!             _ => v2::Best::deserialize(from)?,
//!         };
//!         Ok(v2.into())
//!     }
//! }
//!
//! let mut old = ron::Deserializer::from_str("(version:1,secs:90)")?;
//! assert_eq!(read_version(1, &mut old), Ok(Best { version: 3, time: (1, 30) }));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! A version whose only change is a field added with a default needs no
//! frozen type: `upgrade` reads it as `Self` and sets its `version`. A form
//! saved before it had a `version` at all is read by
//! [`UNVERSIONED`](SaveFormat::UNVERSIONED).
//!
//! ## Steps over a value
//!
//! `upgrade` may also read the old save into its text format's own value
//! type and move that up, with no frozen types. That holds only for a save
//! with no enum in it: RON's value forgets the names of variants, so a save
//! with one doesn't come back. The compiler checks none of such a step, so a
//! kept save of each version must (`shuyi_assets::ron::check_saved_forms`).
//!
//! ```
//! use ron::Value;
//! use serde::de::Error;
//! use serde::{Deserialize, Deserializer};
//! use shuyi_core::save::{SaveFormat, read_version};
//!
//! #[derive(Debug, PartialEq, Deserialize)]
//! struct Purse {
//!     version: u32,
//!     coins: u32,
//! }
//!
//! impl SaveFormat for Purse {
//!     const NAME: &'static str = "Purse";
//!     const VERSION: u32 = 2;
//!     const OLDEST: u32 = 1;
//!
//!     fn upgrade<'de, D: Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
//!         let Value::Map(mut save) = Value::deserialize(from)? else {
//!             return Err(D::Error::custom("not a purse"));
//!         };
//!         let key = |name: &str| Value::String(name.to_owned());
//!         // `gold` is `coins` since version 2.
//!         if let Some(gold) = save.remove(&key("gold")) {
//!             save.insert(key("coins"), gold);
//!         }
//!         save.insert(key("version"), Value::Number(Self::VERSION.into()));
//!         Value::Map(save).into_rust().map_err(D::Error::custom)
//!     }
//! }
//!
//! let mut old = ron::Deserializer::from_str("(version:1,gold:7)")?;
//! assert_eq!(read_version(1, &mut old), Ok(Purse { version: 2, coins: 7 }));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## What a version can't see
//!
//! A saved place in something else, such as a
//! [`SequenceRunner`](crate::SequenceRunner)'s in its event sequence, is an
//! index: if the game's files change under it, the save reads and goes on at
//! the wrong place. A game that changes such a sequence raises its save's
//! `VERSION`, and its step decides where the player goes on.

use alloc::string::{String, ToString};
use core::fmt;
use core::marker::PhantomData;

use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, Visitor};

/// A game's save format: the type its saves are read into.
pub trait SaveFormat {
    /// The name the save's type is written under: the struct name a text
    /// format may put before the save's fields.
    const NAME: &'static str;
    /// The version this build writes. Raise it whenever a saved type changes
    /// shape or meaning.
    const VERSION: u32;
    /// The oldest version this build reads: its own alone, unless the format
    /// says otherwise and has an [`upgrade`](Self::upgrade). Raising it
    /// refuses the players' saves below it.
    const OLDEST: u32 = Self::VERSION;
    /// The version a save with no `version` field is read as, for a form
    /// that was saved before it had one. `None` refuses such a save.
    const UNVERSIONED: Option<u32> = None;

    /// Reads a save of an older `version`, from [`OLDEST`](Self::OLDEST) up
    /// to the one before [`VERSION`](Self::VERSION), into the type that
    /// version had, and moves it up a version at a time: the
    /// [module docs](self#a-new-version) show how. What it gives is a save
    /// of this version, whose `version` field says so.
    ///
    /// # Errors
    ///
    /// The reader's, for a damaged save. A format that sets no `OLDEST` has
    /// no older version to read, and leaves this as it is.
    fn upgrade<'de, D: Deserializer<'de>>(version: u32, from: D) -> Result<Self, D::Error>
    where
        Self: Sized,
    {
        let _ = from;
        Err(de::Error::custom(format_args!(
            "{} has no `upgrade` from version {version}",
            Self::NAME
        )))
    }
}

/// Reads the save in `from`, which its [`SaveHeader`] said is of `version`:
/// one of this build's as it is, an older one through
/// [`SaveFormat::upgrade`]. For a game that reads its saves with a serde
/// format of its own; `shuyi_assets::ron::read_save` does it for RON.
///
/// # Errors
///
/// [`SaveError::Newer`] or [`SaveError::TooOld`] for a version this build
/// doesn't read, whatever `from` holds, and [`SaveError::Unreadable`].
pub fn read_version<'de, F, D>(version: u32, from: D) -> Result<F, SaveError>
where
    F: SaveFormat + Deserialize<'de>,
    D: Deserializer<'de>,
{
    let header = SaveHeader::<F>::of(version);
    header.check()?;
    header
        .read(from)
        .map_err(|e| SaveError::Unreadable(e.to_string()))
}

/// Why a save's text isn't a save this build reads.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveError {
    /// A newer build wrote it.
    Newer {
        /// The version that wrote it.
        found: u32,
        /// The newest version this build reads
        /// ([`VERSION`](SaveFormat::VERSION)).
        reads: u32,
    },
    /// An older build wrote it, of a version this build doesn't read.
    TooOld {
        /// The version that wrote it.
        found: u32,
        /// The oldest version this build reads
        /// ([`OLDEST`](SaveFormat::OLDEST)).
        reads: u32,
    },
    /// It is no save of the format, or a damaged one: why, as its reader
    /// says.
    Unreadable(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Newer { found, reads } => write!(
                f,
                "the save is of version {found}, newer than version {reads}, which this build reads"
            ),
            Self::TooOld { found, reads } => write!(
                f,
                "the save is of version {found}, older than version {reads}, which this build reads"
            ),
            Self::Unreadable(why) => write!(f, "the save can't be read: {why}"),
        }
    }
}

impl core::error::Error for SaveError {}

/// Just the version of a save of format `F`: reads any such save,
/// whatever the rest of it holds, in a format that names its fields (RON,
/// JSON).
pub struct SaveHeader<F> {
    /// The version that wrote the save.
    pub version: u32,
    format: PhantomData<fn() -> F>,
}

impl<F: SaveFormat> SaveHeader<F> {
    /// The header of a save of `version`.
    fn of(version: u32) -> Self {
        Self {
            version,
            format: PhantomData,
        }
    }

    /// Whether the save is of the version this build writes,
    /// [`F::VERSION`](SaveFormat::VERSION). One that isn't may still read:
    /// [`check`](Self::check) says.
    pub fn is_current(&self) -> bool {
        self.version == F::VERSION
    }

    /// Refuses a save of a version this build doesn't read, saying which it
    /// is: it reads [`F::OLDEST`](SaveFormat::OLDEST) to
    /// [`F::VERSION`](SaveFormat::VERSION).
    ///
    /// # Errors
    ///
    /// [`SaveError::Newer`] or [`SaveError::TooOld`].
    pub fn check(&self) -> Result<(), SaveError> {
        let found = self.version;
        if found > F::VERSION {
            let reads = F::VERSION;
            return Err(SaveError::Newer { found, reads });
        }
        if found < F::OLDEST {
            let reads = F::OLDEST;
            return Err(SaveError::TooOld { found, reads });
        }
        Ok(())
    }

    /// Reads the whole save this is the header of from `from`, its start:
    /// as it is, or through [`SaveFormat::upgrade`] if it is older.
    /// [`read_version`], with the error of `from`'s own format, which may
    /// know the place.
    ///
    /// # Errors
    ///
    /// The reader's, and what [`check`](Self::check) says.
    pub fn read<'de, D: Deserializer<'de>>(&self, from: D) -> Result<F, D::Error>
    where
        F: Deserialize<'de>,
    {
        self.check().map_err(de::Error::custom)?;
        if self.is_current() {
            F::deserialize(from)
        } else {
            F::upgrade(self.version, from)
        }
    }
}

// By hand rather than derived, so that they ask nothing of `F`.
impl<F> Clone for SaveHeader<F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F> Copy for SaveHeader<F> {}

impl<F> PartialEq for SaveHeader<F> {
    fn eq(&self, other: &Self) -> bool {
        self.version == other.version
    }
}

impl<F> Eq for SaveHeader<F> {}

impl<F> fmt::Debug for SaveHeader<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveHeader")
            .field("version", &self.version)
            .finish()
    }
}

impl<'de, F: SaveFormat> Deserialize<'de> for SaveHeader<F> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = VersionOnly {
            unversioned: F::UNVERSIONED,
        };
        let version = deserializer.deserialize_struct(F::NAME, &["version"], fields)?;
        Ok(Self::of(version))
    }
}

/// A save's fields: its version, and the others, which are skipped.
#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "lowercase")]
enum Field {
    Version,
    #[serde(other)]
    Other,
}

/// Reads a save's `version` and skips its other fields.
struct VersionOnly {
    /// The version of a save that names none, if it may.
    unversioned: Option<u32>,
}

impl<'de> Visitor<'de> for VersionOnly {
    type Value = u32;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a save with a version")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<u32, A::Error> {
        let mut version = None;
        while let Some(field) = map.next_key::<Field>()? {
            match field {
                Field::Version if version.is_some() => {
                    return Err(de::Error::duplicate_field("version"));
                }
                Field::Version => version = Some(map.next_value()?),
                Field::Other => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        version
            .or(self.unversioned)
            .ok_or_else(|| de::Error::missing_field("version"))
    }
}

#[cfg(test)]
mod tests;
