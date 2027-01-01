//! A game's tables of rows, keyed by id: a row names a row of another
//! table by its text id ([`RowRef`]), a typing error is a problem at its
//! file and line before the game runs, and the rules work with a dense
//! number ([`RowId`]) that a save still writes as the text id.
//!
//! 1. Each kind of row is a type of the game's that implements [`Row`]. Its
//!    [`Table`] is an asset kind, read from RON, JSON, CSV or a workbook's
//!    sheet by the formats the game registers. A problem that the load finds
//!    in a sheet's row names its file alone, with no sheet, row or column.
//! 2. The game's data load fills a [`TableSet`] from its files, a table
//!    from as many as it likes ([`TableSet::load`]). Once every file is
//!    read, [`TableLoader::finish`] looks for ids that are empty or written
//!    twice and for references no row answers, and gives every problem at
//!    once.
//! 3. The rules keep [`RowId`]s and read a row with [`TableSet::get`].
//! 4. A save in RON or JSON is written and read inside
//!    [`with_names`], where a `RowId` is its row's text id: the save still
//!    loads after rows are added or put in another order.
//!
//! **Renaming and removing a row.** Players' saves name rows for years. A
//! row that gets another id lists the one it had in [`Row::was`], and each
//! save that names the old id reads as the row. Its old id is never given
//! to another row: a save can't tell the two apart. A save whose type holds
//! a [`SavedRow`] keeps the id of a row that was removed and writes it back,
//! where a bare `RowId` fails the whole save. Neither raises the save's
//! version, as the text is the same. [`with_changes`] says what a save named
//! that has changed.
//!
//! **What a number means.** A [`RowId`] counts the rows in the order they
//! were read, so it holds for one build of the tables. In a binary format
//! (a state's hash and lockstep's messages included) it is that number: a
//! replay's hashes change when rows are added or reordered, the peers of a
//! lockstep game need the same tables, and a save in a binary format must
//! keep names of its own.
//!
//! ```
//! use serde::{Deserialize, Serialize};
//! use shuyi_assets::ron::Ron;
//! use shuyi_assets::table::{Row, RowRef, Table, TableSet};
//! use shuyi_assets::{Bundle, Formats, Layer};
//!
//! #[derive(Debug, PartialEq, Serialize, Deserialize)]
//! struct Good {
//!     id: String,
//!     made_from: Option<RowRef<Good>>,
//! }
//!
//! impl Row for Good {
//!     const NAME: &str = "good";
//!
//!     fn id(&self) -> &str {
//!         &self.id
//!     }
//! }
//!
//! static FILES: &[(&str, &[u8])] = &[(
//!     "data/goods.ron",
//!     br#"[
//!     (id: "bread", made_from: Some("flour")),
//!     (id: "flour", made_from: Some("wheat")),
//! ]"#,
//! )];
//!
//! let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
//! let mut formats = Formats::new();
//! formats.register(Ron::<Table<Good>>::new()).unwrap();
//!
//! let load = TableSet::load(&formats, &bundle).file::<Good>("data/goods");
//! let errors = load.finish().unwrap_err();
//! assert_eq!(errors[0].to_string(), "base/data/goods.ron:3:35: no good \"wheat\"");
//! ```
use crate::prelude::*;

use alloc::collections::BTreeMap;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::ser::{Error as _, Serialize, Serializer};

use crate::error::{ContentError, excerpt};
use crate::fnv;
use crate::format::AssetKind;
use crate::lines::Lines;
use crate::ron_template::in_copy;

mod changes;
mod names;
mod places;
mod saved;
mod set;
mod walk;

pub use changes::{LostRow, RenamedRow, RowChanges};
pub use names::{with_changes, with_names};
pub use saved::SavedRow;
pub use set::{TableLoader, TableSet};

use names::Scope;
use set::Found;

/// One row of a [`Table`]: a type of the game's, with a text id no other
/// row of its kind has. It is `Serialize` so that a [`TableSet`] finds the
/// references in it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a row of a table: it doesn't implement `Row`",
    label = "write `impl Row for {Self}`",
    note = "a row gives `NAME`, what messages call one, and `id`, its text id; it derives `Serialize`",
    note = "the book's chapter: https://shuyi.dev/learn/book/assets-and-formats/"
)]
pub trait Row: Serialize + Send + Sync + 'static {
    /// What messages call one row, in lowercase words: `"item"`.
    const NAME: &str;

    /// Its id, as its file writes it.
    fn id(&self) -> &str;

    /// The ids it had before, oldest or newest first: a save that names one
    /// reads as this row ([module docs](self)). A field of the row holds
    /// them, `#[serde(default)] was: Vec<String>`, and a row renamed twice
    /// lists both.
    ///
    /// A load refuses an old id that a row has now, and one that two rows
    /// list. A [`RowRef`] never reads by an old id: the game's own files
    /// name the row as it is now.
    ///
    /// Two rows may become one, which lists the other's id. A save may then
    /// name the row twice, so a map keyed by it would keep one entry of the
    /// two: read such a save's entries one by one, and add them up.
    fn was(&self) -> &[String] {
        &[]
    }
}

