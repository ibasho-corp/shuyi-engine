//! Opening a workbook within limits (ADR-0007 §5): before calamine reads
//! it, what its zip unpacks to and what an ODS sheet's repeats expand to
//! are counted, so a small file can't ask for gigabytes. The same walk of
//! the XML holds what calamine 0.38 doesn't (ADR-0283): it overflows on a
//! cell reference past the grid, an element left open may stop it never,
//! a `text:s` writes out however many spaces it says, and it reads an ODS
//! error cell as its text, so the walk notes where they are.

use crate::prelude::*;

use alloc::collections::BTreeMap;
use std::io::{Cursor, Read};

use calamine::{CellErrorType, Data, DataRef, DataType, Ods, Reader, Xlsx};
use quick_xml::escape::unescape;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

use super::{Sheet, Value};
use crate::error::{ContentError, codes};

/// The most bytes a workbook's files may unpack to, and the most its cells'
/// text may hold.
pub(super) const UNPACKED_MAX: u64 = 64 << 20;

/// The most cells: an ODS file's sheets together, from A1 to their last
/// value, or an XLSX sheet's cells with a value.
pub(super) const CELLS_MAX: u64 = 1 << 20;

const ODS_MIME: &[u8] = b"application/vnd.oasis.opendocument.spreadsheet";

/// Why a workbook isn't read, before the file it is of is named.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// Bigger than the limits.
    TooBig(&'static str),
    /// Not a workbook, or not the one asked for.
    Bad(String),
}

impl Refused {
    /// The error of `file`.
    pub(super) fn of(self, file: &str) -> ContentError {
        match self {
            Self::TooBig(what) => ContentError::new(file, what).with_code(codes::TOO_BIG),
            Self::Bad(message) => ContentError::new(file, message).with_code(codes::PARSE),
        }
    }
}

fn bad(e: impl core::fmt::Display) -> Refused {
    Refused::Bad(format!("not a workbook this reads: {e}"))
}

/// The sheet `wanted` (the first when empty) of the workbook `bytes`.
pub(super) fn read(bytes: &[u8], wanted: &str) -> Result<Sheet, Refused> {
    match unpack(bytes, UNPACKED_MAX)? {
        Some(content) => {
            let errors = walk(&content, UNPACKED_MAX, CELLS_MAX)?;
            ods(bytes, wanted, &errors)
        }
        None => xlsx(bytes, wanted),
    }
}

/// Unpacks every file of the zip `bytes`, refusing more than `max` bytes
/// in all: a zip's own sizes can lie. An ODS file's `content.xml`.
fn unpack(bytes: &[u8], max: u64) -> Result<Option<Vec<u8>>, Refused> {
    // A zip is read from its end: calamine also reads a file's start, as
    // the compound file a password makes of a workbook.
    if !bytes.starts_with(b"PK") {
        return Err(bad("it is not a zip"));
    }
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
    let content = zip.index_for_name("content.xml");
    let mime = zip.index_for_name("mimetype");
    let mut left = max;
    let (mut text, mut is_ods) = (Vec::new(), false);
    for at in 0..zip.len() {
        let mut entry = zip.by_index(at).map_err(bad)?.take(left + 1);
        let mut kept = Vec::new();
        let size = entry.read_to_end(&mut kept).map_err(bad)?;
        let size = u64::try_from(size).unwrap_or(u64::MAX);
        left = left
            .checked_sub(size)
            .ok_or(Refused::TooBig("the workbook unpacks to more than is read"))?;
        if Some(at) == mime {
            is_ods = kept == ODS_MIME;
        } else {
            part(&kept)?;
            if Some(at) == content {
                text = kept;
            }
        }
    }
    Ok(is_ods.then_some(text))
}

/// Whether `text`, a cell or a row as `B7`, `7` or a range `A1:B7`, is
/// within a spreadsheet's grid, its range's end not before its start.
fn in_grid(text: &str) -> bool {
    // A column is after another when it has more letters, or as many and
    // later ones.
    let mut last = ((0, String::new()), 0);
    let mut parts = 0;
    text.split(':').all(|part| {
        let digits = part.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let letters = &part[..part.len() - digits.len()];
        if letters.len() > 3 || digits.len() > 7 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let column = (letters.len(), letters.to_ascii_uppercase());
        let row = digits.parse::<u32>().unwrap_or(0);
        let ordered = column >= last.0 && row >= last.1;
        last = (column, row);
        parts += 1;
        ordered && parts <= 2
    })
}

