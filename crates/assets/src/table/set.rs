//! Every table of a game: filled from its files, checked together, and
//! read by the rules.
use crate::prelude::*;

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use core::any::{Any, TypeId};
use core::fmt;

use super::places::{Spot, Texts};
use super::walk::Wrong;
use super::{Place, Row, RowId, Table, names, no_row, no_table, walk};
use crate::bundle::Bundle;
use crate::error::{Code, ContentError, all_ok, codes, excerpt};
use crate::format::Formats;
use crate::lines::Copies;
use crate::ron_template::in_copy;

/// A game's tables, one for each kind of row, whose references are all
/// resolved: what a load made with [`TableSet::load`] gives. Copies share
/// the tables.
///
/// Without `std` (on the Playdate), a set's tables stay in memory for good:
/// a game loads its set once.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct TableSet(pub(super) Arc<Tables>);

impl TableSet {
    /// A load of tables from files of `bundle`, by `formats`, which has a
    /// format of each table's kind.
    pub fn load<'a>(formats: &'a Formats, bundle: &'a Bundle) -> TableLoader<'a> {
        TableLoader {
            formats,
            bundle,
            tables: Tables::default(),
            copies: Expansions::new(),
            errors: Vec::new(),
        }
    }

    /// The row `id`: `None` past the table's end, as an id read from a
    /// message may be, and in a set with no table of this kind.
    #[must_use]
    pub fn get<T: Row>(&self, id: RowId<T>) -> Option<&T> {
        self.table()?.get(id)
    }

    /// The table of kind `T`, if the load named a file of it.
    #[must_use]
    pub fn table<T: Row>(&self) -> Option<&Table<T>> {
        Some(&self.0.filled::<T>()?.table)
    }
}

/// A load of tables, before its checks ([`TableSet::load`]): name each
/// table's files, in the order its rows count, then
/// [`finish`](Self::finish).
#[derive(Debug)]
#[must_use = "`finish` checks the tables and gives them"]
#[non_exhaustive]
pub struct TableLoader<'a> {
    formats: &'a Formats,
    bundle: &'a Bundle,
    tables: Tables,
    copies: Expansions,
    errors: Vec<ContentError>,
}

impl TableLoader<'_> {
    /// Reads the file with id `id` ([`Formats::find`]) into the table of
    /// kind `T`, after the rows it has.
    pub fn file<T: Row>(mut self, id: &str) -> Self {
        match self.formats.find::<Table<T>>(self.bundle, id) {
            Ok(path) => self.read::<T>(&path),
            Err(error) => self.broken::<T>(vec![error]),
        }
        self
    }

    /// Reads each file directly inside folder `dir` that a format of the
    /// table claims, in the order of their paths, into the table of kind
    /// `T`. A folder with none is an error.
    pub fn folder<T: Row>(mut self, dir: &str) -> Self {
        let mut paths = self.bundle.files_in(dir);
        paths.retain(|path| self.formats.claims::<Table<T>>(path));
        for path in &paths {
            self.read::<T>(path);
        }
        if paths.is_empty() {
            let shown = self.bundle.display_path(dir);
            let message = format!("the folder has no file of rows ({})", T::NAME);
            let error = ContentError::new(shown, message).with_code(codes::MISSING_FILE);
            self.broken::<T>(vec![error]);
        }
        self
    }

    fn read<T: Row>(&mut self, path: &str) {
        match self.formats.read_rows::<Table<T>>(self.bundle, path) {
            Ok((rows, places)) => {
                let shown = self.bundle.display_path(path);
                self.tables.fill::<T>(|filled| {
                    filled.files.push(Source {
                        path: path.to_owned(),
                        first: filled.table.len(),
                        cells: places.as_ref().is_some_and(|places| places.cells),
                    });
                    let lines = places.as_ref().map_or(&[][..], |places| &places.lines);
                    let copies = places.as_ref().and_then(|places| places.copies.as_deref());
                    let entries = copies.map_or(&[][..], |copies| &copies.entries);
                    filled.table.append(rows, shown, lines, entries);
                });
                if let Some(copies) = places.and_then(|places| places.copies) {
                    let file = (TypeId::of::<T>(), path.to_owned());
                    self.copies.insert(file, copies);
                }
            }
            Err(errors) => self.broken::<T>(errors),
        }
    }

    /// Keeps the errors of a file of kind `T` that didn't read.
    fn broken<T: Row>(&mut self, errors: Vec<ContentError>) {
        self.tables.fill::<T>(|filled| filled.whole = false);
        self.errors.extend(errors);
    }

    /// The tables, once each row's id is checked and each reference has
    /// found its row.
    ///
    /// # Errors
    ///
    /// Every problem of every table at once: the files that didn't read,
    /// the ids that are empty or written twice (at the later row, naming
    /// both places), the old ids ([`Row::was`]) that a row has now or two
    /// rows list, and the references no row answers. A reference to a
    /// table with a file that didn't read isn't reported when no row
    /// answers it: that file may have the row.
    pub fn finish(mut self) -> Result<TableSet, Vec<ContentError>> {
        for kind in &mut self.tables.0 {
            kind.sort();
        }
        for kind in &self.tables.0 {
            kind.check_ids(&mut self.errors);
        }
        let tables = Arc::new(self.tables);
        names::walking(&tables, || {
            for kind in &tables.0 {
                kind.check_references(self.bundle, &self.copies, &mut self.errors);
            }
        });
        // Every reference has a row by now, but in a field that writes a copy
        // of its reference the copy got it.
        if self.errors.is_empty() {
            names::checking(&tables, || {
                for kind in &tables.0 {
                    kind.check_references(self.bundle, &self.copies, &mut self.errors);
                }
            });
        }
        all_ok(TableSet(tables), self.errors)
    }
}

