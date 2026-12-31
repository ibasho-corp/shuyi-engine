//! Where a wrong reference is in its file: looked for in the text only
//! once there is one to report.
use crate::prelude::*;

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use core::ops::Range;

use super::walk::Wrong;
use crate::bundle::Bundle;
use crate::ron::TextPlace;
use crate::ron_template::Expanded;
use crate::ron_text::{self, Node};

/// Where a wrong reference is written, and the entry of the template's copy
/// that wrote it.
pub(super) type Spot = (TextPlace, Option<String>);

/// The files of rows that hold wrong references, each parsed once: a
/// table's rows are asked about file by file.
pub(super) struct Texts<'b> {
    bundle: &'b Bundle,
    /// The path of the file asked about last, and its text; `None` for one
    /// that isn't text.
    last: Option<(String, Option<Text>)>,
}

/// The text of a file, and the value it holds.
struct Text {
    source: Cow<'static, str>,
    root: Node,
    reached: Reached,
}

impl<'b> Texts<'b> {
    pub(super) fn new(bundle: &'b Bundle) -> Self {
        Self { bundle, last: None }
    }

    /// Where each of `wrong`, the wrong references of row `row` of the RON
    /// or JSON file at `path`, is written, counting that file's rows from 0:
    /// `None` when the text doesn't tell. A file with templates is looked
    /// through as `expanded` writes it out, and the places are the author's.
    pub(super) fn places(
        &mut self,
        path: &str,
        row: usize,
        wrong: &[Wrong],
        expanded: Option<&Expanded>,
    ) -> Vec<Option<Spot>> {
        if self.last.as_ref().is_none_or(|(last, _)| last != path) {
            let text = match expanded {
                Some(expanded) => Some(Cow::Owned(expanded.text().to_owned())),
                None => self.bundle.file(path),
            };
            let read = text.and_then(|text| {
                let root = ron_text::parse(&text).ok()?;
                Some(Text {
                    source: text,
                    root,
                    reached: Reached::START,
                })
            });
            self.last = Some((path.to_owned(), read));
        }
        let mut places = vec![None; wrong.len()];
        let read = self.last.as_mut().and_then(|(_, read)| read.as_mut());
        let Some(Text {
            source: text,
            root,
            reached,
        }) = read
        else {
            return places;
        };
        if let Some(item) = root.items().get(row) {
            let mut starts = starts(text, item.value(), wrong);
            // In the order of the text, which is then counted through once.
            starts.sort_unstable();
            for (start, at) in starts {
                places[at] = Some(match expanded {
                    Some(expanded) => {
                        let (place, entry) = expanded.back(start);
                        (place, entry.map(ToOwned::to_owned))
                    }
                    None => (reached.go(text, start), None),
                });
            }
        }
        places
    }
}

/// The byte of `text` where references of `wrong` start, in `row`, each
/// with its place in `wrong`.
///
/// The text literals of a field that say an id are the references to it,
/// in order, when there are as many, all to one kind. Otherwise the text
/// doesn't tell which is which (one may be a name that is the same word),
/// and those references are left out.
fn starts(text: &str, row: &Node, wrong: &[Wrong]) -> Vec<(usize, usize)> {
    let mut said = BTreeMap::new();
    literals(text, row, &mut said);
    let mut fields = BTreeMap::new();
    for item in row.items() {
        let key = item.key().and_then(|key| text.get(key)).unwrap_or_default();
        // `name:` in RON, `"name":` in JSON.
        fields.insert(key.trim_matches('"'), item.value().span());
    }
    let mut alike = BTreeMap::<_, Vec<usize>>::new();
    for (at, one) in wrong.iter().enumerate() {
        alike.entry((&one.field, &one.id)).or_default().push(at);
    }
    let mut starts = Vec::new();
    for ((field, id), refs) in alike {
        let field = field.as_ref().and_then(|name| fields.get(&**name));
        let within = field.cloned().unwrap_or_else(|| row.span());
        let found = said.get(id).map_or(&[][..], Vec::as_slice);
        let found: Vec<_> = found
            .iter()
            .filter(|start| within.contains(start))
            .collect();
        let kind = |at: &usize| (wrong[*at].kind, wrong[*at].loaded);
        let one_kind = refs.iter().all(|at| kind(at) == kind(&refs[0]));
        if one_kind && found.len() == refs.len() {
            starts.extend(found.into_iter().copied().zip(refs));
        }
    }
    starts
}

/// Adds where each text literal of `node` starts to those of what it says,
/// in order.
fn literals(text: &str, node: &Node, said: &mut BTreeMap<String, Vec<usize>>) {
    if node.container().is_none() {
        literal(text, node.span(), said);
    }
    for item in node.items() {
        if let Some(key) = item.key() {
            literal(text, key, said);
        }
        literals(text, item.value(), said);
    }
}

/// Adds the start of `span` to those of what it says, if it is a text
/// literal.
fn literal(text: &str, span: Range<usize>, said: &mut BTreeMap<String, Vec<usize>>) {
    let start = span.start;
    let literal = text.get(span).filter(|text| text.starts_with(['"', 'r']));
    if let Some(says) = literal.and_then(|text| ::ron::from_str(text).ok()) {
        said.entry(says).or_default().push(start);
    }
}

/// How far a text was counted through, and the place there: a file with
/// many wrong references is counted once, not once for each.
struct Reached {
    byte: usize,
    place: TextPlace,
}

impl Reached {
    const START: Self = Self {
        byte: 0,
        place: TextPlace { line: 1, column: 1 },
    };

    /// The place of byte `at` of `text`, counted on from the last, or from
    /// the start for one before it (a table given one file twice).
    fn go(&mut self, text: &str, at: usize) -> TextPlace {
        let passed = text.get(self.byte..at).unwrap_or_else(|| {
            *self = Self::START;
            text.get(..at).unwrap_or_default()
        });
        for c in passed.chars() {
            if c == '\n' {
                self.place.line += 1;
                self.place.column = 1;
            } else {
                self.place.column += 1;
            }
        }
        self.byte = at;
        self.place
    }
}