/// Checks one file of the zip, if it is XML: it is UTF-8, every element of
/// it is closed, and its cells, rows and dimensions are within the grid.
fn part(bytes: &[u8]) -> Result<(), Refused> {
    let start = bytes.trim_ascii_start();
    let start = start.strip_prefix(b"\xef\xbb\xbf").unwrap_or(start);
    if start.starts_with(b"\xff\xfe") || start.starts_with(b"\xfe\xff") {
        return Err(bad("a file of it is not UTF-8"));
    }
    if !start.trim_ascii_start().starts_with(b"<") {
        return Ok(());
    }
    if start.contains(&0) {
        return Err(bad("a file of it is not UTF-8"));
    }
    let mut reader = quick_xml::Reader::from_reader(bytes);
    let mut buffer = Vec::new();
    let mut open = 0_u64;
    loop {
        buffer.clear();
        match reader.read_event_into(&mut buffer).map_err(bad)? {
            Event::Start(e) => {
                open += 1;
                references(&e)?;
            }
            Event::Empty(e) => references(&e)?,
            // The reader refuses an end with no start.
            Event::End(_) => open = open.saturating_sub(1),
            Event::Eof if open > 0 => return Err(bad("an element of it is left open")),
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

/// Checks the references of a cell, a row or a sheet's dimensions.
fn references(element: &BytesStart<'_>) -> Result<(), Refused> {
    let name = element.local_name();
    let name = match name.as_ref() {
        "c" | "row" => "r",
        "dimension" => "ref",
        _ => return Ok(()),
    };
    match attribute(element, name)? {
        Some(text) if !in_grid(&text) => Err(Refused::Bad(format!(
            "`{text}` is no cell of a sheet's grid"
        ))),
        _ => Ok(()),
    }
}

/// A table of an ODS file, as far as it is counted.
#[derive(Default)]
struct Counted {
    /// The rows before the one read.
    row: u64,
    /// How many rows the one read stands for.
    repeat: u64,
    /// The column the next cell is at.
    column: u64,
    /// The last row and column with a value, both counted from 1.
    last: (u64, u64),
}

/// Where the error cells of each named table are, at (row, column), both
/// counted from 0. Of two tables of one name, the last, as calamine keeps.
type ErrorCells = BTreeMap<String, Vec<(u32, u32)>>;

/// A cell of an ODS file being counted.
struct Cell {
    /// Where its element started.
    from: u64,
    /// The columns it stands for.
    repeat: u64,
    /// Whether it holds a value.
    value: bool,
    /// Spaces its `text:s` elements add.
    spaces: u64,
    /// Whether it says it is an error.
    error: bool,
}

/// The value of the attribute `name` of `element`.
fn attribute(element: &BytesStart<'_>, name: &str) -> Result<Option<String>, Refused> {
    for attribute in element.attributes().with_checks(false) {
        let attribute = attribute.map_err(bad)?;
        if attribute.key.0 == name {
            return Ok(Some(attribute.value.into_owned()));
        }
    }
    Ok(None)
}

/// How many the attribute `name` of `element` says, 1 if it has none.
fn repeats(element: &BytesStart<'_>, name: &str) -> Result<u64, Refused> {
    let Some(text) = attribute(element, name)? else {
        return Ok(1);
    };
    match text.parse::<u64>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(Refused::Bad(format!("`{name}` is no count: `{text}`"))),
    }
}

/// Whether the cell `element` says it holds a value, as calamine reads it.
fn has_value(element: &BytesStart<'_>) -> Result<bool, Refused> {
    for attribute in element.attributes().with_checks(false) {
        let key = attribute.map_err(bad)?.key.0;
        if key.starts_with("office:") || key == "table:formula" || key == "calcext:value-type" {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the cell `element` says it is an error: `calcext:value-type`, as
/// `LibreOffice` writes it, or `office:value-type`.
fn is_error(element: &BytesStart<'_>) -> Result<bool, Refused> {
    for name in ["calcext:value-type", "office:value-type"] {
        if attribute(element, name)?.as_deref() == Some("error") {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_cell(name: &str) -> bool {
    name == "table:table-cell" || name == "table:covered-table-cell"
}

/// The walk of an ODS file's `content.xml`.
struct Walk {
    /// The most bytes and cells its repeats may make.
    max: (u64, u64),
    table: Counted,
    in_table: bool,
    cell: Option<Cell>,
    /// The cells of the tables before, and the bytes of the cells so far.
    made: (u64, u64),
    /// The name of the table read, unescaped, and its error cells so far.
    name: Option<String>,
    here: Vec<(u32, u32)>,
    errors: ErrorCells,
}

impl Walk {
    fn open(&mut self, element: &BytesStart<'_>, from: u64) -> Result<(), Refused> {
        match element.name().0 {
            "table:table" => {
                // calamine reads a table within a table as neither's end.
                if self.in_table {
                    return Err(bad("a table is within a table"));
                }
                self.in_table = true;
                self.table = Counted::default();
                self.name = match attribute(element, "table:name")? {
                    Some(raw) => Some(unescape(&raw).map_err(bad)?.into_owned()),
                    None => None,
                };
            }
            "table:table-row" => {
                self.table.repeat = repeats(element, "table:number-rows-repeated")?;
                self.table.column = 0;
            }
            name if is_cell(name) => {
                // calamine ends a cell at the first cell's end, so the
                // spaces before an inner cell would go uncounted.
                if self.cell.is_some() {
                    return Err(bad("a cell is within a cell"));
                }
                self.cell = Some(Cell {
                    from,
                    repeat: repeats(element, "table:number-columns-repeated")?,
                    value: has_value(element)?,
                    spaces: 0,
                    error: is_error(element)?,
                });
            }
            name => {
                if let Some(cell) = self.cell.as_mut() {
                    cell.value = true;
                    if name == "text:s" {
                        let n = repeats(element, "text:c")?;
                        cell.spaces = cell.spaces.saturating_add(n);
                    }
                }
            }
        }
        Ok(())
    }

    /// The end, at `to`, of the element named `name`.
    fn close(&mut self, name: &str, to: u64) -> Result<(), Refused> {
        match name {
            "table:table" => {
                let area = self.table.last.0.saturating_mul(self.table.last.1);
                self.made.0 = self.made.0.saturating_add(area);
                self.table = Counted::default();
                self.in_table = false;
                let here = core::mem::take(&mut self.here);
                if let Some(name) = self.name.take() {
                    self.errors.insert(name, here);
                }
            }
            "table:table-row" => {
                self.table.row = self.table.row.saturating_add(self.table.repeat);
            }
            name if is_cell(name) => {
                if let Some(cell) = self.cell.take() {
                    self.count(&cell, to)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn count(&mut self, cell: &Cell, to: u64) -> Result<(), Refused> {
        self.table.column = self.table.column.saturating_add(cell.repeat);
        if !cell.value {
            return Ok(());
        }
        let row_end = self.table.row.saturating_add(self.table.repeat);
        self.table.last.0 = self.table.last.0.max(row_end);
        self.table.last.1 = self.table.last.1.max(self.table.column);
        let each = (to - cell.from).saturating_add(cell.spaces);
        let all = each
            .saturating_mul(cell.repeat)
            .saturating_mul(self.table.repeat);
        self.made.1 = self.made.1.saturating_add(all);
        let area = self.table.last.0.saturating_mul(self.table.last.1);
        let (bytes, cells) = self.max;
        if self.made.1 > bytes || self.made.0.saturating_add(area) > cells {
            return Err(Refused::TooBig(
                "the sheets' repeated cells are more than is read",
            ));
        }
        // Within the limit of cells, so what its repeats stand for is too.
        if cell.error {
            let at = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
            let columns = at(self.table.column - cell.repeat)..at(self.table.column);
            for row in at(self.table.row)..at(row_end) {
                self.here
                    .extend(columns.clone().map(|column| (row, column)));
            }
        }
        Ok(())
    }
}

/// Walks the `content.xml` of an ODS file, which [`part`] has passed,
/// refusing one whose repeated rows and columns make more than `cells`
/// cells, or more than `bytes` of them: calamine writes each repeat out.
/// Where the error cells are.
fn walk(content: &[u8], bytes: u64, cells: u64) -> Result<ErrorCells, Refused> {
    let mut reader = quick_xml::Reader::from_reader(content);
    reader.config_mut().expand_empty_elements = true;
    let mut walk = Walk {
        max: (bytes, cells),
        table: Counted::default(),
        in_table: false,
        cell: None,
        made: (0, 0),
        name: None,
        here: Vec::new(),
        errors: ErrorCells::new(),
    };
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        let from = reader.buffer_position();
        match reader.read_event_into(&mut buffer).map_err(bad)? {
            Event::Start(e) => walk.open(&e, from)?,
            Event::Text(t) if !t.trim_ascii().is_empty() => {
                if let Some(cell) = walk.cell.as_mut() {
                    cell.value = true;
                }
            }
            Event::End(e) => walk.close(e.name().0, reader.buffer_position())?,
            Event::Eof => return Ok(walk.errors),
            _ => {}
        }
    }
}

/// The name of the sheet `wanted` among `names`, the first when empty.
fn pick(names: &[String], wanted: &str) -> Result<String, Refused> {
    let found = if wanted.is_empty() {
        names.first().cloned()
    } else {
        names.iter().find(|n| *n == wanted).cloned()
    };
    found.ok_or_else(|| {
        Refused::Bad(if wanted.is_empty() {
            "the workbook has no sheet".to_owned()
        } else {
            format!(
                "the workbook has no sheet `{wanted}`; it has `{}`",
                names.join("`, `")
            )
        })
    })
}

/// The text of a cell, or why it isn't read; a number is the shortest text
/// that reads back to it.
fn value(data: &DataRef<'_>) -> Value {
    match data {
        DataRef::Int(n) => Ok(n.to_string()),
        DataRef::Float(n) => Ok(n.to_string()),
        DataRef::String(s) => Ok(s.trim().to_owned()),
        DataRef::SharedString(s) => Ok(s.trim().to_owned()),
        DataRef::Bool(b) => Ok(b.to_string()),
        DataRef::Empty => Ok(String::new()),
        DataRef::Error(_) => Err("an error cell is not read"),
        DataRef::DateTime(_) | DataRef::DateTimeIso(_) | DataRef::DurationIso(_) => {
            Err("a date or time cell is not read; format it as text or a number")
        }
    }
}

/// The cells of a sheet, gathered within the limits.
#[derive(Default)]
struct Cells {
    cells: BTreeMap<(u32, u32), Value>,
    bytes: u64,
}

impl Cells {
    /// Keeps the cell of `data` at `position`, unless it is empty.
    fn keep(&mut self, position: (u32, u32), data: &DataRef<'_>) -> Result<(), Refused> {
        if data.is_empty() {
            return Ok(());
        }
        let value = value(data);
        let text = value.as_ref().map_or(0, String::len);
        self.bytes = self
            .bytes
            .saturating_add(u64::try_from(text).unwrap_or(u64::MAX));
        self.cells.insert(position, value);
        let count = u64::try_from(self.cells.len()).unwrap_or(u64::MAX);
        if count > CELLS_MAX || self.bytes > UNPACKED_MAX {
            return Err(Refused::TooBig("the sheet holds more than is read"));
        }
        Ok(())
    }
}

/// The sheet of an XLSX file, its cells read one at a time.
fn xlsx(bytes: &[u8], wanted: &str) -> Result<Sheet, Refused> {
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(bad)?;
    let name = pick(&book.sheet_names(), wanted)?;
    let mut reader = book.worksheet_cells_reader(&name).map_err(bad)?;
    let mut cells = Cells::default();
    while let Some(cell) = reader.next_cell().map_err(bad)? {
        cells.keep(cell.get_position(), cell.get_value())?;
    }
    Ok(Sheet {
        name,
        cells: cells.cells,
    })
}

/// `data` as the XLSX reader gives a cell.
fn borrowed(data: &Data) -> DataRef<'_> {
    match data {
        Data::Int(n) => DataRef::Int(*n),
        Data::Float(n) => DataRef::Float(*n),
        Data::String(s) => DataRef::SharedString(s),
        Data::Bool(b) => DataRef::Bool(*b),
        Data::DateTime(t) => DataRef::DateTime(*t),
        Data::DateTimeIso(s) => DataRef::DateTimeIso(s.clone()),
        Data::DurationIso(s) => DataRef::DurationIso(s.clone()),
        Data::Error(e) => DataRef::Error(e.clone()),
        Data::Empty => DataRef::Empty,
    }
}

/// The sheet of an ODS file that [`walk`] has passed, finding `errors`.
fn ods(bytes: &[u8], wanted: &str, errors: &ErrorCells) -> Result<Sheet, Refused> {
    let mut book = Ods::new(Cursor::new(bytes)).map_err(bad)?;
    let name = pick(&book.sheet_names(), wanted)?;
    let range = book.worksheet_range(&name).map_err(bad)?;
    let (top, left) = range.start().unwrap_or_default();
    let mut cells = Cells::default();
    for (row, column, data) in range.used_cells() {
        let at = |base: u32, n: usize| base.saturating_add(u32::try_from(n).unwrap_or(u32::MAX));
        cells.keep((at(top, row), at(left, column)), &borrowed(data))?;
    }
    // Over the values: calamine reads an error cell as the text it shows.
    for &position in errors.get(&name).into_iter().flatten() {
        cells.keep(position, &DataRef::Error(CellErrorType::NA))?;
    }
    Ok(Sheet {
        name,
        cells: cells.cells,
    })
}

#[cfg(test)]
mod tests;
