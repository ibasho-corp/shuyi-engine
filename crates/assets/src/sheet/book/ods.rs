//! A sheet of an ODS file, as `OpenDocument` 1.3 (part 3) lays one out: the
//! tables of `content.xml`, their rows and cells repeated by count.

use crate::prelude::*;

use quick_xml::events::BytesStart;

use super::xml::{Item, Xml, attribute};
use super::{
    COLUMNS, Cells, DATE, ERROR, ROWS, Refused, Sheet, UNREADABLE, Value, Values, boolean,
    no_sheet, number,
};

/// What an ODS file's `mimetype` says.
pub(super) const MIME: &str = "application/vnd.oasis.opendocument.spreadsheet";

/// The sheet `wanted` of a `content.xml`, the first when empty.
pub(super) fn read(text: &str, wanted: &str) -> Result<Sheet, Refused> {
    let (mut names, mut found) = (Vec::new(), None);
    let through = ["document-content", "body", "spreadsheet"];
    Xml::new(text).each(&through, |xml, e| {
        if e.local_name().as_ref() != "table" {
            return Ok(());
        }
        let name = attribute(e, "table:name")?.unwrap_or_default();
        if found.is_none() && (wanted.is_empty() || name == wanted) {
            let cells = cells(xml, Cells::new())?;
            let name = name.clone();
            found = Some(Sheet { name, cells });
        }
        names.push(name);
        Ok(())
    })?;
    found.ok_or_else(|| no_sheet(&names, wanted))
}

/// The cells of the table just opened, gathered in `cells`. What is empty
/// costs nothing, however often it is repeated.
fn cells(xml: &mut Xml<'_>, mut cells: Cells) -> Result<Values, Refused> {
    let mut row = 0_u32;
    let through = ["table-header-rows", "table-row-group", "table-rows"];
    xml.each(&through, |xml, e| {
        if e.local_name().as_ref() != "table-row" {
            return Ok(());
        }
        let rows = row..row.saturating_add(repeats(e, "table:number-rows-repeated")?);
        row = rows.end;
        let mut column = 0_u32;
        xml.each(&[], |xml, e| {
            let name = e.local_name();
            if !["table-cell", "covered-table-cell"].contains(&name.as_ref()) {
                return Ok(());
            }
            let times = repeats(e, "table:number-columns-repeated")?;
            let columns = column..column.saturating_add(times);
            column = columns.end;
            let value = value(xml, e, &mut cells)?;
            if value.as_ref().is_ok_and(|text| text.trim().is_empty()) {
                return Ok(());
            }
            if rows.end > ROWS || columns.end > COLUMNS {
                return Err(Refused::Bad("a cell is past the sheet's grid".into()));
            }
            for row in rows.clone() {
                for column in columns.clone() {
                    cells.keep((row, column), &value)?;
                }
            }
            Ok(())
        })
    })?;
    Ok(cells.kept)
}

/// How many the attribute `name` of `element` says, 1 if it has none; the
/// most there is for a count past it.
fn repeats(element: &BytesStart<'_>, name: &str) -> Result<u32, Refused> {
    let Some(text) = attribute(element, name)? else {
        return Ok(1);
    };
    match text.parse::<u64>() {
        Ok(n) if n > 0 => Ok(u32::try_from(n).unwrap_or(u32::MAX)),
        _ => Err(Refused::Bad(format!("`{name}` is no count: `{text}`"))),
    }
}

/// The value of the cell `element`, just opened. An error is one by
/// `calcext:value-type`, as `LibreOffice` writes it, or by its own type.
fn value(xml: &mut Xml<'_>, element: &BytesStart<'_>, cells: &mut Cells) -> Result<Value, Refused> {
    let get = |name| attribute(element, name);
    let kind = get("office:value-type")?;
    let kind = kind.as_deref().unwrap_or("string");
    if kind == "error" || get("calcext:value-type")?.as_deref() == Some("error") {
        return Ok(Err(ERROR));
    }
    Ok(match kind {
        "float" | "percentage" | "currency" => {
            get("office:value")?.map_or(Err(UNREADABLE), |text| number(&text))
        }
        "boolean" => get("office:boolean-value")?.map_or(Err(UNREADABLE), |text| boolean(&text)),
        "date" | "time" => Err(DATE),
        "string" | "void" => Ok(match get("office:string-value")? {
            Some(text) => text,
            None => paragraphs(xml, cells)?,
        }),
        _ => Err(UNREADABLE),
    })
}

/// The paragraphs of the cell just opened, a line each.
fn paragraphs(xml: &mut Xml<'_>, cells: &mut Cells) -> Result<String, Refused> {
    let mut out = String::new();
    xml.each(&[], |xml, e| {
        if e.local_name().as_ref() == "p" {
            if !out.is_empty() {
                out.push('\n');
            }
            paragraph(xml, cells, &mut out)?;
        }
        Ok(())
    })?;
    Ok(out)
}

/// Adds the text of the paragraph just opened to `out`: white space in the
/// XML is one space however much there is (§6.1.2), and what isn't the
/// paragraph's own, as a note, is left out.
fn paragraph(xml: &mut Xml<'_>, cells: &mut Cells, out: &mut String) -> Result<(), Refused> {
    let inside = xml.depth();
    let mut spaced = false;
    while !xml.left(inside) {
        match xml.next()? {
            Some(Item::Text(text)) => {
                for c in text.chars() {
                    let space = matches!(c, ' ' | '\t' | '\r' | '\n');
                    if !space {
                        out.push(c);
                    } else if !spaced {
                        out.push(' ');
                    }
                    spaced = space;
                }
            }
            Some(Item::Open(e)) => match e.local_name().as_ref() {
                "s" => {
                    let count = repeats(&e, "text:c")?;
                    cells.spend(count.into())?;
                    out.extend((0..count).map(|_| ' '));
                }
                "tab" => out.push('\t'),
                "line-break" => out.push('\n'),
                "annotation" | "note" | "ruby-text" | "frame" => xml.leave(xml.depth())?,
                _ => {}
            },
            Some(Item::Close) => {}
            None => break,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
