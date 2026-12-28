//! Three tables whose rows name each other's (ticket 3848): goods in a CSV
//! file, towns in two RON files and errands in one, loaded, broken, baked
//! into a pack and named in a state.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use shuyi_assets::csv::Csv;
use shuyi_assets::format::Formats;
use shuyi_assets::pack::{Bake, Pack};
use shuyi_assets::ron::Ron;
use shuyi_assets::table::{Row, RowId, RowRef, Table, TableSet};
use shuyi_assets::{Bundle, ContentError, Layer};
use shuyi_core::state_hash;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Good {
    id: String,
    price: u32,
    grown_in: Option<RowRef<Town>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Town {
    id: String,
    buys: Vec<RowRef<Good>>,
    roads: Vec<RowRef<Town>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Errand {
    id: String,
    bring: BTreeMap<RowRef<Good>, u32>,
    to: RowRef<Town>,
    then: Option<RowRef<Errand>>,
}

impl Row for Good {
    const NAME: &str = "good";

    fn id(&self) -> &str {
        &self.id
    }
}

impl Row for Town {
    const NAME: &str = "town";

    fn id(&self) -> &str {
        &self.id
    }
}

impl Row for Errand {
    const NAME: &str = "errand";

    fn id(&self) -> &str {
        &self.id
    }
}

static FILES: &[(&str, &[u8])] = &[
    (
        "errands.ron",
        include_bytes!("../fixtures/rows/errands.ron"),
    ),
    ("goods.csv", include_bytes!("../fixtures/rows/goods.csv")),
    (
        "towns/coast.ron",
        include_bytes!("../fixtures/rows/towns/coast.ron"),
    ),
    (
        "towns/inland.ron",
        include_bytes!("../fixtures/rows/towns/inland.ron"),
    ),
];

fn formats() -> Formats {
    let mut formats = Formats::standard();
    formats
        .register(Csv::<Table<Good>, Good>::new())
        .and_then(|()| formats.register(Ron::<Table<Town>>::new()))
        .and_then(|()| formats.register(Ron::<Table<Errand>>::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    formats
}

/// The game's data load: the same for its files and for its pack.
fn load(formats: &Formats, bundle: &Bundle) -> Result<TableSet, Vec<ContentError>> {
    TableSet::load(formats, bundle)
        .file::<Good>("goods")
        .folder::<Town>("towns")
        .file::<Errand>("errands")
        .finish()
}

/// Every row of `set` with its place, and what its references found.
fn told(set: &TableSet) -> Vec<String> {
    let mut told = Vec::new();
    let goods = set.table::<Good>().unwrap_or_else(|| panic!("no goods"));
    for (id, good) in goods.iter() {
        let from = good.grown_in.as_ref().and_then(RowRef::row);
        let from = from.and_then(|town| set.get(town)).map(Row::id);
        let place = goods.place(id).unwrap_or_else(|| panic!("no place"));
        told.push(format!("{place} {} from {from:?}", good.id()));
    }
    let errands = set
        .table::<Errand>()
        .unwrap_or_else(|| panic!("no errands"));
    for (id, errand) in errands.iter() {
        let to = errand.to.row().and_then(|town| set.get(town)).map(Row::id);
        let then = errand.then.as_ref().and_then(RowRef::row);
        let bring: Vec<_> = errand.bring.keys().map(RowRef::row).collect();
        let place = errands.place(id).unwrap_or_else(|| panic!("no place"));
        told.push(format!(
            "{place} {} to {to:?} then {then:?} bring {bring:?}",
            errand.id()
        ));
    }
    told
}

#[test]
fn three_linked_tables_load_and_resolve() {
    let set = load(&formats(), &Bundle::new(vec![Layer::table("base", FILES)]))
        .unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(
        told(&set),
        [
            "base/goods.csv:2 flour from Some(\"hill\")",
            "base/goods.csv:3 honey from None",
            "base/goods.csv:4 salt from Some(\"bay\")",
            "base/errands.ron:2 sweeten to Some(\"moor\") then Some(RowId(1)) bring [Some(RowId(1))]",
            "base/errands.ron:3 season to Some(\"bay\") then Some(RowId(0)) bring [Some(RowId(0)), Some(RowId(2))]",
        ]
    );
}

#[test]
fn every_problem_of_the_tables_is_told_at_once() {
    static BROKEN: &[(&str, &[u8])] = &[
        ("errands.ron", b"[\n    (id: \"sweeten\", bring: {\"honney\": 2}, to: \"moor\", then: None),\n]\n"),
        ("goods.csv", b"id,price,grown_in\nflour,2,hil\nhoney,9,bay\nsalt,4,bey\n"),
        ("towns/coast.ron", b"[\n    (id: \"bay\", buys: [], roads: []),\n    (id: \"moor\", buys: [], roads: []),\n]\n"),
        ("towns/inland.ron", b"[\n    (id: \"moor\", buys: [\"tea\"], roads: []),\n]\n"),
    ];
    let bundle = Bundle::new(vec![Layer::table("base", BROKEN)]);
    let errors = load(&formats(), &bundle).err().unwrap_or_default();
    let shown: Vec<_> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            "base/towns/inland.ron:2: the town id \"moor\" is written twice, here and at base/towns/coast.ron:3: keep one",
            "base/goods.csv:2: column `grown_in`: no town \"hil\"",
            "base/goods.csv:4: column `grown_in`: no town \"bey\"",
            "base/towns/inland.ron:2:25: no good \"tea\"",
            "base/errands.ron:2:29: no good \"honney\"",
        ]
    );
}

#[test]
fn the_tables_bake_and_resolve_when_read_from_the_pack() {
    let source = Bundle::new(vec![Layer::table("base", FILES)]);
    let mut formats = formats();
    let bake = Bake::new("rows 1")
        .asset::<Table<Good>>("goods")
        .asset::<Table<Town>>("towns/coast")
        .asset::<Table<Town>>("towns/inland")
        .asset::<Table<Errand>>("errands");
    bake.register(&mut formats)
        .unwrap_or_else(|e| panic!("{e}"));
    let baked = bake
        .bake(&formats, &source, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pack = Pack::open(&baked.bytes, "rows 1").unwrap_or_else(|e| panic!("{e}"));
    let packed = Bundle::new(vec![pack.into_owned().into_layer("pack")]);
    assert_eq!(bake.check(&formats, &source, &packed), []);

    let from_text = load(&formats, &source).unwrap_or_else(|e| panic!("{e:#?}"));
    let from_pack = load(&formats, &packed).unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(from_pack.table::<Town>(), from_text.table::<Town>());
    // The rows' files, and no lines: a pack keeps none.
    assert_eq!(
        told(&from_pack),
        [
            "pack/goods.csv flour from Some(\"hill\")",
            "pack/goods.csv honey from None",
            "pack/goods.csv salt from Some(\"bay\")",
            "pack/errands.ron sweeten to Some(\"moor\") then Some(RowId(1)) bring [Some(RowId(1))]",
            "pack/errands.ron season to Some(\"bay\") then Some(RowId(0)) bring [Some(RowId(0)), Some(RowId(2))]",
        ]
    );
}

#[test]
fn a_state_that_holds_row_ids_hashes_with_no_names() {
    // The town the player is at, and what the bag holds.
    let state = |at| {
        let bag = [RowId::<Good>::new(2), RowId::new(0)];
        (RowId::<Town>::new(at), bag)
    };
    assert!(state_hash(&state(1)).is_ok());
    // The rows' numbers are what is hashed.
    assert_eq!(state_hash(&state(1)), state_hash(&(1_u32, [2_u32, 0])));
    assert_ne!(state_hash(&state(1)), state_hash(&state(0)));
}

/// 10,000 rows of three references each, in RON: how long each part of
/// their load takes. Run by hand, with `--release --ignored --nocapture`.
#[test]
#[ignore = "prints times: the bench's `resolves-10000-rows` counts instructions in CI"]
fn times() {
    let row = |at: u32| {
        let (a, b) = ((at * 7) % 10_000, (at * 13) % 10_000);
        format!(
            "(id: \"town-{at}\", buys: [], roads: [\"town-{a}\", \"town-{b}\", \"town-{at}\"]),"
        )
    };
    let rows: Vec<_> = (0..10_000).map(row).collect();
    let text = format!("[\n{}\n]", rows.join("\n"));
    let files = BTreeMap::from([("towns.ron".to_owned(), text.into_bytes())]);
    let layer = Layer::owned("base".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"));
    let (bundle, formats) = (Bundle::new(vec![layer]), formats());
    for _ in 0..5 {
        let start = std::time::Instant::now();
        let load = TableSet::load(&formats, &bundle).file::<Town>("towns");
        let read = start.elapsed();
        let start = std::time::Instant::now();
        assert!(load.finish().is_ok());
        eprintln!("read {read:?}, finished {:?}", start.elapsed());
    }
}
