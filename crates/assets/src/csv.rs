//! A game's own table in a CSV file, as a spreadsheet saves it (ADR-0180):
//! [`Csv`], a format of any kind made from a list of rows. For a game's
//! kinds only: the engine's kinds keep RON as their text (ADR-0007 §4), and
//! `Formats::standard()` doesn't register it.
//!
//! A file is a header row, then one row per record. Each row reads into the
//! row type `R` by the header's names (serde's field names), and the rows
//! become the kind (`T: From<Vec<R>>`), so one kind may be read from RON,
//! JSON or CSV. A cell is flat: an integer, a float, a string, a `bool`
//! (`true`, `false`), an enum variant without data (its name), or an
//! `Option` (an empty cell is `None`). Cells and headers are trimmed of
//! spaces. A nested field (a struct, a list, a map) is an error that says
//! to use RON or JSON.
//!
//! ```
//! use serde::Deserialize;
//! use shuyi_assets::csv::Csv;
//! use shuyi_assets::format::{AssetKind, AssetPath, DecodeCx, Format};
//!
//! #[derive(Debug, PartialEq, Deserialize)]
//! struct Price {
//!     item: String,
//!     cost: u32,
//! }
//!
//! #[derive(Debug, PartialEq)]
//! struct Prices(Vec<Price>);
//!
//! impl AssetKind for Prices {
//!     const NAME: &str = "prices";
//! }
//!
//! impl From<Vec<Price>> for Prices {
//!     fn from(rows: Vec<Price>) -> Self {
//!         Self(rows)
//!     }
//! }
//!
//! let format = Csv::<Prices, Price>::new();
//! let file = AssetPath::new("data/prices.csv");
//! let read = format.decode(&file, b"item, cost\nbread, 3\n", &DecodeCx::new());
//! assert_eq!(read, Ok(Prices(vec![Price { item: "bread".into(), cost: 3 }])));
//! ```
use crate::prelude::*;

use core::fmt;
use core::marker::PhantomData;

use serde::de::{self, DeserializeOwned, DeserializeSeed, Error as _, IntoDeserializer, Visitor};

use crate::error::{ContentError, all_ok, codes, line_u32};
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::lines::{LineCounter, Rows};

/// What a nested field is told.
pub const NESTED: &str =
    "a cell holds one value, not a struct, a list or a map; write nested data in RON or JSON";

/// A CSV file of rows `R` that make a kind `T` (`csv`, `.csv`, unless
/// [`Csv::tsv`] or [`Csv::named`] says): a game's data table, whose own
/// checks run after. Its limit is
/// [`TEXT_MAX_BYTES`](crate::format::TEXT_MAX_BYTES). Every bad row is an
/// error at its line, naming the column by its header.
pub struct Csv<T, R> {
    id: &'static str,
    extensions: &'static [&'static str],
    delimiter: u8,
    kind: PhantomData<fn() -> (T, R)>,
}

impl<T, R> Csv<T, R> {
    /// The format `csv`, of `.csv` files, comma-separated.
    pub const fn new() -> Self {
        Self::named("csv", &["csv"], b',')
    }

    /// The format `tsv`, of `.tsv` files, tab-separated.
    pub const fn tsv() -> Self {
        Self::named("tsv", &["tsv"], b'\t')
    }

    /// The format `id`, of files with `extensions`, whose cells are
    /// separated by `delimiter` (an ASCII byte: `b';'`).
    pub const fn named(
        id: &'static str,
        extensions: &'static [&'static str],
        delimiter: u8,
    ) -> Self {
        Self {
            id,
            extensions,
            delimiter,
            kind: PhantomData,
        }
    }
}

impl<T, R> Default for Csv<T, R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, R> fmt::Debug for Csv<T, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Csv")
            .field("id", &self.id)
            .field("extensions", &self.extensions)
            .field("delimiter", &char::from(self.delimiter))
            .finish()
    }
}

impl<T, R> TextFormat for Csv<T, R>
where
    T: AssetKind + From<Vec<R>>,
    R: DeserializeOwned + 'static,
{
    type Asset = T;

    fn id(&self) -> &'static str {
        self.id
    }

    fn extensions(&self) -> &'static [&'static str] {
        self.extensions
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<T, Vec<ContentError>> {
        let (rows, lines) = read_rows(file.shown(), text, self.delimiter)?;
        cx.note_rows(|| Rows { lines, cells: true });
        Ok(T::from(rows))
    }
}