/// The table of each kind of row: a [`Filled`] each.
#[derive(Debug, Default)]
pub(super) struct Tables(Vec<Box<dyn Kind>>);

/// What a reference's id is, among the tables.
pub(super) enum Found<T> {
    /// The row that has it.
    Row(RowId<T>),
    /// No row has it, and one had it before, whose id now this is.
    Renamed(String),
    /// Its table was read whole, and no row has it.
    NoRow,
    /// Its table has a file that didn't read, which may have it.
    Unsure,
    /// No table of its kind was loaded.
    NoTable,
    /// Looked up before: the reference has its row, or isn't the one that
    /// was given it.
    Kept,
}

impl Tables {
    fn filled<T: Row>(&self) -> Option<&Filled<T>> {
        let mut kinds = self.0.iter();
        kinds.find_map(|kind| (&**kind as &dyn Any).downcast_ref())
    }

    /// Runs `fill` on the table of kind `T`, empty if it is new.
    fn fill<T: Row>(&mut self, fill: impl FnOnce(&mut Filled<T>)) {
        let kinds = self.0.iter_mut();
        let mut known = kinds.filter_map(|kind| (&mut **kind as &mut dyn Any).downcast_mut());
        if let Some(filled) = known.next() {
            fill(filled);
            return;
        }
        let mut filled = Filled::new();
        fill(&mut filled);
        self.0.push(Box::new(filled));
    }

    /// The id of row `row`.
    pub(super) fn name<T: Row>(&self, row: RowId<T>) -> Option<&str> {
        Some(self.filled::<T>()?.table.get(row)?.id())
    }

    /// The row with id `id`.
    pub(super) fn find<T: Row>(&self, id: &str) -> Option<RowId<T>> {
        self.filled::<T>()?.table.find(id)
    }

    /// The row that had the id `old` before, and its id now.
    pub(super) fn renamed<T: Row>(&self, old: &str) -> Option<(RowId<T>, &str)> {
        let table = &self.filled::<T>()?.table;
        let row = table.renamed(old)?;
        Some((row, table.id_of(row.index())))
    }

