//! A game's own table read from one sheet of a workbook, XLSX or ODS, as a
//! designer saves it (ADR-0283): [`Workbook`], a format of any kind made
//! from a list of rows, behind the `workbook` feature. For a game's kinds
//! only, as [`csv::Csv`](crate::csv::Csv) is: `Formats::standard()` doesn't
//! register it.
//!
//! The sheet and its header row come from the file's import settings
//! ([`SheetSettings`], section `table` of `items.xlsx.meta`): the first
//! sheet and row 0 (the sheet's row 1) without them. Below the header row,
//! each row that has a value reads into the row type `R` as a CSV row does,
//! a number as the shortest text that reads back to the same value, a bool
//! as `true` or `false`, an empty cell as empty text. A formula cell is read
//! as the value the program that saved it cached; no formula is evaluated. A
//! date, a time or an error cell is refused. A column whose header cell is
//! empty is not part of the table. Every error names the sheet, the row and
//! the column.
//!
//! ```no_run
//! use serde::Deserialize;
//! use shuyi_assets::format::{AssetKind, Formats};
//! use shuyi_assets::sheet::Workbook;
//!
//! #[derive(Deserialize)]
//! struct Price {
//!     item: String,
//!     cost: u32,
//! }
//!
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
//! let mut formats = Formats::standard();
//! formats.register(Workbook::<Prices, Price>::new())?; // `.xlsx`
//! formats.register(Workbook::<Prices, Price>::ods())?; // `.ods`
//! # Ok::<(), shuyi_assets::format::RegisterError>(())
//! ```
use crate::prelude::*;

use alloc::collections::BTreeMap;
use core::fmt;
use core::marker::PhantomData;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::csv::Row;
use crate::error::{ContentError, codes};
use crate::format::{AssetKind, AssetPath, DecodeCx, Format};
use crate::import_settings::ImportSettings;

mod book;

/// Which sheet of a workbook is the table, in its import settings:
/// `(table: (sheet: "Items", header_row: 2))`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct SheetSettings {
    /// The sheet's name; the first sheet when empty.
    pub sheet: String,
    /// The row that names the columns, counted from 0: 0 is the sheet's
    /// row 1.
    pub header_row: u32,
}

impl ImportSettings for SheetSettings {
    const SECTION: &str = "table";
}

/// One sheet of a workbook's rows `R`, which make a kind `T`: a game's data
/// table, whose own checks run after. It reads XLSX and ODS alike, whatever
/// its id ([`Workbook::new`] is `xlsx`, [`Workbook::ods`] is `ods`).
pub struct Workbook<T, R> {
    id: &'static str,
    extensions: &'static [&'static str],
    kind: PhantomData<fn() -> (T, R)>,
}

impl<T, R> Workbook<T, R> {
    /// The format `xlsx`, of `.xlsx` files.
    pub const fn new() -> Self {
        Self::named("xlsx", &["xlsx"])
    }

    /// The format `ods`, of `.ods` files.
    pub const fn ods() -> Self {
        Self::named("ods", &["ods"])
    }

    /// The format `id`, of workbooks with `extensions`.
    pub const fn named(id: &'static str, extensions: &'static [&'static str]) -> Self {
        Self {
            id,
            extensions,
            kind: PhantomData,
        }
    }
}

impl<T, R> Default for Workbook<T, R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, R> fmt::Debug for Workbook<T, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Workbook")
            .field("id", &self.id)
            .field("extensions", &self.extensions)
            .finish()
    }
}

impl<T, R> Format for Workbook<T, R>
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

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<T, Vec<ContentError>> {
        let settings: SheetSettings = cx.import_settings(file)?;
        let sheet = book::read(bytes, &settings.sheet).map_err(|e| vec![e.of(file.shown())])?;
        rows(file.shown(), &sheet, settings.header_row).map(T::from)
    }
}

/// A sheet's name and its cells that hold something, at (row, column), both
/// counted from 0.
struct Sheet {
    name: String,
    cells: Values,
}

type Values = BTreeMap<(u32, u32), Value>;

/// A cell: its text, or why it isn't read.
type Value = Result<String, &'static str>;

/// A column of the table: where it is, and its header's text.
struct Column<'s> {
    at: u32,
    name: &'s str,
}