/// The number of a row of kind `T` in its [`Table`], counted from 0: what
/// the rules keep and compare. It holds for one build of the tables
/// ([module docs](self)).
///
/// In a text format it is the row's id, inside [`with_names`]; outside,
/// writing or reading one is an error that says so. In a binary format it
/// is the number.
pub struct RowId<T>(u32, PhantomData<fn() -> T>);

impl<T> RowId<T> {
    /// The row numbered `index`, whether a table has it or not.
    #[must_use]
    pub const fn new(index: u32) -> Self {
        Self(index, PhantomData)
    }

    /// Its number.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.0
    }

    /// Its number, as a place in a list.
    fn place(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

// By hand, as a derive would ask the same of `T`.
impl<T> Clone for RowId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for RowId<T> {}

impl<T> PartialEq for RowId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T> Eq for RowId<T> {}

impl<T> PartialOrd for RowId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for RowId<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<T> Hash for RowId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<T> fmt::Debug for RowId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RowId").field(&self.0).finish()
    }
}

/// What writing or reading a [`RowId`] as text is told outside
/// [`with_names`].
const NO_NAMES: &str = "a RowId is written by name only inside table::with_names(&set, ...): \
                        write and read the save there";

impl<T: Row> Serialize for RowId<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !serializer.is_human_readable() {
            return serializer.serialize_u32(self.0);
        }
        let Some(scope) = names::current() else {
            return Err(S::Error::custom(NO_NAMES));
        };
        match scope.tables.name(*self) {
            Some(name) => serializer.serialize_str(name),
            None => Err(S::Error::custom(format!(
                "no {} number {}",
                T::NAME,
                self.0
            ))),
        }
    }
}

impl<'de, T: Row> Deserialize<'de> for RowId<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            return u32::deserialize(deserializer).map(Self::new);
        }
        deserializer.deserialize_str(Named {
            kind: T::NAME,
            read: |scope, id| scope.find(id).ok_or_else(|| scope.tables.unknown::<T>(id)),
        })
    }
}

/// Reads the id of a row of the kind called `kind`, by the tables current.
struct Named<V> {
    kind: &'static str,
    read: fn(&Scope, &str) -> Result<V, String>,
}

impl<V> Visitor<'_> for Named<V> {
    type Value = V;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the id of a row ({})", self.kind)
    }

    fn visit_str<E: de::Error>(self, id: &str) -> Result<V, E> {
        let scope = names::current().ok_or_else(|| E::custom(NO_NAMES))?;
        (self.read)(&scope, id).map_err(E::custom)
    }
}

/// The message that no row of the kind called `kind` has the id `id`.
fn no_row(kind: &str, id: &str) -> String {
    format!("no {kind} \"{}\"", excerpt(id))
}

/// The message that `id` names a row of the kind called `kind`, of which
/// there is no table.
fn no_table(kind: &str, id: &str) -> String {
    let id = excerpt(id);
    format!("\"{id}\" names a row of a table that isn't loaded ({kind})")
}

/// The [`RowRef::row`] of a reference not resolved yet: no row's number.
const UNRESOLVED: u32 = u32::MAX;

/// A row's reference to a row of kind `T`, written as that row's id. The
/// [`TableSet`] it is loaded in finds the row ([`TableLoader::finish`]).
///
/// It is always written as the text id, in a pack too, and two are equal
/// when their ids are. It may be a map's key: clippy's `mutable_key_type`
/// warns there, as the row found is kept by shared access, and a game's
/// `clippy.toml` may name it in `ignore-interior-mutability`.
#[non_exhaustive]
pub struct RowRef<T> {
    id: Box<str>,
    /// The row's number, once resolved. Shared access writes it: the walk
    /// that finds the references reads the rows.
    row: AtomicU32,
    kind: PhantomData<fn() -> T>,
}

impl<T> RowRef<T> {
    /// A reference to the row with id `id`, not resolved.
    pub fn new(id: impl Into<Box<str>>) -> Self {
        Self {
            id: id.into(),
            row: AtomicU32::new(UNRESOLVED),
            kind: PhantomData,
        }
    }

    /// The id it names.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The row it names: `None` until its [`TableSet`] is loaded, `Some`
    /// in every row of one that is, but in a field the row's `Serialize`
    /// skips or writes as something else, where no load looks.
    #[must_use]
    pub fn row(&self) -> Option<RowId<T>> {
        let row = self.row.load(Relaxed);
        (row != UNRESOLVED).then(|| RowId::new(row))
    }
}

