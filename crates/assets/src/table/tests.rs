use alloc::collections::BTreeMap;
use core::hash::BuildHasher;

use proptest::prelude::*;
use serde::{Deserialize, Serialize};

use super::*;
use crate::csv::Csv;
use crate::error::codes;
use crate::json::Json;
use crate::ron::Ron;
use crate::{Bundle, Formats, Layer};

mod renamed;

/// A good, made from others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Good {
    id: String,
    /// What a player reads, which may be the same word as an id.
    #[serde(default)]
    name: String,
    #[serde(default)]
    made_from: Vec<RowRef<Self>>,
    #[serde(default)]
    sold_in: Option<RowRef<Town>>,
}

/// A town, whose rows name goods and other towns in each way a row may.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Town {
    id: String,
    #[serde(default)]
    stock: BTreeMap<RowRef<Good>, u32>,
    #[serde(default)]
    gate: Gate,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Gate {
    #[default]
    Open,
    To(RowRef<Town>),
    Toll {
        pays: RowRef<Good>,
        at: (u8, RowRef<Town>),
    },
}

/// A row of a flat file: a good and the town it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Trade {
    id: String,
    good: RowRef<Good>,
    from: Option<RowRef<Town>>,
}

macro_rules! rows {
    ($($row:ty: $name:literal,)*) => {$(
        impl Row for $row {
            const NAME: &str = $name;

            fn id(&self) -> &str {
                &self.id
            }
        }
    )*};
}

rows! { Good: "good", Town: "town", Trade: "trade", }

