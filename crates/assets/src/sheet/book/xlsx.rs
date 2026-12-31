//! A sheet of an XLSX file, as ECMA-376 lays one out: parts of a package
//! (part 2) that name one another by relationships, and `SpreadsheetML`
//! (part 1, §18).

use crate::prelude::*;

use alloc::collections::BTreeMap;

use quick_xml::events::BytesStart;

use super::xml::{Xml, attribute};
use super::{
    CELLS_MAX, COLUMNS, Cells, DATE, ERROR, Files, ROWS, Refused, Sheet, TOO_MUCH, UNREADABLE,
    Value, Values, bad, boolean, no_sheet, number,
};

/// The sheet `wanted`, the first when empty.
pub(super) fn read(files: &mut Files<'_>, wanted: &str) -> Result<Sheet, Refused> {
    let book = relations(files, "")?
        .into_iter()
        .find(|r| r.is("officeDocument"))
        .ok_or_else(|| bad("it names no workbook"))?
        .path;
    let parts = relations(files, &book)?;
    // A chart's sheet has no cells, and isn't one here.
    let sheets: BTreeMap<&str, &str> = parts
        .iter()
        .filter(|r| r.is("worksheet"))
        .map(|r| (r.id.as_str(), r.path.as_str()))
        .collect();
    let (mut names, mut found) = (Vec::new(), None);
    Xml::new(&files.need(&book)?).each(&["workbook", "sheets"], |_, e| {
        if e.local_name().as_ref() != "sheet" {
            return Ok(());
        }
        let id = attribute(e, ":id")?;
        if let Some(path) = id.and_then(|id| sheets.get(id.as_str())) {
            let name = attribute(e, "name")?.unwrap_or_default();
            if found.is_none() && (wanted.is_empty() || name == wanted) {
                found = Some((name.clone(), *path));
            }
            names.push(name);
        }
        Ok(())
    })?;
    let (name, path) = found.ok_or_else(|| no_sheet(&names, wanted))?;
    let mut other = |kind| match parts.iter().find(|r| r.is(kind)) {
        Some(part) => files.need(&part.path),
        None => Ok(String::new()),
    };
    let shared = Shared {
        strings: strings(&other("sharedStrings")?, CELLS_MAX)?,
        dates: dates(&other("styles")?)?,
    };
    let cells = cells(&files.need(path)?, &shared)?;
    Ok(Sheet { name, cells })
}

/// A part another part names.
struct Relation {
    id: String,
    kind: String,
    path: String,
}

impl Relation {
    /// Whether it is a `kind`: the last of its type's address, the same in
    /// the format's two sets of addresses, transitional and strict.
    fn is(&self, kind: &str) -> bool {
        self.kind.rsplit('/').next() == Some(kind)
    }
}

/// The parts that the part at `path` names; the package's own for an empty
/// one.
fn relations(files: &mut Files<'_>, path: &str) -> Result<Vec<Relation>, Refused> {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let text = files.need(&joined(folder, &format!("_rels/{name}.rels")))?;
    let mut out = Vec::new();
    Xml::new(&text).each(&["Relationships"], |_, e| {
        let get = |name| Ok(attribute(e, name)?.unwrap_or_default());
        out.push(Relation {
            id: get("Id")?,
            kind: get("Type")?,
            path: joined(folder, &get("Target")?),
        });
        Ok(())
    })?;
    Ok(out)
}

/// The path of `target`, as a part in `folder` names it.
fn joined(folder: &str, target: &str) -> String {
    let folder = if target.starts_with('/') { "" } else { folder };
    let mut path = Vec::new();
    for step in folder.split('/').chain(target.split('/')) {
        match step {
            "" | "." => {}
            ".." => drop(path.pop()),
            step => path.push(step),
        }
    }
    path.join("/")
}

/// What a sheet's cells name in the workbook's other parts.
#[derive(Default)]
struct Shared {
    strings: Vec<String>,
    /// Whether each cell format shows a date or a time.
    dates: Vec<bool>,
}

/// The shared strings, `max` at most.
fn strings(text: &str, max: usize) -> Result<Vec<String>, Refused> {
    let mut out = Vec::new();
    Xml::new(text).each(&["sst"], |xml, _| {
        if out.len() >= max {
            return Err(TOO_MUCH);
        }
        out.push(rich(xml)?);
        Ok(())
    })?;
    Ok(out)
}

/// The text of a string, its runs joined, without how it is pronounced
/// (`rPh`).
fn rich(xml: &mut Xml<'_>) -> Result<String, Refused> {
    let mut out = String::new();
    xml.each(&["r"], |xml, e| {
        if e.local_name().as_ref() == "t" {
            out += &xml.text()?;
        }
        Ok(())
    })?;
    Ok(out)
}

