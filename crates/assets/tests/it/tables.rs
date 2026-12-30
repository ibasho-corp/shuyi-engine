//! A game's own table read from RON, JSON, CSV and a workbook's sheet
//! (tickets 2230 and 3852, ADR-0180 and ADR-0283): one kind, each format
//! claiming its own extension, and the table baked into a pack.

use serde::{Deserialize, Serialize};
use shuyi_assets::csv::Csv;
use shuyi_assets::format::{AssetKind, Formats};
use shuyi_assets::json::Json;
use shuyi_assets::pack::{Bake, Pack};
use shuyi_assets::ron::Ron;
use shuyi_assets::sheet::Workbook;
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

/// The same rows as workbooks, the crown's price a formula's cached value.
const XLSX: &[u8] = include_bytes!("../fixtures/sheet/items.xlsx");
const ODS: &[u8] = include_bytes!("../fixtures/sheet/items.ods");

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

/// The five formats of [`Items`].
fn formats() -> Formats {
    let mut formats = Formats::standard();
    formats
        .register(Ron::<Items>::new())
        .and_then(|()| formats.register(Json::<Items>::new()))
        .and_then(|()| formats.register(Csv::<Items, Item>::new()))
        .and_then(|()| formats.register(Workbook::<Items, Item>::new()))
        .and_then(|()| formats.register(Workbook::<Items, Item>::ods()))
        .unwrap_or_else(|e| panic!("{e}"));
    formats
}

static FILES: &[(&str, &[u8])] = &[
    ("data/both.json", JSON),
    ("data/both.ron", RON),
    ("data/items.csv", CSV),
    ("data/items.json", JSON),
    ("data/items.ods", ODS),
    ("data/items.ron", RON),
    ("data/items.xlsx", XLSX),
];

fn bundle() -> Bundle {
    Bundle::new(vec![Layer::table("base", FILES)])
}

#[test]
fn one_table_reads_the_same_from_every_format() {
    let formats = formats();
    let bundle = bundle();
    for extension in ["ron", "json", "csv", "xlsx", "ods"] {
        let path = &format!("data/items.{extension}");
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
fn a_table_baked_from_another_format_equals_its_source() {
    static FROM_JSON: &[(&str, &[u8])] = &[("data/items.json", JSON)];
    static FROM_CSV: &[(&str, &[u8])] = &[("data/items.csv", CSV)];
    static FROM_XLSX: &[(&str, &[u8])] = &[("data/items.xlsx", XLSX)];
    static FROM_ODS: &[(&str, &[u8])] = &[("data/items.ods", ODS)];
    let sources = [
        ("json", FROM_JSON),
        ("csv", FROM_CSV),
        ("xlsx", FROM_XLSX),
        ("ods", FROM_ODS),
    ];
    for (path, files) in sources {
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