    /// What a save is told whose `id` is no row's of kind `T`, with the
    /// files that would have it.
    pub(super) fn unknown<T: Row>(&self, id: &str) -> String {
        let Some(filled) = self.filled::<T>() else {
            return no_table(T::NAME, id);
        };
        let mut message = no_row(T::NAME, id);
        if let [first, more @ ..] = &*filled.table.written.0.files {
            message = format!("{message} in {first}");
            if !more.is_empty() {
                message = format!("{message} and {} more", more.len());
            }
        }
        message
    }

    /// What `id` is among the rows of kind `T`.
    pub(super) fn look_up<T: Row>(&self, id: &str) -> Found<T> {
        let Some(filled) = self.filled::<T>() else {
            return Found::NoTable;
        };
        if let Some(row) = filled.table.find(id) {
            Found::Row(row)
        } else if let Some((_, now)) = self.renamed::<T>(id) {
            Found::Renamed(now.to_owned())
        } else if filled.whole {
            Found::NoRow
        } else {
            Found::Unsure
        }
    }
}

/// One table of a load.
struct Filled<T> {
    table: Table<T>,
    /// The files its rows were read from, in the table's order of files.
    files: Vec<Source>,
    /// Whether each of its files was read.
    whole: bool,
}

/// A file a table's rows were read from.
struct Source {
    path: String,
    /// The number of its first row.
    first: usize,
    /// Whether its rows are cells under a header.
    cells: bool,
}

/// What the templates of the files that have any were written out as, by a
/// table's type of row and the file: kept for the load's checks alone.
type Expansions = BTreeMap<(TypeId, String), Arc<Copies>>;

/// A [`Filled`] of any kind of row.
trait Kind: Any + fmt::Debug + Send + Sync {
    fn sort(&mut self);

    /// Reports each id that is empty or an earlier row's, and each old id
    /// that is empty, a row's now or an earlier row's too.
    fn check_ids(&self, errors: &mut Vec<ContentError>);

    /// Resolves each row's references, in [`names::walking`], and reports
    /// those no row answers; in [`names::checking`], those that didn't keep
    /// their row.
    fn check_references(
        &self,
        bundle: &Bundle,
        copies: &Expansions,
        errors: &mut Vec<ContentError>,
    );
}

impl<T: Row> Filled<T> {
    fn new() -> Self {
        Self {
            table: Table::from(Vec::new()),
            files: Vec::new(),
            whole: true,
        }
    }

    /// The file row `id` was read from.
    fn source(&self, id: RowId<T>) -> Option<&Source> {
        let after = self.files.partition_point(|file| file.first <= id.place());
        self.files.get(after.checked_sub(1)?)
    }

    /// Where the row numbered `row` was written, as errors show it.
    fn shown(&self, row: u32) -> String {
        let place = self.table.place(RowId::new(row));
        place.map_or_default(|place| place.to_string())
    }

    /// Each row with an old id that is empty, a row's now or an earlier
    /// row's too, and why it is wrong.
    fn wrong_old_ids(&self) -> Vec<(u32, (Code, String))> {
        let rows = self.table.iter();
        let mut old: Vec<(&str, u32)> = rows
            .flat_map(|(at, row)| row.was().iter().map(move |id| (&**id, at.index())))
            .collect();
        old.sort_unstable();
        // One row may list an id twice: it is the same row's.
        old.dedup();
        let mut found = Vec::new();
        let mut last = None;
        for (id, row) in old {
            let earlier = last.replace((id, row)).filter(|&(other, _)| other == id);
            let shown = excerpt(id);
            if id.is_empty() {
                let message = format!("a row ({}) lists an empty old id", T::NAME);
                found.push((row, (codes::UNKNOWN_NAME, message)));
            } else if let Some(now) = self.table.find(id) {
                let message = format!(
                    "the old {} id \"{shown}\" is the id of the row at {}: a save can't tell \
                     the two apart, so give that row an id never used",
                    T::NAME,
                    self.shown(now.index())
                );
                found.push((row, (codes::DUPLICATE, message)));
            } else if let Some((_, first)) = earlier {
                let message = format!(
                    "the old {} id \"{shown}\" is listed by two rows, here and at {}: keep one",
                    T::NAME,
                    self.shown(first)
                );
                found.push((row, (codes::DUPLICATE, message)));
            }
        }
        found
    }
}

