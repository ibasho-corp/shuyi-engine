//! A game's own table read from RON, JSON and CSV (ticket 2230, ADR-0180):
//! one kind, three formats, each claiming its own extension, and the table
//! baked into a pack from either new one.

use serde::{Deserialize, Serialize};
use shuyi_assets::csv::Csv;
use shuyi_assets::format::{AssetKind, Formats};
use shuyi_assets::json::Json;
use shuyi_assets::pack::{Bake, Pack};
use shuyi_assets::ron::Ron;
use shuyi_assets::{Bundle, Layer};

/// One item of a shop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Item {
    name: String,
    price: u32,
    rare: bool,
    slot: Slot,
    note: Option<String>,
}

/// Where an item is worn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Slot {
    Hand,
    Head,
}

/// The shop's table: a plain list in RON and JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
struct Items(Vec<Item>);

impl AssetKind for Items {
    const NAME: &str = "items";
}

impl From<Vec<Item>> for Items {
    fn from(rows: Vec<Item>) -> Self {
        Self(rows)
    }
}

const RON: &[u8] = br#"[
    (name: "sword", price: 30, rare: false, slot: Hand, note: None),
    (name: "crown", price: 500, rare: true, slot: Head, note: Some("the king's")),
]
"#;

const JSON: &[u8] = br#"[
  {"name": "sword", "price": 30, "rare": false, "slot": "Hand", "note": null},
  {"name": "crown", "price": 500, "rare": true, "slot": "Head", "note": "the king's"}
]
"#;

/// As a spreadsheet saves it: a byte-order mark and CRLF line ends.
const CSV: &[u8] = b"\xef\xbb\xbfname, price, rare, slot, note\r\nsword, 30, false, Hand,\r\ncrown, 500, true, Head, the king's\r\n";

/// The value every fixture holds.
fn items() -> Items {
    Items(vec![
        Item {
            name: "sword".into(),
            price: 30,
            rare: false,
            slot: Slot::Hand,
            note: None,
        },
        Item {
            name: "crown".into(),
            price: 500,
            rare: true,
            slot: Slot::Head,
            note: Some("the king's".into()),
        },
    ])
}

/// The three formats of [`Items`].
fn formats() -> Formats {
    let mut formats = Formats::standard();
    formats
        .register(Ron::<Items>::new())
        .and_then(|()| formats.register(Json::<Items>::new()))
        .and_then(|()| formats.register(Csv::<Items, Item>::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    formats
}

static FILES: &[(&str, &[u8])] = &[
    ("data/both.json", JSON),
    ("data/both.ron", RON),
    ("data/items.csv", CSV),
    ("data/items.json", JSON),
    ("data/items.ron", RON),
];

fn bundle() -> Bundle {
    Bundle::new(vec![Layer::table("base", FILES)])
}

#[test]
fn one_table_reads_the_same_from_ron_json_and_csv() {
    let formats = formats();
    let bundle = bundle();
    for path in ["data/items.ron", "data/items.json", "data/items.csv"] {
        assert_eq!(formats.load::<Items>(&bundle, path), Ok(items()), "{path}");
    }
}

#[test]
fn an_id_two_files_could_be_names_both() {
    let error = formats()
        .find::<Items>(&bundle(), "data/both")
        .err()
        .unwrap_or_else(|| panic!("an error expected"));
    assert_eq!(error.file, "base/data/both");
    assert!(error.message.contains("base/data/both.ron"), "{error}");
    assert!(error.message.contains("base/data/both.json"), "{error}");
}

#[test]
fn the_standard_formats_hold_none_of_a_games_table() {
    // The engine's kinds hold neither either: `json.rs`'s unit tests.
    assert_eq!(Formats::standard().ids::<Items>(), Vec::<&str>::new());
}

#[test]
fn a_table_baked_from_json_or_csv_equals_its_source() {
    static FROM_JSON: &[(&str, &[u8])] = &[("data/items.json", JSON)];
    static FROM_CSV: &[(&str, &[u8])] = &[("data/items.csv", CSV)];
    for (path, files) in [("json", FROM_JSON), ("csv", FROM_CSV)] {
        let source = Bundle::new(vec![Layer::table("base", files)]);
        let mut formats = formats();
        let bake = Bake::new("tables 1").asset::<Items>("data/items");
        bake.register(&mut formats)
            .unwrap_or_else(|e| panic!("{e}"));
        let baked = bake
            .bake(&formats, &source, None)
            .unwrap_or_else(|e| panic!("{path}: {e:?}"));
        let pack = Pack::open(&baked.bytes, "tables 1").unwrap_or_else(|e| panic!("{e}"));
        let packed = Bundle::new(vec![pack.into_owned().into_layer("pack")]);
        assert_eq!(bake.check(&formats, &source, &packed), [], "{path}");
        assert_eq!(
            formats.load::<Items>(&packed, "data/items"),
            Ok(items()),
            "{path}"
        );
    }
}