fn formats() -> Formats {
    let mut formats = Formats::new();
    formats
        .register(Ron::<Table<Good>>::new())
        .and_then(|()| formats.register(Json::<Table<Good>>::new()))
        .and_then(|()| formats.register(Ron::<Table<Town>>::new()))
        .and_then(|()| formats.register(Ron::<Table<Trade>>::new()))
        .and_then(|()| formats.register(Csv::<Table<Trade>, Trade>::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    formats
}

/// A bundle of `files`.
fn bundle(files: &[(&str, &str)]) -> Bundle {
    let files = files
        .iter()
        .map(|&(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
        .collect();
    let layer = Layer::owned("base".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"));
    Bundle::new(vec![layer])
}

/// The set of `files`, each in the table its name says, or every error as
/// it is shown.
fn load(files: &[(&str, &str)]) -> Result<TableSet, Vec<String>> {
    let (formats, bundle) = (formats(), bundle(files));
    let mut load = TableSet::load(&formats, &bundle);
    for (path, _) in files {
        load = if path.starts_with("goods") {
            load.file::<Good>(path)
        } else if path.starts_with("towns") {
            load.file::<Town>(path)
        } else {
            load.file::<Trade>(path)
        };
    }
    load.finish()
        .map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

fn loaded(files: &[(&str, &str)]) -> TableSet {
    load(files).unwrap_or_else(|errors| panic!("{errors:#?}"))
}

fn errors(files: &[(&str, &str)]) -> Vec<String> {
    load(files).err().unwrap_or_default()
}

/// Whether `result` is an error whose text has `part`.
fn fails_with<T>(result: Result<T, impl ToString>, part: &str) -> bool {
    result.is_err_and(|e| e.to_string().contains(part))
}

const TOWNS: (&str, &str) = ("towns.ron", r#"[(id: "york"), (id: "bath")]"#);

#[test]
fn rows_that_name_each_other_resolve() {
    let goods = r#"[
        (id: "bread", made_from: ["flour", "bread"], sold_in: Some("bath")),
        (id: "flour"),
    ]"#;
    let towns = r#"[
        (id: "york", gate: To("bath")),
        (id: "bath", stock: {"flour": 2}, gate: Toll(pays: "bread", at: (1, "york"))),
    ]"#;
    let set = loaded(&[("goods.ron", goods), ("towns.ron", towns)]);
    let good = |index| set.get(RowId::<Good>::new(index));
    let town = |index| set.get(RowId::<Town>::new(index));
    let (Some(bread), Some(york), Some(bath)) = (good(0), town(0), town(1)) else {
        panic!("a row is missing: {set:?}");
    };
    let made: Vec<_> = bread.made_from.iter().map(RowRef::row).collect();
    assert_eq!(made, [Some(RowId::new(1)), Some(RowId::new(0))]);
    let sold = bread.sold_in.as_ref().and_then(RowRef::row);
    assert_eq!(sold, Some(RowId::new(1)));
    let Gate::To(to) = &york.gate else {
        panic!("{york:?}");
    };
    assert_eq!(to.row(), Some(RowId::new(1)));
    let stock: Vec<_> = bath.stock.keys().map(RowRef::row).collect();
    assert_eq!(stock, [Some(RowId::new(1))]);
    let Gate::Toll { pays, at } = &bath.gate else {
        panic!("{bath:?}");
    };
    assert_eq!(pays.row(), Some(RowId::new(0)));
    assert_eq!(at.1.row(), Some(RowId::new(0)));
}

#[test]
fn a_row_past_the_tables_end_or_of_no_table_is_none() {
    let set = loaded(&[TOWNS]);
    assert_eq!(set.get(RowId::<Town>::new(1)).map(Row::id), Some("bath"));
    assert_eq!(set.get(RowId::<Town>::new(2)), None);
    assert_eq!(set.get(RowId::<Town>::new(u32::MAX)), None);
    assert_eq!(set.get(RowId::<Good>::new(0)), None);
    assert!(set.table::<Good>().is_none());
}

#[test]
fn every_wrong_reference_of_a_load_is_reported_where_it_is_written() {
    let goods = r#"[
    (id: "bread", name: "wheat", made_from: ["wheat", "bread", "wheat"]),
    (
        id: "cake", // é
        /* é */ sold_in: Some("rome"),
    ),
]"#;
    let towns = r#"[
    (id: "york", stock: {"rye": 1}, gate: To("oz")),
    (id: "bath", gate: Toll(pays: "gold", at: (1, "nowhere"))),
]"#;
    assert_eq!(
        errors(&[("goods.ron", goods), ("towns.ron", towns)]),
        [
            "base/goods.ron:2:46: no good \"wheat\"",
            "base/goods.ron:2:64: no good \"wheat\"",
            "base/goods.ron:5:31: no town \"rome\"",
            "base/towns.ron:2:26: no good \"rye\"",
            "base/towns.ron:2:46: no town \"oz\"",
            "base/towns.ron:3:35: no good \"gold\"",
            "base/towns.ron:3:51: no town \"nowhere\"",
        ]
    );
}

#[test]
fn a_wrong_reference_in_json_is_at_its_line_and_column() {
    let json = r#"[
  {"id": "bread"},
  {"id": "cake", "name": "egg",
   "made_from": ["bread", "egg"]}
]"#;
    assert_eq!(
        errors(&[("goods.json", json)]),
        ["base/goods.json:4:27: no good \"egg\""]
    );
}

#[test]
fn a_wrong_cell_names_its_column_at_its_row() {
    let csv = "id,good,from\r\nfirst,bread,rome\r\n\r\nsecond,rye,\r\n";
    let goods = ("goods.ron", r#"[(id: "bread")]"#);
    assert_eq!(
        errors(&[goods, TOWNS, ("trades.csv", csv)]),
        [
            "base/trades.csv:2: column `from`: no town \"rome\"",
            "base/trades.csv:4: column `good`: no good \"rye\"",
        ]
    );
}

#[test]
fn a_wrong_cell_is_never_looked_for_as_ron() {
    // A CSV text that is a list of RON's too, whose first item is the id.
    let csv = "[\"oz\",id,good,from,\n1,a,rye,oz,]";
    let goods = ("goods.ron", r#"[(id: "rye")]"#);
    assert!(crate::ron_text::parse(csv).is_ok());
    assert_eq!(
        errors(&[goods, TOWNS, ("trades.csv", csv)]),
        ["base/trades.csv:2: column `from`: no town \"oz\""]
    );
}

#[test]
fn a_reference_the_text_doesnt_tell_apart_is_reported_at_its_row() {
    // One wrong id of two kinds, written in another order than declared; one
    // that is a town, and no good; and one kind twice, told apart by none.
    let towns = r#"[
    (id: "york", gate: Toll(at: (1, "lost"), pays: "lost")),
    (id: "bath", gate: Toll(at: (1, "york"), pays: "york")),
    (id: "deal", stock: {"lost": 1, "rye": 2}, gate: To("lost")),
]"#;
    let goods = ("goods.ron", r#"[(id: "rye", made_from: ["oat", "oat"])]"#);
    assert_eq!(
        errors(&[goods, ("towns.ron", towns)]),
        [
            "base/goods.ron:1:26: no good \"oat\"",
            "base/goods.ron:1:33: no good \"oat\"",
            "base/towns.ron:2: no good \"lost\"",
            "base/towns.ron:2: no town \"lost\"",
            "base/towns.ron:3: no good \"york\"",
            "base/towns.ron:4:26: no good \"lost\"",
            "base/towns.ron:4:57: no town \"lost\"",
        ]
    );
}

#[test]
fn a_file_given_twice_has_its_places_twice() {
    let goods = r#"[(id: "a"), (id: "b", made_from: ["x", "y"])]"#;
    let (formats, bundle) = (formats(), bundle(&[("goods.ron", goods)]));
    let load = TableSet::load(&formats, &bundle)
        .file::<Good>("goods")
        .file::<Good>("goods");
    let errors = load.finish().err().unwrap_or_default();
    let columns: Vec<_> = errors.iter().filter_map(|e| e.column).collect();
    assert_eq!(columns, [35, 40, 35, 40]);
}

/// Many wrong references on one line, in many rows and in one: a search that
/// goes through the line or the row again for each can't finish.
#[test]
fn many_wrong_references_on_one_line_are_each_placed() {
    const MANY: usize = 20_000;
    let rows = (0..MANY).map(|at| format!(r#"(id:"{at}",made_from:["é{at}"])"#));
    let ids: Vec<_> = (0..MANY).map(|at| format!("\"all{at}\"")).collect();
    let last = format!(r#"(id:"all",made_from:[{}])"#, ids.join(","));
    let rows: Vec<_> = rows.chain([last]).collect();
    let text = format!("[{}]", rows.join(","));
    let (formats, bundle) = (formats(), bundle(&[("goods.ron", &text)]));
    let load = TableSet::load(&formats, &bundle).file::<Good>("goods");
    let errors = load.finish().err().unwrap_or_default();
    assert_eq!(errors.len(), 2 * MANY);
    let column = |literal: &str| {
        let before = text.split(literal).next().unwrap_or_default();
        u32::try_from(before.chars().count() + 1).ok()
    };
    assert_eq!(errors[MANY - 1].column, column("\"é19999\""));
    assert_eq!(errors[2 * MANY - 1].column, column("\"all19999\""));
}

#[test]
fn an_id_written_with_escapes_is_reported_at_its_row_at_least() {
    // JSON's own escape, which the search in the text doesn't read.
    let json = "[\n  {\"id\": \"cake\", \"made_from\": [\"\\u0065gg\"]}\n]";
    assert_eq!(
        errors(&[("goods.json", json)]),
        ["base/goods.json:2: no good \"egg\""]
    );
    let raw = r##"[(id: "cake", made_from: [r#"egg"#])]"##;
    assert_eq!(
        errors(&[("goods.ron", raw)]),
        ["base/goods.ron:1:27: no good \"egg\""]
    );
}

/// A row with a flattened part, which writes itself as a map.
#[derive(Debug, Serialize, Deserialize)]
struct Flat {
    id: String,
    note: String,
    #[serde(flatten)]
    rest: Rest,
}

#[derive(Debug, Serialize, Deserialize)]
struct Rest {
    made_from: RowRef<Flat>,
    bag: BTreeMap<String, RowRef<Flat>>,
    next: RowRef<Flat>,
}

rows! { Flat: "flat row", }

#[test]
fn a_flattened_fields_reference_is_found_by_its_own_name() {
    let json = r#"[{"id": "a", "note": "x",
"next": "y",
"made_from": "x",
"bag": {"next": "x", "y": "a"}}]"#;
    let bundle = bundle(&[("flat.json", json)]);
    let mut formats = Formats::new();
    assert_eq!(formats.register(Json::<Table<Flat>>::new()), Ok(()));
    let load = TableSet::load(&formats, &bundle).file::<Flat>("flat");
    let errors = load.finish().err().unwrap_or_default();
    let shown: Vec<_> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            "base/flat.json:3:14: no flat row \"x\"",
            "base/flat.json:4:17: no flat row \"x\"",
            "base/flat.json:2:9: no flat row \"y\"",
        ]
    );
}

#[test]
fn ids_that_are_empty_or_written_twice_are_reported_with_the_wrong_references() {
    let one = r#"[
(id: "rye", good: "rye", from: None),
(id: "oat", good: "rye", from: None),
]"#;
    let two = "id,good,from\noat,oat,\nrye,rye,oz\nrye,rye,\n,rye,\n";
    let bundle = bundle(&[
        ("trades/1.ron", one),
        ("trades/2.csv", two),
        ("goods.ron", r#"[(id: "rye"), (id: "oat")]"#),
        TOWNS,
    ]);
    let formats = formats();
    let load = TableSet::load(&formats, &bundle)
        .folder::<Trade>("trades")
        .file::<Good>("goods")
        .file::<Town>("towns");
    let errors = load.finish().err().unwrap_or_default();
    let shown: Vec<_> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            "base/trades/2.csv:2: the trade id \"oat\" is written twice, here and at base/trades/1.ron:3: keep one",
            "base/trades/2.csv:3: the trade id \"rye\" is written twice, here and at base/trades/1.ron:2: keep one",
            "base/trades/2.csv:4: the trade id \"rye\" is written twice, here and at base/trades/1.ron:2: keep one",
            "base/trades/2.csv:5: a row (trade) has an empty id",
            "base/trades/2.csv:3: column `from`: no town \"oz\"",
        ]
    );
    let found: Vec<_> = errors.iter().filter_map(|e| e.code).collect();
    let (twice, unknown) = (codes::DUPLICATE, codes::UNKNOWN_NAME);
    assert_eq!(found, [twice, twice, twice, unknown, unknown]);
}

#[test]
fn a_reference_to_a_file_that_didnt_read_is_not_reported() {
    let trades = r#"[
(id: "a", good: "rye", from: Some("oz")),
(id: "b", good: "oat", from: None),
]"#;
    // One file of goods is broken, the other read: "oat" is found, and
    // "rye" may be in the broken one.
    let shown = errors(&[
        ("goods.ron", r#"[(id: "oat")]"#),
        ("goods2.ron", "[(id: )]"),
        TOWNS,
        ("trades.ron", trades),
    ]);
    assert_eq!(shown.len(), 2, "{shown:#?}");
    assert!(shown[0].starts_with("base/goods2.ron:1:"), "{shown:#?}");
    assert_eq!(shown[1], "base/trades.ron:2:35: no town \"oz\"");
}

#[test]
fn a_reference_to_a_table_that_isnt_loaded_says_so() {
    let trades = r#"[(id: "a", good: "rye", from: None)]"#;
    assert_eq!(
        errors(&[("trades.ron", trades)]),
        ["base/trades.ron:1:18: \"rye\" names a row of a table that isn't loaded (good)"]
    );
}

#[test]
fn a_missing_file_and_an_empty_folder_are_errors() {
    let (formats, bundle) = (formats(), bundle(&[TOWNS]));
    let load = TableSet::load(&formats, &bundle)
        .file::<Good>("goods")
        .folder::<Trade>("trades");
    let errors = load.finish().err().unwrap_or_default();
    assert_eq!(errors.len(), 2, "{errors:#?}");
    assert_eq!(errors[0].file, "base/goods");
    assert_eq!(
        errors[1].to_string(),
        "base/trades: the folder has no file of rows (trade)"
    );
    assert!(errors.iter().all(|e| e.code == Some(codes::MISSING_FILE)));
}

#[test]
fn a_folder_is_read_in_the_order_of_its_paths_without_the_folders_below() {
    let files = [
        ("goods/b.ron", r#"[(id: "b")]"#),
        ("goods/a.json", r#"[{"id": "a1"}, {"id": "a2"}]"#),
        ("goods/notes.txt", "none of it"),
        ("goods/old/c.ron", r#"[(id: "c")]"#),
    ];
    let (formats, bundle) = (formats(), bundle(&files));
    let set = TableSet::load(&formats, &bundle)
        .folder::<Good>("goods")
        .finish()
        .unwrap_or_else(|e| panic!("{e:#?}"));
    let table = table::<Good>(&set);
    let ids: Vec<_> = table
        .iter()
        .map(|(id, row)| (id.index(), row.id()))
        .collect();
    assert_eq!(ids, [(0, "a1"), (1, "a2"), (2, "b")]);
    assert_eq!((table.len(), table.is_empty()), (3, false));
    assert!(Table::<Good>::from(Vec::new()).is_empty());
}

fn table<T: Row>(set: &TableSet) -> &Table<T> {
    set.table().unwrap_or_else(|| panic!("no table"))
}

/// Where each row of the table of kind `T` is.
fn places<T: Row>(set: &TableSet) -> Vec<String> {
    let table = table::<T>(set);
    let places = table.iter().filter_map(|(id, _)| table.place(id));
    places.map(|place| place.to_string()).collect()
}

#[test]
fn a_check_after_the_load_reads_each_rows_place() {
    let set = loaded(&[
        ("goods.ron", "[\n(id: \"a\"),\n(id: \"b\")]"),
        ("goods.json", "[\n\n{\"id\": \"c\"}]"),
        TOWNS,
        ("trades.csv", "id,good,from\n\"x\",a,\ny,\"b\",\n"),
    ]);
    assert_eq!(
        places::<Good>(&set),
        ["base/goods.ron:2", "base/goods.ron:3", "base/goods.json:3"]
    );
    assert_eq!(
        places::<Trade>(&set),
        ["base/trades.csv:2", "base/trades.csv:3"]
    );
    let table = table::<Good>(&set);
    assert_eq!(table.place(RowId::new(3)), None);
    let error = table
        .place(RowId::new(2))
        .map(|place| place.error("nothing makes it").to_string());
    assert_eq!(
        error.as_deref(),
        Some("base/goods.json:3: nothing makes it")
    );
}

fn trade(id: &str) -> Trade {
    Trade {
        id: id.to_owned(),
        good: RowRef::new("rye"),
        from: None,
    }
}

#[test]
fn a_table_no_set_loaded_finds_its_rows_and_has_no_places() {
    let table = Table::from(vec![trade("b"), trade("a"), trade("b")]);
    assert_eq!(table.find("a"), Some(RowId::new(1)));
    assert_eq!(table.find("b"), Some(RowId::new(0)));
    assert_eq!((table.find("c"), table.find("")), (None, None));
    assert_eq!(table.place(RowId::new(0)), None);
    let copy = table.clone();
    assert_eq!(copy, table);
    assert_eq!(copy.find("a"), table.find("a"));
    assert_ne!(table, Table::from(vec![trade("b")]));
    let unread = table.get(RowId::new(0)).map(|row| row.good.row());
    assert_eq!(unread, Some(None));
    assert_eq!(
        format!("{:?}", Table::from(vec![trade("b")])),
        r#"Table([Trade { id: "b", good: RowRef("rye"), from: None }])"#
    );
}

#[test]
fn ids_of_one_hash_are_told_apart() {
    let ids = ["stop-003aaaxaaax", "stop-000aaaaaaaa"];
    assert_eq!(hash_of(ids[0]), hash_of(ids[1]));
    assert_ne!(hash_of(ids[0]), hash_of("stop-003"));
    let table = Table::from(ids.map(trade).to_vec());
    assert_eq!(
        ids.map(|id| table.find(id)),
        [0, 1].map(RowId::new).map(Some)
    );
}

#[test]
fn each_of_a_tables_files_places_its_own_rows() {
    let two = "[\n(id: \"c\", made_from: [\"x\"]),\n(id: \"d\", made_from: [\"a\", \"y\"])]";
    assert_eq!(
        errors(&[
            ("goods.ron", r#"[(id: "a", made_from: ["x"])]"#),
            ("goods2.ron", two),
        ]),
        [
            "base/goods.ron:1:24: no good \"x\"",
            "base/goods2.ron:2:23: no good \"x\"",
            "base/goods2.ron:3:28: no good \"y\"",
        ]
    );
    let set = loaded(&[("goods.ron", "[]"), TOWNS]);
    assert_eq!(
        format!("{set:?}"),
        r#"TableSet(Tables([["goods.ron"], ["towns.ron"]]))"#
    );
}

/// What a save of the game's holds.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Save {
    bag: Vec<RowId<Good>>,
    at: Option<RowId<Town>>,
}

#[test]
fn a_save_reads_the_same_rows_after_the_tables_change() {
    let before = loaded(&[("goods.ron", r#"[(id: "a"), (id: "b")]"#), TOWNS]);
    let save = Save {
        bag: vec![RowId::new(1), RowId::new(0), RowId::new(1)],
        at: Some(RowId::new(0)),
    };
    let ron = with_names(&before, || ::ron::to_string(&save)).unwrap_or_default();
    assert_eq!(ron, r#"(bag:["b","a","b"],at:Some("york"))"#);
    let json = with_names(&before, || serde_json::to_string(&save)).unwrap_or_default();
    assert_eq!(json, r#"{"bag":["b","a","b"],"at":"york"}"#);

    let after = loaded(&[
        ("goods.ron", r#"[(id: "b"), (id: "new"), (id: "a")]"#),
        ("towns.ron", r#"[(id: "bath"), (id: "york")]"#),
    ]);
    let moved = Save {
        bag: vec![RowId::new(0), RowId::new(2), RowId::new(0)],
        at: Some(RowId::new(1)),
    };
    assert_eq!(with_names(&after, || ::ron::from_str(&ron)), Ok(moved));
    // A row removed since: the save fails, naming its id.
    let without = loaded(&[("goods.ron", r#"[(id: "b")]"#), TOWNS]);
    let read = with_names(&without, || serde_json::from_str::<Save>(&json));
    assert!(fails_with(read, "no good \"a\""));
}

#[test]
fn a_row_id_is_text_only_among_its_tables_names() {
    let id = RowId::<Good>::new(7);
    assert!(fails_with(::ron::to_string(&id), NO_NAMES));
    let read = serde_json::from_str::<RowId<Good>>("\"a\"");
    assert!(fails_with(read, NO_NAMES));
    let set = loaded(&[("goods.ron", r#"[(id: "a")]"#)]);
    let past = with_names(&set, || ::ron::to_string(&id));
    assert!(fails_with(past, "no good number 7"));
    let number = with_names(&set, || serde_json::from_str::<RowId<Good>>("3"));
    assert!(fails_with(number, "the id of a row (good)"));
    // A nested set's names count, and the outer one's do again after it.
    let other = loaded(&[("goods.ron", r#"[(id: "z")]"#)]);
    let first = || ::ron::to_string(&RowId::<Good>::new(0)).unwrap_or_default();
    let said = with_names(&set, || [first(), with_names(&other, first), first()]);
    assert_eq!(said, ["\"a\"", "\"z\"", "\"a\""]);
    assert_eq!(first(), "");
}

#[test]
fn a_row_id_is_its_number_in_a_binary_form_with_no_names() {
    let id = RowId::<Good>::new(300);
    let bytes = postcard::to_allocvec(&id).unwrap_or_default();
    assert_eq!(Ok(bytes.clone()), postcard::to_allocvec(&300_u32));
    assert_eq!(postcard::from_bytes(&bytes), Ok(id));
}

#[test]
fn a_row_ids_and_a_references_own_traits_ask_nothing_of_the_row() {
    let hasher = std::hash::RandomState::new();
    let (one, two) = (RowId::<Trade>::new(1), RowId::<Trade>::new(2));
    assert!(one < two && one != two);
    assert_eq!(
        hasher.hash_one(one),
        hasher.hash_one(RowId::<Trade>::new(1))
    );
    assert_ne!(hasher.hash_one(one), hasher.hash_one(two));
    assert_eq!(format!("{one:?}"), "RowId(1)");

    let set = loaded(&[("goods.ron", r#"[(id: "a", made_from: ["a"])]"#)]);
    let made_from = set.get(RowId::<Good>::new(0)).map(|row| &row.made_from);
    let [a] = made_from.cloned().unwrap_or_default().try_into().unwrap();
    // The copy keeps its row; equal and hashed alike without it.
    assert_eq!(a.row(), Some(RowId::new(0)));
    let (fresh, b) = (RowRef::<Good>::new("a"), RowRef::<Good>::new("b"));
    assert_eq!((fresh.id(), fresh.row()), ("a", None));
    assert_eq!(a, fresh);
    assert_eq!(hasher.hash_one(&a), hasher.hash_one(&fresh));
    assert_ne!(hasher.hash_one(&a), hasher.hash_one(&b));
    assert!(a < b && a != b);
    assert_eq!(::ron::to_string(&a).as_deref(), Ok("\"a\""));
}

/// A row with a reference in a type around it, and with a number of its own.
#[derive(Debug, Serialize, Deserialize)]
struct Link {
    id: String,
    to: Way,
    #[serde(skip_deserializing, default = "first_link")]
    best: RowId<Self>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Way(RowRef<Link>);

rows! { Link: "link", }

fn first_link() -> RowId<Link> {
    RowId::new(0)
}

#[test]
fn a_reference_in_a_type_around_it_is_found_beside_a_number_that_needs_no_name() {
    let mut formats = Formats::new();
    assert_eq!(formats.register(Ron::<Table<Link>>::new()), Ok(()));
    let load = |text: &str| {
        let bundle = bundle(&[("links.ron", text)]);
        let load = TableSet::load(&formats, &bundle).file::<Link>("links");
        load.finish()
            .map(|set| {
                table::<Link>(&set)
                    .iter()
                    .map(|(_, row)| row.to.0.row())
                    .collect::<Vec<_>>()
            })
            .map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
    assert_eq!(
        load(r#"[(id: "a", to: ("a"))]"#),
        Ok(vec![Some(RowId::new(0))])
    );
    assert_eq!(
        load(r#"[(id: "a", to: ("b"))]"#),
        Err(vec!["base/links.ron:1:17: no link \"b\"".to_owned()])
    );
}

/// A row that writes a copy of its reference.
#[derive(Debug, Serialize, Deserialize)]
struct Copied {
    id: String,
    #[serde(serialize_with = "copy_of")]
    to: RowRef<Self>,
}

rows! { Copied: "copied row", }

fn copy_of<S: Serializer>(to: &RowRef<Copied>, serializer: S) -> Result<S::Ok, S::Error> {
    to.clone().serialize(serializer)
}

#[test]
fn a_row_that_writes_a_copy_of_its_reference_is_an_error() {
    let bundle = bundle(&[("copied.ron", "[\n(id: \"a\", to: \"a\")]")]);
    let mut formats = Formats::new();
    assert_eq!(formats.register(Ron::<Table<Copied>>::new()), Ok(()));
    let load = TableSet::load(&formats, &bundle).file::<Copied>("copied");
    let errors = load.finish().err().unwrap_or_default();
    let shown: Vec<_> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            "base/copied.ron:2: the references of a row (copied row) can't be read, as its `Serialize` fails: it writes a copy of the reference to \"a\", so the row's own finds no row: write the reference itself"
        ]
    );
}

/// A row whose `Serialize` refuses.
#[derive(Debug, Deserialize)]
struct Shy {
    id: String,
}

rows! { Shy: "shy row", }

impl Serialize for Shy {
    fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(S::Error::custom("not today"))
    }
}

#[test]
fn a_row_that_refuses_to_be_written_is_an_error_at_its_place() {
    let bundle = bundle(&[("shy.ron", "[\n(id: \"a\")]")]);
    let mut formats = Formats::new();
    assert_eq!(formats.register(Ron::<Table<Shy>>::new()), Ok(()));
    let load = TableSet::load(&formats, &bundle).file::<Shy>("shy");
    let shown = load.finish().map_err(|e| e[0].to_string());
    assert_eq!(
        shown.err().as_deref(),
        Some(
            "base/shy.ron:2: the references of a row (shy row) can't be read, as its `Serialize` fails: not today"
        )
    );
}

proptest! {
    /// Each row's id gives its number, and its number the id.
    #[test]
    fn ids_and_numbers_match_one_to_one(ids in prop::collection::hash_set(".{1,6}", 0..40)) {
        let table = Table::from(ids.iter().map(|id| trade(id)).collect::<Vec<_>>());
        prop_assert_eq!(table.len(), ids.len());
        for (at, id) in (0..).zip(&ids) {
            prop_assert_eq!(table.find(id), Some(RowId::new(at)));
            prop_assert_eq!(table.get(RowId::new(at)).map(Row::id), Some(&**id));
        }
        prop_assert_eq!(table.find(""), None);
    }
}
