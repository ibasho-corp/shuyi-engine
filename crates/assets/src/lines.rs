//! Where an asset's parts were written: kept beside it, and no part of the
//! asset itself.
use crate::prelude::*;

use alloc::sync::Arc;

use crate::error::line_u32;
use crate::ron_template::Expanded;
use crate::ron_text;

/// Lines of a source file kept in an asset for the messages of its later
/// checks. Two are always equal, so an asset read from a pack, whose
/// binary form leaves them out, equals the one read from its text: a
/// problem of a baked asset names its file and no line.
#[derive(Debug, Clone, Default)]
pub(crate) struct Lines<T>(pub(crate) T);

impl<T> PartialEq for Lines<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for Lines<T> {}

/// Where the rows of a file that holds a list of them are, as its format
/// notes it ([`DecodeCx::note_rows`](crate::format::DecodeCx::note_rows)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rows {
    /// Each row's line.
    pub(crate) lines: Vec<u32>,
    /// Whether a row is a line of cells under a header (CSV), not a value
    /// [`ron_text`] reads (RON, JSON).
    pub(crate) cells: bool,
    /// The entry of each row a template made, by its number, and the text
    /// the rows were read from: `None` for a file with no template.
    pub(crate) copies: Option<Arc<Copies>>,
}

/// The rows of a file with templates.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Copies {
    pub(crate) expanded: Expanded,
    /// Each row's entry: `None` for a row written by hand.
    pub(crate) entries: Vec<Option<String>>,
}

impl Rows {
    /// The items of the list `text` holds, in RON or JSON.
    pub(crate) fn in_tree(text: &str) -> Self {
        let mut counter = LineCounter::new(text);
        let root = ron_text::parse(text).ok();
        let items = root.as_ref().map_or(&[][..], ron_text::Node::items);
        Self {
            lines: items
                .iter()
                .map(|item| counter.at(item.span().start))
                .collect(),
            cells: false,
            copies: None,
        }
    }

    /// The items of the list `expanded` holds, each on the line its author
    /// wrote.
    pub(crate) fn in_expanded(expanded: Expanded) -> Self {
        if !expanded.has_copies() {
            return Self::in_tree(expanded.text());
        }
        let root = ron_text::parse(expanded.text()).ok();
        let items = root.as_ref().map_or(&[][..], ron_text::Node::items);
        let (lines, entries) = items
            .iter()
            .map(|item| {
                let (place, entry) = expanded.back(item.span().start);
                (place.line, entry.map(ToOwned::to_owned))
            })
            .unzip();
        Self {
            lines,
            cells: false,
            copies: Some(Arc::new(Copies { expanded, entries })),
        }
    }
}

/// Counts the lines of a text once, for places asked for in order.
pub(crate) struct LineCounter<'t> {
    text: &'t [u8],
    /// How far it has counted, and that byte's line.
    byte: usize,
    line: u32,
}

impl<'t> LineCounter<'t> {
    pub(crate) fn new(text: &'t str) -> Self {
        Self {
            text: text.as_bytes(),
            byte: 0,
            line: 1,
        }
    }

    /// The 1-based line of byte `at`, at or after the one asked for last.
    pub(crate) fn at(&mut self, at: usize) -> u32 {
        let at = at.min(self.text.len());
        let passed = self.text.get(self.byte..at).unwrap_or_default();
        // One piece more than line ends.
        let ends = passed.split(|&b| b == b'\n').count() - 1;
        self.line = self.line.saturating_add(line_u32(ends));
        self.byte = at.max(self.byte);
        self.line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_no_part_of_what_is_compared() {
        assert_eq!(Lines(1), Lines(2));
    }

    #[test]
    fn a_counter_gives_each_bytes_line_once_past_it() {
        let mut counter = LineCounter::new("a\nb\r\n\nc");
        let lines = [0, 1, 2, 2, 5, 6, 7].map(|at| counter.at(at));
        assert_eq!(lines, [1, 1, 2, 2, 3, 4, 4]);
        // Past the end, it stays on the last line.
        assert_eq!(counter.at(99), 4);
    }

    #[test]
    fn the_rows_of_a_list_in_ron_and_in_json_are_its_items() {
        let ron = "// Goods.\n[\n    (id: \"a\"), (id: \"b\"),\n    // Baked.\n    (\n        id: \"c\",\n    ),\n]\n";
        assert_eq!(Rows::in_tree(ron).lines, [3, 3, 5]);
        let json =
            "[\n  {\"id\": \"\\u0061\"},\n  {\"id\": \"b\", \"n\": -1.5e3, \"o\": null}\n]\n";
        assert_eq!(Rows::in_tree(json).lines, [2, 3]);
        assert_eq!(Rows::in_tree("[").lines, Vec::<u32>::new());
    }
}