/// The rows of `text`, the file `file`, cells split by `delimiter`, and the
/// line of each; or every error.
fn read_rows<R: DeserializeOwned>(
    file: &str,
    text: &str,
    delimiter: u8,
) -> Result<(Vec<R>, Vec<u32>), Vec<ContentError>> {
    let mut reader = ::csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .trim(::csv::Trim::All)
        .from_reader(text.as_bytes());
    let headers = match reader.headers() {
        Ok(headers) => headers.clone(),
        Err(e) => return Err(vec![csv_error(file, text, &e)]),
    };
    let mut errors = Vec::new();
    if let Some(e) = repeated(file, text, &headers) {
        errors.push(e);
    }
    let names: Vec<&str> = headers.iter().collect();
    let (mut rows, mut lines) = (Vec::new(), Vec::new());
    let mut counter = LineCounter::new(text);
    for record in reader.records() {
        let record = match record {
            Ok(record) => record,
            Err(e) => {
                errors.push(csv_error(file, text, &e));
                continue;
            }
        };
        let line = record
            .position()
            .map_or(1, |at| counter.at(start(text, at)));
        let row = Row {
            names: &names,
            cells: record.iter().collect(),
            at: 0,
        };
        match R::deserialize(row) {
            Ok(row) => {
                rows.push(row);
                lines.push(line);
            }
            Err(e) => errors.push(e.at(file, line)),
        }
    }
    if errors.is_empty() {
        Ok((rows, lines))
    } else {
        Err(errors)
    }
}

/// The error of a header row that names a column twice.
fn repeated(file: &str, text: &str, headers: &::csv::StringRecord) -> Option<ContentError> {
    let names: Vec<&str> = headers.iter().collect();
    let (at, name) = names
        .iter()
        .enumerate()
        .find(|&(at, name)| names[..at].contains(name))?;
    let first = names.iter().position(|n| n == name).unwrap_or(at);
    let message = format!(
        "the header names the column `{name}` twice (columns {} and {})",
        first + 1,
        at + 1
    );
    let line = headers.position().map_or(1, |at| line(text, at));
    Some(
        ContentError::new(file, message)
            .at(line, None)
            .with_code(codes::PARSE),
    )
}

/// `e`, an error of the CSV reader, as an error of `file` at its line.
fn csv_error(file: &str, text: &str, e: &::csv::Error) -> ContentError {
    let (line, message) = match e.kind() {
        ::csv::ErrorKind::UnequalLengths {
            pos,
            expected_len,
            len,
        } => (
            pos.as_ref().map(|at| line(text, at)),
            format!("the row has {len} cells, the header {expected_len}"),
        ),
        _ => (e.position().map(|at| line(text, at)), e.to_string()),
    };
    let error = ContentError::new(file, message).with_code(codes::PARSE);
    match line {
        Some(line) => error.at(line, None),
        None => error,
    }
}

/// The line of `text` where the record at `at` starts, for one record: rows
/// read in order share a [`LineCounter`].
fn line(text: &str, at: &::csv::Position) -> u32 {
    LineCounter::new(text).at(start(text, at))
}

/// The byte of `text` where the record at `at` starts. Lines are counted
/// from it: the crate's own `Position::line` is one short after a CRLF line
/// end, as it ends a record at the `\r` and counts the `\n` into the next.
/// Line ends and blank lines at the position's byte are skipped, as the
/// reader skips them.
fn start(text: &str, at: &::csv::Position) -> usize {
    let bytes = text.as_bytes();
    let byte = usize::try_from(at.byte())
        .unwrap_or(usize::MAX)
        .min(bytes.len());
    let ends = bytes[byte..]
        .iter()
        .take_while(|&&b| b == b'\r' || b == b'\n')
        .count();
    byte + ends
}

/// What reading a row found wrong: the message, and the column's header if
/// it was a cell's.
#[derive(Debug)]
pub(crate) struct RowError {
    pub(crate) column: Option<String>,
    pub(crate) message: String,
}

impl RowError {
    /// The error of a row of `file` at `line`.
    fn at(self, file: &str, line: u32) -> ContentError {
        let message = match self.column {
            Some(column) => format!("column `{column}`: {}", self.message),
            None => self.message,
        };
        ContentError::new(file, message)
            .at(line, None)
            .with_code(codes::PARSE)
    }