/// The rows of `sheet`, a sheet of the file `file`, whose header is at
/// `header_row`; or every error.
fn rows<R: DeserializeOwned>(
    file: &str,
    sheet: &Sheet,
    header_row: u32,
) -> Result<Vec<R>, Vec<ContentError>> {
    let columns = columns(file, sheet, header_row)?;
    let names: Vec<&str> = columns.iter().map(|c| c.name).collect();
    let mut below = BTreeMap::<u32, Vec<&Value>>::new();
    let empty = Ok(String::new());
    for (&(row, column), value) in &sheet.cells {
        let Ok(at) = columns.binary_search_by_key(&column, |c| c.at) else {
            continue;
        };
        if row > header_row && !value.as_ref().is_ok_and(String::is_empty) {
            let cells = below
                .entry(row)
                .or_insert_with(|| vec![&empty; columns.len()]);
            cells[at] = value;
        }
    }
    let mut errors = Vec::new();
    let mut read = Vec::new();
    for (row, values) in below {
        let at = |column: &str, why: &str| problem(file, sheet, row, column, why);
        let mut cells = Vec::with_capacity(values.len());
        for (name, value) in names.iter().zip(values) {
            match value {
                Ok(text) => cells.push(text.as_str()),
                Err(why) => errors.push(at(name, why)),
            }
        }
        if cells.len() < names.len() {
            continue;
        }
        match R::deserialize(Row::new(&names, cells)) {
            Ok(row) => read.push(row),
            Err(e) => errors.push(match &e.column {
                Some(column) => at(column, &e.message),
                None => error(
                    file,
                    format!("{}, row {}: {}", named(sheet), row + 1, e.message),
                ),
            }),
        }
    }
    all_or_errors(read, errors)
}

/// The columns of the header row, in the sheet's order; none for a sheet
/// with no cells.
fn columns<'s>(
    file: &str,
    sheet: &'s Sheet,
    header_row: u32,
) -> Result<Vec<Column<'s>>, Vec<ContentError>> {
    if sheet.cells.is_empty() {
        return Ok(Vec::new());
    }
    let mut columns = Vec::<Column<'s>>::new();
    let mut errors = Vec::new();
    let header = sheet.cells.range((header_row, 0)..=(header_row, u32::MAX));
    for (&(_, at), value) in header {
        match value {
            Ok(text) if text.is_empty() => {}
            Ok(name) => {
                if columns.iter().any(|c| c.name == name) {
                    let why = "the header names this column twice";
                    errors.push(problem(file, sheet, header_row, name, why));
                }
                columns.push(Column { at, name });
            }
            Err(why) => errors.push(problem(file, sheet, header_row, &letters(at), why)),
        }
    }
    if columns.is_empty() && errors.is_empty() {
        let why = format!(
            "{}: row {}, the header row, is empty",
            named(sheet),
            u64::from(header_row) + 1
        );
        errors.push(error(file, why));
    }
    all_or_errors(columns, errors)
}

/// `value`, or `errors` if there are any.
fn all_or_errors<V>(value: V, errors: Vec<ContentError>) -> Result<V, Vec<ContentError>> {
    if errors.is_empty() {
        Ok(value)
    } else {
        Err(errors)
    }
}

/// How errors name `sheet`.
fn named(sheet: &Sheet) -> String {
    format!("sheet `{}`", sheet.name)
}

/// The error of the cell of `column` in `row` (counted from 0) of `sheet`.
fn problem(file: &str, sheet: &Sheet, row: u32, column: &str, why: &str) -> ContentError {
    let row = u64::from(row) + 1;
    error(
        file,
        format!("{}, row {row}, column `{column}`: {why}", named(sheet)),
    )
}

fn error(file: &str, message: String) -> ContentError {
    ContentError::new(file, message).with_code(codes::PARSE)
}

/// A column's letters, as a spreadsheet shows it: `A` for 0, `AA` for 26.
fn letters(column: u32) -> String {
    let mut n = u64::from(column) + 1;
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(char::from(b'A' + u8::try_from(n % 26).unwrap_or(0)));
        n /= 26;
    }
    out.iter().rev().collect()
}

#[cfg(test)]
mod tests;