/// The error of `wrong`, a reference of the row written at `row`, itself
/// written at `at` when that is known. In a file of cells it names its
/// column, as every error of a cell does (ADR-0180 §4).
fn unanswered(row: Place<'_>, source: &Source, wrong: &Wrong, at: Option<&Spot>) -> ContentError {
    let mut message = if wrong.loaded {
        no_row(wrong.kind, &wrong.id)
    } else {
        no_table(wrong.kind, &wrong.id)
    };
    if let Some(now) = &wrong.now {
        message = format!("{message}: its id is \"{}\" now", excerpt(now));
    }
    if let Some(column) = wrong.field.as_ref().filter(|_| source.cells) {
        message = format!("column `{column}`: {message}");
    }
    // A copy of a template inside the row, which names no entry itself.
    let entry = at.as_ref().and_then(|at| at.1.as_deref());
    if let Some(entry) = entry.filter(|_| row.entry.is_none()) {
        message = in_copy(&message, entry);
    }
    let error = row.error(message).with_code(codes::UNKNOWN_NAME);
    match at {
        Some((at, _)) => error.at(at.line, Some(at.column)),
        None => error,
    }
}

impl<T> fmt::Debug for Filled<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let paths = self.files.iter().map(|file| &file.path);
        f.debug_list().entries(paths).finish()
    }
}

impl<T: Row> Kind for Filled<T> {
    fn sort(&mut self) {
        self.table.sort();
    }

    fn check_ids(&self, errors: &mut Vec<ContentError>) {
        let table = &self.table;
        let mut found = Vec::new();
        // The first row of the id the rows are at.
        let mut first = None;
        for &(_, row) in &table.by_id {
            let id = table.id_of(row);
            let message = if id.is_empty() {
                Some((
                    codes::UNKNOWN_NAME,
                    format!("a row ({}) has an empty id", T::NAME),
                ))
            } else if let Some(first) = first.filter(|&first| table.id_of(first) == id) {
                let message = format!(
                    "the {} id \"{}\" is written twice, here and at {}: keep one",
                    T::NAME,
                    excerpt(id),
                    self.shown(first)
                );
                Some((codes::DUPLICATE, message))
            } else {
                first = Some(row);
                None
            };
            found.extend(message.map(|message| (row, message)));
        }
        found.extend(self.wrong_old_ids());
        // By id until here; reported in the order they are written.
        found.sort_by_key(|&(row, _)| row);
        errors.extend(found.into_iter().filter_map(|(row, (code, message))| {
            let place = table.place(RowId::new(row))?;
            Some(place.error(message).with_code(code))
        }));
    }

    fn check_references(
        &self,
        bundle: &Bundle,
        copies: &Expansions,
        errors: &mut Vec<ContentError>,
    ) {
        let mut texts = Texts::new(bundle);
        for (id, row) in self.table.iter() {
            let wrong = walk::wrong_in(row);
            if wrong.as_ref().is_ok_and(Vec::is_empty) {
                continue;
            }
            let (Some(place), Some(source)) = (self.table.place(id), self.source(id)) else {
                continue;
            };
            match wrong {
                Ok(wrong) => {
                    let places = match place.line {
                        Some(_) if !source.cells => {
                            let copies = copies.get(&(TypeId::of::<T>(), source.path.clone()));
                            let expanded = copies.map(|copies| &copies.expanded);
                            let row = id.place() - source.first;
                            texts.places(&source.path, row, &wrong, expanded)
                        }
                        _ => vec![None; wrong.len()],
                    };
                    let told = wrong.iter().zip(places);
                    errors.extend(
                        told.map(|(wrong, at)| unanswered(place, source, wrong, at.as_ref())),
                    );
                }
                Err(why) => errors.push(place.error(format!(
                    "the references of a row ({}) can't be read, as its `Serialize` fails: {why}",
                    T::NAME
                ))),
            }
        }
    }
}
