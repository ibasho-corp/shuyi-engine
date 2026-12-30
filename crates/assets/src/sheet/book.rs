//! Opening a workbook within limits (ADR-0007 §5, ADR-0283): the files of
//! its zip that hold the sheet asked for, read by [`xlsx`] or [`ods`]. A
//! small file can't ask for gigabytes: what is unpacked and what is kept
//! are counted.

use crate::prelude::*;

use std::io::{Cursor, Read};

use zip::ZipArchive;

use super::{Sheet, Value, Values};
use crate::error::{ContentError, codes};

mod ods;
mod xlsx;
mod xml;

/// The most bytes the files read may unpack to, and the most the kept
/// cells' text may hold.
const UNPACKED_MAX: u64 = 64 << 20;

/// The most cells with a value, each repeat one, and the most shared
/// strings.
const CELLS_MAX: usize = 1 << 20;

/// The rows and columns of a spreadsheet's grid.
const ROWS: u32 = 1 << 20;
const COLUMNS: u32 = 1 << 14;

const DATE: &str = "a date or time cell is not read; format it as text or a number";
const ERROR: &str = "an error cell is not read";
const UNREADABLE: &str = "the cell doesn't hold what its type says";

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

/// The sheet `wanted` (the first when empty) of the workbook `bytes`: an
/// ODS file if its `mimetype` says so, else an XLSX file.
pub(super) fn read(bytes: &[u8], wanted: &str) -> Result<Sheet, Refused> {
    let mut files = Files::open(bytes, UNPACKED_MAX)?;
    if files.read("mimetype")?.as_deref() == Some(ods::MIME) {
        ods::read(&files.need("content.xml")?, wanted)
    } else {
        xlsx::read(&mut files, wanted)
    }
}

/// The files of a zip, unpacked one at a time.
struct Files<'b> {
    zip: ZipArchive<Cursor<&'b [u8]>>,
    /// How many bytes may still be unpacked.
    left: u64,
}

impl<'b> Files<'b> {
    fn open(bytes: &'b [u8], left: u64) -> Result<Self, Refused> {
        let zip = ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
        Ok(Self { zip, left })
    }

    /// The text of the file at `path`, whatever the case of its name, if
    /// the zip has one. A zip's own sizes can lie, so what comes out is
    /// counted.
    fn read(&mut self, path: &str) -> Result<Option<String>, Refused> {
        let at = self
            .zip
            .file_names()
            .position(|name| name.is_ok_and(|name| name.eq_ignore_ascii_case(path)));
        let Some(at) = at else {
            return Ok(None);
        };
        let mut entry = self.zip.by_index(at).map_err(bad)?.take(self.left + 1);
        let mut out = Vec::new();
        entry.read_to_end(&mut out).map_err(bad)?;
        self.left = u64::try_from(out.len())
            .ok()
            .and_then(|size| self.left.checked_sub(size))
            .ok_or(Refused::TooBig("the workbook unpacks to more than is read"))?;
        match String::from_utf8(out) {
            Ok(text) => Ok(Some(text)),
            Err(_) => Err(bad(format!("`{path}` is not UTF-8"))),
        }
    }

    /// The text of the file at `path`, which a workbook has.
    fn need(&mut self, path: &str) -> Result<String, Refused> {
        self.read(path)?
            .ok_or_else(|| bad(format!("it has no `{path}`")))
    }
}

/// The error of a workbook of the sheets `names`, which `wanted` isn't in.
fn no_sheet(names: &[String], wanted: &str) -> Refused {
    Refused::Bad(if wanted.is_empty() {
        "the workbook has no sheet".to_owned()
    } else {
        format!(
            "the workbook has no sheet `{wanted}`; it has `{}`",
            names.join("`, `")
        )
    })
}

/// A number as the shortest text that reads back to it.
fn number(text: &str) -> Value {
    match text.trim().parse::<f64>() {
        Ok(n) if n.is_finite() => Ok(n.to_string()),
        _ => Err(UNREADABLE),
    }
}

/// A bool as `true` or `false`.
fn boolean(text: &str) -> Value {
    match text.trim() {
        "1" | "true" => Ok("true".to_owned()),
        "0" | "false" => Ok("false".to_owned()),
        _ => Err(UNREADABLE),
    }
}

/// The cells of a sheet, gathered within the limits.
struct Cells {
    kept: Values,
    /// How many bytes of text may still be made.
    left: u64,
    /// The most cells kept.
    max: usize,
}

impl Cells {
    const fn new() -> Self {
        Self {
            kept: Values::new(),
            left: UNPACKED_MAX,
            max: CELLS_MAX,
        }
    }

    /// Counts `bytes` of text made from less of it in the file.
    fn spend(&mut self, bytes: u64) -> Result<(), Refused> {
        self.left = self.left.checked_sub(bytes).ok_or(TOO_MUCH)?;
        Ok(())
    }

    /// Keeps `value`, its text trimmed, at `position`, unless it is empty.
    fn keep(&mut self, position: (u32, u32), value: &Value) -> Result<(), Refused> {
        let value = match value {
            Ok(text) if text.trim().is_empty() => return Ok(()),
            Ok(text) => Ok(text.trim().to_owned()),
            Err(why) => Err(*why),
        };
        let bytes = value.as_ref().map_or(0, String::len);
        self.spend(u64::try_from(bytes).unwrap_or(u64::MAX))?;
        self.kept.insert(position, value);
        if self.kept.len() > self.max {
            return Err(TOO_MUCH);
        }
        Ok(())
    }
}

const TOO_MUCH: Refused = Refused::TooBig("the sheet holds more than is read");

#[cfg(test)]
mod tests;
