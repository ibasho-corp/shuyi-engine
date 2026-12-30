//! The table of `bench`'s fixture `resolves-10000-rows`: the toy checks and
//! resolves it in one frame, whose instructions are counted.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use shuyi_assets::ron::Ron;
use shuyi_assets::table::{Row, RowRef, Table, TableLoader, TableSet};
use shuyi_assets::{Bundle, Formats, Layer};

/// The frame the rows are checked and resolved in.
const FRAME: u64 = 3;

/// A stop of a ring of them, which names the stops beside it.
#[derive(Debug, Serialize, Deserialize)]
struct Stop {
    id: String,
    before: RowRef<Self>,
    after: RowRef<Self>,
}

impl Row for Stop {
    const NAME: &str = "stop";

    fn id(&self) -> &str {
        &self.id
    }
}

/// A table of stops, read before the first frame.
pub(super) struct Ring {
    /// Read and not finished: what is left is to check the ids and resolve
    /// the references.
    load: Option<TableLoader<'static>>,
    /// The table resolved, kept so that no frame counts its end.
    set: Option<TableSet>,
}

impl Ring {
    /// A ring of `count` stops.
    pub(super) fn new(count: u64) -> Result<Self, String> {
        Ok(Self {
            load: Some(stops(count)?),
            set: None,
        })
    }

    /// Frame `frame` is presented: the rows are resolved in [`FRAME`].
    ///
    /// # Panics
    ///
    /// If the load fails, so that no bench passes without its table.
    pub(super) fn present(&mut self, frame: u64) {
        if frame == FRAME {
            let set = self.load.take().map(TableLoader::finish).transpose();
            self.set = set.unwrap_or_else(|errors| panic!("the rows don't load: {errors:?}"));
        }
    }
}

/// A load of `count` stops, read from RON. What it borrows is kept for
/// good, as a tool program makes one.
fn stops(count: u64) -> Result<TableLoader<'static>, String> {
    let mut text = String::from("[\n");
    for at in 0..count {
        let (before, after) = ((at + count - 1) % count, (at + 1) % count);
        let _ = writeln!(
            text,
            "(id: \"stop-{at}\", before: \"stop-{before}\", after: \"stop-{after}\"),"
        );
    }
    text.push(']');
    let files = BTreeMap::from([("stops.ron".to_owned(), text.into_bytes())]);
    let layer = Layer::owned("toy".to_owned(), files).map_err(|e| e.to_string())?;
    let mut formats = Formats::new();
    formats
        .register(Ron::<Table<Stop>>::new())
        .map_err(|e| e.to_string())?;
    let bundle: &'static Bundle = Box::leak(Box::new(Bundle::new(vec![layer])));
    let formats: &'static Formats = Box::leak(Box::new(formats));
    Ok(TableSet::load(formats, bundle).file::<Stop>("stops"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_names_the_stops_beside_each_from_its_frame_on() {
        let mut ring = Ring::new(3).unwrap();
        for frame in 1..FRAME {
            ring.present(frame);
            assert!(ring.set.is_none(), "{frame}");
        }
        ring.present(FRAME);
        let set = ring.set.unwrap();
        let stops = set.table::<Stop>().unwrap();
        let beside: Vec<_> = stops
            .iter()
            .map(|(_, stop)| [stop.before.row(), stop.after.row()])
            .map(|rows| rows.map(|row| row.map(shuyi_assets::table::RowId::index)))
            .collect();
        let row = |before, after| [Some(before), Some(after)];
        assert_eq!(beside, [row(2, 1), row(0, 2), row(1, 0)]);
    }

    #[test]
    #[should_panic(expected = "the rows don't load: [")]
    fn a_ring_that_doesnt_load_stops_the_bench() {
        let load = stops(3).unwrap().file::<Stop>("gone");
        let mut ring = Ring {
            load: Some(load),
            set: None,
        };
        ring.present(FRAME);
    }
}