    fn nested() -> Self {
        Self::custom(NESTED)
    }
}

impl fmt::Display for RowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RowError {}

impl de::Error for RowError {
    fn custom<M: fmt::Display>(message: M) -> Self {
        Self {
            column: None,
            message: message.to_string(),
        }
    }
}

/// One row, read as a map from the header's names to its cells: a CSV
/// record, or a workbook's row (`sheet`).
pub(crate) struct Row<'r> {
    names: &'r [&'r str],
    cells: Vec<&'r str>,
    /// The cell read next.
    at: usize,
}

#[cfg(feature = "workbook")]
impl<'r> Row<'r> {
    /// The row of `cells` under `names`, one cell for each.
    pub(crate) fn new(names: &'r [&'r str], cells: Vec<&'r str>) -> Self {
        Self {
            names,
            cells,
            at: 0,
        }
    }
}

impl<'de> de::Deserializer<'de> for Row<'_> {
    type Error = RowError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_map(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

impl<'de> de::MapAccess<'de> for Row<'_> {
    type Error = RowError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, RowError> {
        // The record has as many cells as the header has names: the reader
        // refuses any other row.
        match self.names.get(self.at) {
            Some(name) => seed.deserialize((*name).into_deserializer()).map(Some),
            None => Ok(None),
        }
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, RowError> {
        let at = self.at;
        self.at += 1;
        let cell = self.cells.get(at).copied().unwrap_or_default();
        seed.deserialize(Cell(cell)).map_err(|mut e| {
            e.column = self.names.get(at).map(|name| (*name).to_owned());
            e
        })
    }
}

/// One cell's text, read as one flat value.
struct Cell<'c>(&'c str);

impl Cell<'_> {
    fn parse<N: core::str::FromStr>(&self) -> Result<N, RowError>
    where
        N::Err: fmt::Display,
    {
        self.0
            .parse()
            .map_err(|e| RowError::custom(format!("{e}: `{}`", self.0)))
    }
}

/// The `deserialize_*` of each number type: the cell parsed as one.
macro_rules! numbers {
    ($($method:ident $visit:ident)*) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
                visitor.$visit(self.parse()?)
            }
        )*
    };
}

impl<'de> de::Deserializer<'de> for Cell<'_> {
    type Error = RowError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_str(self.0)
    }

    numbers! {
        deserialize_i8 visit_i8 deserialize_i16 visit_i16 deserialize_i32 visit_i32
        deserialize_i64 visit_i64 deserialize_i128 visit_i128
        deserialize_u8 visit_u8 deserialize_u16 visit_u16 deserialize_u32 visit_u32
        deserialize_u64 visit_u64 deserialize_u128 visit_u128
        deserialize_f32 visit_f32 deserialize_f64 visit_f64
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_bool(self.parse()?)
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        let mut chars = self.0.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => visitor.visit_char(c),
            _ => Err(RowError::custom(format!(
                "expected one character, found `{}`",
                self.0
            ))),
        }
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_str(self.0)
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_str(self.0)
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_str(self.0)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_bytes(self.0.as_bytes())
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_bytes(self.0.as_bytes())
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        if self.0.is_empty() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        if self.0.is_empty() {
            visitor.visit_unit()
        } else {
            Err(RowError::custom(format!(
                "expected an empty cell, found `{}`",
                self.0
            )))
        }
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, RowError> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, RowError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, RowError> {
        visitor.visit_enum(self)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RowError> {
        visitor.visit_unit()
    }

    fn deserialize_seq<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }

    fn deserialize_map<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }
}

impl<'de> de::EnumAccess<'de> for Cell<'_> {
    type Error = RowError;
    type Variant = Self;

    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Self), RowError> {
        let variant = seed.deserialize(Cell(self.0))?;
        Ok((variant, self))
    }
}

impl<'de> de::VariantAccess<'de> for Cell<'_> {
    type Error = RowError;

    fn unit_variant(self) -> Result<(), RowError> {
        Ok(())
    }

    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, _seed: S) -> Result<S::Value, RowError> {
        Err(RowError::nested())
    }

    fn tuple_variant<V: Visitor<'de>>(
        self,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, RowError> {
        Err(RowError::nested())
    }
}

#[cfg(test)]
mod tests;