/// Whether each cell format of the styles shows a date or a time.
fn dates(text: &str) -> Result<Vec<bool>, Refused> {
    let mut own = BTreeMap::new();
    let mut formats = Vec::new();
    Xml::new(text).each(&["styleSheet"], |xml, group| {
        let group = group.local_name();
        xml.each(&[], |_, e| {
            let id = attribute(e, "numFmtId")?.unwrap_or_default();
            match group.as_ref() {
                "numFmts" => {
                    let code = attribute(e, "formatCode")?.unwrap_or_default();
                    own.insert(id, shows_date(&code));
                }
                "cellXfs" => formats.push(id),
                _ => {}
            }
            Ok(())
        })
    })?;
    // The formats every program knows by number (§18.8.30), those of East
    // Asian dates among them.
    let known = |id: &String| matches!(id.parse(), Ok(14..=22_u32 | 27..=36 | 45..=47 | 50..=58));
    Ok(formats
        .iter()
        .map(|id| own.get(id).copied().unwrap_or_else(|| known(id)))
        .collect())
}

/// Whether a number format shows a date or a time (§18.8.31): it has a day,
/// month, year, hour or second outside its quoted, escaped and bracketed
/// text, or an elapsed time, as `[h]`, in brackets.
fn shows_date(code: &str) -> bool {
    let is_part = |c: char| "dmyhs".contains(c.to_ascii_lowercase());
    let mut code = code.chars();
    while let Some(c) = code.next() {
        match c {
            '"' => drop(code.by_ref().find(|&c| c == '"')),
            '\\' | '_' | '*' => drop(code.next()),
            '[' => {
                let within: String = code.by_ref().take_while(|&c| c != ']').collect();
                if !within.is_empty() && within.chars().all(is_part) {
                    return true;
                }
            }
            c if is_part(c) => return true,
            _ => {}
        }
    }
    false
}

/// The cells of a worksheet.
fn cells(text: &str, shared: &Shared) -> Result<Values, Refused> {
    let mut cells = Cells::new();
    // A row or a cell that doesn't say where it is follows the one before.
    let mut row = 0;
    Xml::new(text).each(&["worksheet", "sheetData"], |xml, e| {
        if e.local_name().as_ref() != "row" {
            return Ok(());
        }
        row = match attribute(e, "r")? {
            Some(text) => position(&format!("A{text}"))?.0,
            None => row,
        };
        let mut column = 0;
        xml.each(&[], |xml, e| {
            if e.local_name().as_ref() != "c" {
                return Ok(());
            }
            let at = match attribute(e, "r")? {
                Some(text) => position(&text)?,
                None if row < ROWS && column < COLUMNS => (row, column),
                None => return Err(Refused::Bad("a cell is past the sheet's grid".into())),
            };
            column = at.1 + 1;
            cells.keep(at, &value(xml, e, shared)?)
        })?;
        row += 1;
        Ok(())
    })?;
    Ok(cells.kept)
}

/// The row and column, from 0, of a cell named as `B7`.
fn position(text: &str) -> Result<(u32, u32), Refused> {
    let digits = text.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let letters = &text[..text.len() - digits.len()];
    let column = letters.bytes().try_fold(0_u32, |n, letter| {
        let letter = u32::from(letter.to_ascii_uppercase() - b'A');
        n.checked_mul(26)?.checked_add(letter + 1)
    });
    match (digits.parse::<u32>(), column) {
        (Ok(row @ 1..=ROWS), Some(column @ 1..=COLUMNS)) => Ok((row - 1, column - 1)),
        _ => Err(Refused::Bad(format!(
            "`{text}` is no cell of a sheet's grid"
        ))),
    }
}

/// The value of the cell `element`, just opened.
fn value(xml: &mut Xml<'_>, element: &BytesStart<'_>, shared: &Shared) -> Result<Value, Refused> {
    let kind = attribute(element, "t")?;
    let style = attribute(element, "s")?;
    let mut text = String::new();
    xml.each(&[], |xml, e| {
        match e.local_name().as_ref() {
            "v" => text = xml.text()?,
            "is" => text = rich(xml)?,
            _ => {}
        }
        Ok(())
    })?;
    let is_date = || {
        let format = style.as_ref().and_then(|s| s.parse::<usize>().ok());
        format.and_then(|at| shared.dates.get(at)) == Some(&true)
    };
    Ok(match kind.as_deref().unwrap_or("n") {
        "e" => Err(ERROR),
        _ if text.trim().is_empty() => Ok(String::new()),
        "d" => Err(DATE),
        "n" if is_date() => Err(DATE),
        "n" => number(&text),
        "b" => boolean(&text),
        "s" => {
            let at = text.trim().parse::<usize>().ok();
            at.and_then(|at| shared.strings.get(at))
                .cloned()
                .ok_or(UNREADABLE)
        }
        "str" | "inlineStr" => Ok(text),
        _ => Err(UNREADABLE),
    })
}

#[cfg(test)]
mod tests;
