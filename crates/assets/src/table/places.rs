//! Where a wrong reference is in its file: looked for in the text only
//! once there is one to report.
use crate::prelude::*;

use alloc::borrow::Cow;
use core::ops::Range;

use super::walk::Wrong;
use crate::bundle::Bundle;
use crate::error::line_u32;
use crate::ron::TextPlace;
use crate::ron_text::{self, Node};

/// The text of a file, and the value it holds.
type Text = (Cow<'static, str>, Node);

/// The files of rows that hold wrong references, each parsed once: a
/// table's rows are asked about file by file.
pub(super) struct Texts<'b> {
    bundle: &'b Bundle,
    /// The file asked about last; `None` for one that isn't text.
    last: Option<(String, Option<Text>)>,
}

impl<'b> Texts<'b> {
    pub(super) fn new(bundle: &'b Bundle) -> Self {
        Self { bundle, last: None }
    }

    /// Where each of `wrong`, the wrong references of row `row` of the RON
    /// or JSON file at `path`, is written, counting that file's rows from 0.
    /// The row starts on line `line`.
    pub(super) fn places(
        &mut self,
        path: &str,
        (row, line): (usize, u32),
        wrong: &[Wrong],
    ) -> Vec<Option<TextPlace>> {
        if self.last.as_ref().is_none_or(|(last, _)| last != path) {
            let text = self.bundle.file(path);
            let read = text.and_then(|text| {
                let root = ron_text::parse(&text).ok()?;
                Some((text, root))
            });
            self.last = Some((path.to_owned(), read));
        }
        let read = self.last.as_ref().and_then(|(_, read)| read.as_ref());
        let row = read.and_then(|(text, root)| Some((text, root.items().get(row)?.value())));
        (0..wrong.len())
            .map(|at| {
                let (text, row) = row?;
                let start = (row.span().start, line);
                Some(place(text, start, offset(text, row, wrong, at)?))
            })
            .collect()
    }
}

/// The byte of `text` where reference `at` of `wrong` starts, in `row`: the
/// text literals of its field that say its id are the references to it, in
/// order, after those of another meaning (a name that is the same word).
fn offset(text: &str, row: &Node, wrong: &[Wrong], at: usize) -> Option<usize> {
    let this = wrong.get(at)?;
    let same = |other: &&Wrong| other.field == this.field && other.id == this.id;
    let after = wrong[at..].iter().filter(same).count();
    let field = this.field.as_ref().and_then(|name| field(text, row, name));
    let mut found = Vec::new();
    literals(text, field.unwrap_or(row), &this.id, &mut found);
    found.get(found.len().checked_sub(after)?).copied()
}

/// The value of `row`'s field `name`, written `name:` in RON and `"name":`
/// in JSON.
fn field<'r>(text: &str, row: &'r Node, name: &str) -> Option<&'r Node> {
    let named = |item: &&ron_text::Item| {
        let key = item.key().and_then(|key| text.get(key)).unwrap_or_default();
        key.trim_matches('"') == name
    };
    Some(row.items().iter().find(named)?.value())
}

/// Adds where each text literal of `node` that says `id` starts, in order.
fn literals(text: &str, node: &Node, id: &str, found: &mut Vec<usize>) {
    let says = |span: Range<usize>| {
        let literal = text.get(span.clone())?;
        let said = literal
            .starts_with(['"', 'r'])
            .then(|| ::ron::from_str::<String>(literal).ok())??;
        (said == id).then_some(span.start)
    };
    if node.container().is_none() {
        found.extend(says(node.span()));
    }
    for item in node.items() {
        found.extend(item.key().and_then(says));
        literals(text, item.value(), id, found);
    }
}

/// The place of byte `at` of `text`, in the row that starts at byte `row`,
/// on line `line`: a file with many wrong rows is counted through once, not
/// once for each.
fn place(text: &str, (row, line): (usize, u32), at: usize) -> TextPlace {
    let ends = text.get(row..at).unwrap_or_default().matches('\n').count();
    let start = text.get(..at).and_then(|before| before.rfind('\n'));
    let before = text.get(start.map_or(0, |end| end + 1)..at);
    TextPlace {
        line: line.saturating_add(line_u32(ends)),
        column: line_u32(before.unwrap_or_default().chars().count()).saturating_add(1),
    }
}
