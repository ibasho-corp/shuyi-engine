//! A walk of a workbook's XML, element by element, that holds what no part
//! of one needs: a document type, an entity past XML's own five, or
//! elements nested without end.

use crate::prelude::*;

use alloc::borrow::Cow;

use quick_xml::escape::{resolve_xml_entity, unescape};
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::reader::Reader;

use super::{Refused, bad};

/// The most elements within one another.
pub(super) const DEPTH_MAX: usize = 256;

/// What the walk comes to next; an empty element opens and closes.
pub(super) enum Item<'x> {
    Open(BytesStart<'x>),
    Close,
    Text(Cow<'x, str>),
}

pub(super) struct Xml<'x> {
    reader: Reader<&'x [u8]>,
    /// How many elements are open.
    depth: usize,
}

impl<'x> Xml<'x> {
    pub(super) fn new(text: &'x str) -> Self {
        let mut reader = Reader::from_str(text);
        reader.config_mut().expand_empty_elements = true;
        Self { reader, depth: 0 }
    }

    /// What comes next, or none at the end of a whole document.
    pub(super) fn next(&mut self) -> Result<Option<Item<'x>>, Refused> {
        loop {
            let item = match self.reader.read_event().map_err(bad)? {
                Event::Start(e) => {
                    self.depth += 1;
                    if self.depth > DEPTH_MAX {
                        return Err(Refused::TooBig("the workbook's XML is nested too deep"));
                    }
                    Item::Open(e)
                }
                // The reader refuses an end with no start.
                Event::End(_) => {
                    self.depth = self.depth.saturating_sub(1);
                    Item::Close
                }
                Event::Text(text) => Item::Text(text.xml10_content()),
                Event::CData(text) => Item::Text(text.xml10_content()),
                Event::GeneralRef(name) => Item::Text(Cow::Owned(entity(&name)?)),
                Event::DocType(_) => return Err(bad("it has a document type")),
                Event::Eof if self.depth > 0 => {
                    return Err(bad("an element of it is left open"));
                }
                // No element is given as empty: the reader expands them.
                Event::Eof | Event::Empty(_) => return Ok(None),
                Event::Comment(_) | Event::Decl(_) | Event::PI(_) => continue,
            };
            return Ok(Some(item));
        }
    }

    /// Whether the element opened when `depth` elements were open, itself
    /// counted, is closed.
    pub(super) const fn left(&self, depth: usize) -> bool {
        self.depth < depth
    }

    pub(super) const fn depth(&self) -> usize {
        self.depth
    }

    /// Goes on past the end of the element opened at `depth`.
    pub(super) fn leave(&mut self, depth: usize) -> Result<(), Refused> {
        while !self.left(depth) {
            if self.next()?.is_none() {
                break;
            }
        }
        Ok(())
    }

    /// Gives `each` every child of the element last opened (of the document,
    /// at its start), to the end of it. An element whose name is in
    /// `through` isn't given: its own children are. What `each` leaves of a
    /// child is skipped.
    pub(super) fn each(
        &mut self,
        through: &[&str],
        mut each: impl FnMut(&mut Self, &BytesStart<'x>) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let inside = self.depth;
        while !self.left(inside) {
            match self.next()? {
                Some(Item::Open(e)) if !through.contains(&e.local_name().as_ref()) => {
                    let child = self.depth;
                    each(self, &e)?;
                    self.leave(child)?;
                }
                Some(_) => {}
                None => break,
            }
        }
        Ok(())
    }

    /// The text of the element last opened, without its children's, to the
    /// end of it.
    pub(super) fn text(&mut self) -> Result<String, Refused> {
        let inside = self.depth;
        let mut out = String::new();
        while !self.left(inside) {
            match self.next()? {
                Some(Item::Open(_)) => self.leave(self.depth)?,
                Some(Item::Text(text)) => out.push_str(&text),
                Some(Item::Close) => {}
                None => break,
            }
        }
        Ok(out)
    }
}

/// What `&name;` stands for.
fn entity(name: &BytesRef<'_>) -> Result<String, Refused> {
    if let Some(c) = name.resolve_char_ref().map_err(bad)? {
        return Ok(c.into());
    }
    let name = name.xml10_content();
    resolve_xml_entity(&name)
        .map(str::to_owned)
        .ok_or_else(|| bad(format!("it names an entity `{name}`")))
}

/// The value of the attribute `name` of `element`; a `name` that starts
/// with `:` is that attribute under any prefix.
pub(super) fn attribute(element: &BytesStart<'_>, name: &str) -> Result<Option<String>, Refused> {
    for attribute in element.attributes().with_checks(false) {
        let attribute = attribute.map_err(bad)?;
        let key = attribute.key.0;
        if key == name || (name.starts_with(':') && key.ends_with(name)) {
            let value = unescape(&attribute.value).map_err(bad)?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