impl<T> Clone for RowRef<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            row: AtomicU32::new(self.row.load(Relaxed)),
            kind: PhantomData,
        }
    }
}

impl<T> PartialEq for RowRef<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<T> Eq for RowRef<T> {}

impl<T> PartialOrd for RowRef<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for RowRef<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl<T> Hash for RowRef<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl<T> fmt::Debug for RowRef<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RowRef").field(&self.id).finish()
    }
}

impl<T: Row> Serialize for RowRef<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // A `TableSet` looking through its rows: the row found is kept, and
        // the walk is told of a reference to none.
        if let Some(found) = names::walked::<T>(&self.id) {
            return match found {
                Found::Row(row) => {
                    self.row.store(row.index(), Relaxed);
                    serializer.serialize_unit()
                }
                Found::Unsure => serializer.serialize_unit(),
                Found::Renamed(now) => walk::tell(serializer, T::NAME, true, &[&self.id, &now]),
                Found::NoRow => walk::tell(serializer, T::NAME, true, &[&self.id]),
                Found::NoTable => walk::tell(serializer, T::NAME, false, &[&self.id]),
                Found::Kept if self.row().is_some() => serializer.serialize_unit(),
                Found::Kept => Err(S::Error::custom(format!(
                    "it writes a copy of the reference to \"{}\", so the row's own finds no row: \
                     write the reference itself",
                    excerpt(&self.id)
                ))),
            };
        }
        serializer.serialize_str(&self.id)
    }
}

impl<'de, T: Row> Deserialize<'de> for RowRef<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Box::<str>::deserialize(deserializer).map(Self::new)
    }
}

/// Where a row was written ([`Table::place`]), shown as errors show it:
/// `base/data/goods.ron:3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Place<'t> {
    /// The file, as errors show it.
    pub file: &'t str,
    /// The line the row starts on: `None` for a baked file, which keeps no
    /// lines, for a workbook's sheet and for a format of the game's own.
    pub line: Option<u32>,
    /// The entry a template made the row for
    /// ([`Ron::templated`](crate::ron::Ron::templated)).
    pub entry: Option<&'t str>,
}

impl fmt::Display for Place<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.file)?;
        self.line.map_or(Ok(()), |line| write!(f, ":{line}"))?;
        let entry = self.entry.map(excerpt);
        entry.map_or(Ok(()), |id| write!(f, " (the copy for \"{id}\")"))
    }
}

impl Place<'_> {
    /// The error `message` about the row written here: what a check of the
    /// game's own reports.
    #[must_use]
    pub fn error(&self, message: impl Into<String>) -> ContentError {
        let mut message = message.into();
        if let Some(id) = self.entry {
            message = in_copy(&message, id);
        }
        let error = ContentError::new(self.file, message);
        match self.line {
            Some(line) => error.at(line, None),
            None => error,
        }
    }
}

/// Where a table's rows were written.
#[derive(Debug, Clone, Default)]
struct Written {
    /// The files, as errors show them.
    files: Vec<String>,
    /// Each row's file, by its place in `files`, and its line, 0 for none.
    rows: Vec<(u32, u32)>,
    /// The entry of each row a template made, by the row's number.
    entries: BTreeMap<u32, String>,
}

/// Every row of kind `T`, in the order they were read, found by id or by
/// number. It is an asset kind: a game registers the formats that read it
/// (`Ron::<Table<Item>>::new()`, `Json::<Table<Item>>::new()`,
/// `Csv::<Table<Item>, Item>::new()`), each a list of rows, and loads it
/// through a [`TableSet`], which checks the ids and keeps where each row
/// was written. It bakes as any kind does, one file at a time.
///
/// Two tables are equal when their rows are, wherever they were written.
#[non_exhaustive]
pub struct Table<T> {
    rows: Vec<T>,
    /// Each id's hash and its row's number, sorted by hash, then by id,
    /// then by number: a search compares numbers, and reads a row's id
    /// only at its hash.
    by_id: Vec<(u64, u32)>,
    /// The hash of each id a row had before ([`Row::was`]) and the row's
    /// number, sorted.
    was: Vec<(u64, u32)>,
    written: Lines<Written>,
}

impl<T> Table<T> {
    /// The row `id`, if the table has it: an id read from a message may be
    /// past its end.
    #[must_use]
    pub fn get(&self, id: RowId<T>) -> Option<&T> {
        self.rows.get(id.place())
    }

    /// How many rows it has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether it has no row.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Every row with its number, in order.
    pub fn iter(&self) -> impl Iterator<Item = (RowId<T>, &T)> {
        (0..).map(RowId::new).zip(&self.rows)
    }

    /// Where the row `id` was written, for a check of the game's own that
    /// runs once everything is read. `None` for a row the table hasn't, and
    /// for a table no [`TableSet`] loaded.
    #[must_use]
    pub fn place(&self, id: RowId<T>) -> Option<Place<'_>> {
        let &(file, line) = self.written.0.rows.get(id.place())?;
        let file = self.written.0.files.get(usize::try_from(file).ok()?)?;
        Some(Place {
            file,
            line: (line > 0).then_some(line),
            entry: self.written.0.entries.get(&id.index()).map(String::as_str),
        })
    }
}

impl<T: Row> Table<T> {
    /// The number of the row with id `id`: the first, when a table no
    /// [`TableSet`] checked has several.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<RowId<T>> {
        let hash = hash_of(id);
        let before =
            |&(other, row): &(u64, u32)| other < hash || (other == hash && self.id_of(row) < id);
        let from = self.by_id.partition_point(before);
        let &(_, row) = self.by_id.get(from)?;
        (self.id_of(row) == id).then(|| RowId::new(row))
    }

    /// The number of the row that had the id `old` before.
    fn renamed(&self, old: &str) -> Option<RowId<T>> {
        let hash = hash_of(old);
        let from = self.was.partition_point(|&(other, _)| other < hash);
        let alike = self.was.iter().skip(from);
        alike
            .take_while(|&&(other, _)| other == hash)
            .map(|&(_, row)| RowId::new(row))
            .find(|&row| {
                let row = self.get(row);
                row.is_some_and(|row| row.was().iter().any(|id| id == old))
            })
    }

    /// The id of the row numbered `row`.
    fn id_of(&self, row: u32) -> &str {
        self.get(RowId::new(row)).map_or("", Row::id)
    }

    /// Adds the rows of `more`, read from the file shown as `file`, each on
    /// its line of `lines` (none for a row past their end). The rows are
    /// found by id again after [`sort`](Self::sort).
    fn append(&mut self, more: Self, file: String, lines: &[u32], entries: &[Option<String>]) {
        let written = &mut self.written.0;
        let first = u32::try_from(written.rows.len()).unwrap_or(u32::MAX);
        let made = (first..).zip(entries);
        written
            .entries
            .extend(made.filter_map(|(row, entry)| Some((row, entry.clone()?))));
        let at = u32::try_from(written.files.len()).unwrap_or(u32::MAX);
        written.files.push(file);
        let lines = lines.iter().copied().chain(core::iter::repeat(0));
        written
            .rows
            .extend(more.rows.iter().zip(lines).map(|(_, line)| (at, line)));
        if self.rows.is_empty() {
            (self.rows, self.by_id, self.was) = (more.rows, more.by_id, more.was);
        } else {
            self.rows.extend(more.rows);
        }
    }

    /// Sorts the rows' numbers by id again, if rows were added since.
    fn sort(&mut self) {
        if self.by_id.len() == self.rows.len() {
            return;
        }
        let rows = (0..).zip(&self.rows);
        let mut by_id: Vec<(u64, u32)> = rows.map(|(at, row)| (hash_of(row.id()), at)).collect();
        // Stable: rows of one id stay in order.
        by_id.sort_by(|&(a, one), &(b, other)| {
            a.cmp(&b)
                .then_with(|| self.id_of(one).cmp(self.id_of(other)))
        });
        self.by_id = by_id;
        let old = (0..).zip(&self.rows);
        self.was = old
            .flat_map(|(at, row)| row.was().iter().map(move |id| (hash_of(id), at)))
            .collect();
        self.was.sort_unstable();
    }
}

/// The hash the rows are searched by.
fn hash_of(id: &str) -> u64 {
    let mut hasher = fnv::Hasher::new();
    hasher.bytes(id.as_bytes());
    hasher.finish()
}

impl<T: Row> From<Vec<T>> for Table<T> {
    fn from(rows: Vec<T>) -> Self {
        let mut table = Self {
            rows,
            by_id: Vec::new(),
            was: Vec::new(),
            written: Lines::default(),
        };
        table.sort();
        table
    }
}

impl<T: Row> AssetKind for Table<T> {
    const NAME: &str = T::NAME;
}

impl<T: PartialEq> PartialEq for Table<T> {
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows
    }
}

impl<T: Eq> Eq for Table<T> {}

impl<T: Clone> Clone for Table<T> {
    fn clone(&self) -> Self {
        Self {
            rows: self.rows.clone(),
            by_id: self.by_id.clone(),
            was: self.was.clone(),
            written: self.written.clone(),
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Table<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Table").field(&self.rows).finish()
    }
}

impl<T: Row> Serialize for Table<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.rows.serialize(serializer)
    }
}

impl<'de, T: Row + Deserialize<'de>> Deserialize<'de> for Table<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<T>::deserialize(deserializer).map(Self::from)
    }
}

#[cfg(test)]
mod tests;
