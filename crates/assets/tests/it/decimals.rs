//! Decimals in a game's data (ticket 3847): `Dec`, a unit of the game's own
//! and a `Fixed` field, read from RON, JSON and CSV cells, written back to
//! the same bytes, baked into a pack and hashed, and every refusal at its
//! file and line.

use std::fmt::Write as _;

use proptest::prelude::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use shuyi_assets::csv::Csv;
use shuyi_assets::format::Formats;
use shuyi_assets::pack::{Bake, Pack};
use shuyi_assets::ron::{Ron, parse_ron_templated};
use shuyi_assets::ron_template::Lists;
use shuyi_assets::table::{Row, Table, TableSet};
use shuyi_assets::{Bundle, ContentError, Layer};
use shuyi_core::{Dec, DecError, Fx, Scaled, dec, state_hash};

/// A game's own unit: a percent, written `62%`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Percent(i64);

impl Scaled for Percent {
    const DIGITS: u32 = 0;
    const MIN_RAW: i64 = 0;
    const MAX_RAW: i64 = 100;

    fn from_raw(raw: i64) -> Self {
        Percent(raw)
    }

    fn raw(self) -> i64 {
        self.0
    }

    fn parse_text(text: &str) -> Result<Self, DecError> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(DecError::Expected {
                text: text.into(),
                expected: "a percent, such as `62%`",
            });
        };
        dec::read(number, Self::DIGITS, Self::MIN_RAW..=Self::MAX_RAW).map(Percent)
    }

    fn to_text(self) -> String {
        format!("{}%", self.0)
    }
}

impl Serialize for Percent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        dec::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Percent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        dec::deserialize(deserializer)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Offer {
    id: String,
    price: Dec<2>,
    drop: Percent,
    #[serde(with = "shuyi_core::fx::decimal")]
    speed: Fx,
    limit: Option<Dec<2>>,
}

impl Row for Offer {
    const NAME: &str = "offer";

    fn id(&self) -> &str {
        &self.id
    }
}

const RON: &str = include_str!("../fixtures/decimals/prices.ron");
const JSON: &str = include_str!("../fixtures/decimals/prices.json");
const CSV: &str = include_str!("../fixtures/decimals/prices.csv");

/// The three golden rows, as their raw integers.
fn golden() -> Vec<Offer> {
    let row = |id: &str, price, drop, speed, limit: Option<i64>| Offer {
        id: id.into(),
        price: Dec::from_raw(price),
        drop: Percent(drop),
        speed: Fx::from_raw(speed),
        limit: limit.map(Dec::from_raw),
    };
    vec![
        row("nail", 2345, 62, 384, Some(-1)),
        row("rope", 500, 0, -1, None),
        row("gold", i64::MAX, 100, i32::MAX, Some(i64::MIN)),
    ]
}

#[test]
fn the_golden_ron_reads_and_writes_byte_for_byte() {
    let rows: Vec<Offer> = ron::from_str(RON).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rows, golden());
    let mut written = String::from("[\n");
    for row in &rows {
        let config = shuyi_assets::ron::pretty_config()
            .compact_structs(true)
            .separator(" ".to_owned());
        let text =
            shuyi_assets::ron::to_string_pretty(row, config).unwrap_or_else(|e| panic!("{e}"));
        writeln!(written, "    {text},").unwrap_or_else(|e| panic!("{e}"));
    }
    written.push_str("]\n");
    assert_eq!(written, RON);
}

#[test]
fn the_golden_json_reads_and_writes_byte_for_byte() {
    let rows: Vec<Offer> = serde_json::from_str(JSON).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rows, golden());
    let written = serde_json::to_string(&rows).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(format!("{written}\n"), JSON);
}

#[test]
fn the_golden_csv_reads_and_writes_byte_for_byte() {
    let rows = load::<Offer>(Csv::<Table<Offer>, Offer>::new(), "prices.csv", CSV)
        .unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(rows, golden());
    let mut writer = csv::Writer::from_writer(Vec::new());
    for row in &rows {
        writer.serialize(row).unwrap_or_else(|e| panic!("{e}"));
    }
    let written = writer.into_inner().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(String::from_utf8_lossy(&written), CSV);
}

/// The rows of `text`, the file `file`, read by `format` as a game's table.
fn load<R: Row + Clone + serde::de::DeserializeOwned>(
    format: impl shuyi_assets::format::Format<Asset = Table<R>> + 'static,
    file: &str,
    text: &str,
) -> Result<Vec<R>, Vec<ContentError>> {
    let mut formats = Formats::standard();
    formats.register(format).unwrap_or_else(|e| panic!("{e}"));
    let name = file.to_owned().leak();
    let files = vec![(&*name, text.to_owned().leak().as_bytes())];
    let bundle = Bundle::new(vec![Layer::table("base", files.leak())]);
    let id = name.split('.').next().unwrap_or(name);
    let set = TableSet::load(&formats, &bundle).file::<R>(id).finish()?;
    let table = set.table::<R>().unwrap_or_else(|| panic!("no table"));
    Ok(table.iter().map(|(_, row)| row.clone()).collect())
}

/// What a table of one row of `fields` tells, in RON with the fields on
/// line 3 and nothing after the last on its line.
fn told_ron(price: &str, drop: &str) -> Vec<String> {
    let text =
        format!("[\n    (id: \"a\",\n     speed: 0, limit: None, {drop}, {price}\n    ),\n]\n");
    shown(load::<Offer>(Ron::<Table<Offer>>::new(), "p.ron", &text))
}

fn shown(rows: Result<Vec<Offer>, Vec<ContentError>>) -> Vec<String> {
    rows.err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_refused_number_in_ron_is_told_at_its_line() {
    let told = told_ron("price: 23.456", "drop: \"1%\"");
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("base/p.ron:3:"), "{told:?}");
    assert!(
        told[0].ends_with("`23.456` has too many places after the point: at most 2 fit"),
        "{told:?}"
    );
    for (drop, why) in [
        ("drop: \"62\"", "can't read `62`: write a percent"),
        ("drop: 62", "can't read `62`: write a percent"),
        ("drop: \"620%\"", "`620` is out of range: 0 to 100 fit"),
    ] {
        // Last, with no comma: the closing bracket is on the next line.
        let told = told_ron("price: 1", drop);
        let told_last = shown(load::<Offer>(
            Ron::<Table<Offer>>::new(),
            "p.ron",
            &format!(
                "[\n    (id: \"a\", price: 1, speed: 0, limit: None,\n     {drop} // off\n    ),\n]\n"
            ),
        ));
        for (line, told) in [(3, told), (3, told_last)] {
            assert_eq!(told.len(), 1, "{drop}: {told:?}");
            assert!(
                told[0].starts_with(&format!("base/p.ron:{line}:")),
                "{drop}: {told:?}"
            );
            assert!(told[0].contains(why), "{drop}: {told:?}");
        }
    }
}

#[test]
fn a_refused_number_is_told_at_its_line_past_comments_after_it() {
    // Text before the value that holds comment marks, and comments after it
    // on lines of their own.
    let text = "[\n    (id: \"a // /* é\", speed: 0, limit: None, drop: \"1%\",\n     price: 23.456\n    // per box\n    /* and\n       more */\n    ),\n]\n";
    let told = shown(load::<Offer>(Ron::<Table<Offer>>::new(), "p.ron", text));
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("base/p.ron:3:19:"), "{told:?}");
}

#[test]
fn a_refused_number_in_a_row_written_over_a_list_is_told_at_the_rows_line() {
    // In a copy, and in a row after the copies: both where the author wrote.
    for (text, line) in [
        ("[\n    Over([\"a\", \"b\"], 1.234),\n    // why\n]", 2),
        (
            "[\n    Over([\"a\", \"b\"], 1.23),\n    1.234,\n\n    // why\n]",
            3,
        ),
    ] {
        let told = parse_ron_templated::<Vec<Dec<2>>>("p.ron", text, &Lists::new())
            .expect_err("a third decimal place");
        assert_eq!(told[0].line, Some(line), "{told:?}");
    }
}

#[test]
fn a_refused_number_in_a_cell_is_told_at_its_line_and_column() {
    for (cells, column, why) in [
        ("23.456,1%,0", "price", "at most 2 fit"),
        ("1,62,0", "drop", "write a percent"),
        ("1,620%,0", "drop", "0 to 100 fit"),
        ("1,1%,0.45", "speed", "isn't exact in 8 fraction bits"),
        ("x,1%,0", "price", "`x` isn't a number"),
    ] {
        let text = format!("id,price,drop,speed,limit\na,1,1%,0,\nb,{cells},\n");
        let told = shown(load::<Offer>(
            Csv::<Table<Offer>, Offer>::new(),
            "p.csv",
            &text,
        ));
        assert_eq!(told.len(), 1, "{cells}: {told:?}");
        let start = format!("base/p.csv:3: column `{column}`: decimal: ");
        assert!(told[0].starts_with(&start), "{cells}: {told:?}");
        assert!(told[0].contains(why), "{cells}: {told:?}");
    }
}

#[test]
fn a_bare_decimal_in_json_says_to_quote_it() {
    let row = r#"{"id":"a","price":23.45,"drop":"1%","speed":"0","limit":null}"#;
    let message = serde_json::from_str::<Offer>(row).map_err(|e| e.to_string());
    assert!(
        message
            .as_ref()
            .is_err_and(|m| m.contains("quote it") && m.contains("line 1")),
        "{message:?}"
    );
}

/// `shuyi-core` spells the name `ron` gives its raw value (ADR-0300 §2);
/// an update of `ron` that changes it fails here.
#[test]
fn ron_still_knows_the_raw_value_name() {
    let read: Result<Dec<2>, _> = ron::from_str("23.45");
    assert_eq!(read.ok(), Some(Dec::from_raw(2345)));
    let written = ron::to_string(&Dec::<2>::from_raw(2345));
    assert_eq!(written.ok().as_deref(), Some("23.45"));
}

#[test]
fn a_table_of_decimals_bakes_and_reads_the_same() {
    static FILES: &[(&str, &[u8])] = &[("prices.ron", RON.as_bytes())];
    let source = Bundle::new(vec![Layer::table("base", FILES)]);
    let mut formats = Formats::standard();
    formats
        .register(Ron::<Table<Offer>>::new())
        .unwrap_or_else(|e| panic!("{e}"));
    let bake = Bake::new("decimals 1").asset::<Table<Offer>>("prices");
    bake.register(&mut formats)
        .unwrap_or_else(|e| panic!("{e}"));
    let baked = bake
        .bake(&formats, &source, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pack = Pack::open(&baked.bytes, "decimals 1").unwrap_or_else(|e| panic!("{e}"));
    let packed = Bundle::new(vec![pack.into_owned().into_layer("pack")]);
    assert_eq!(bake.check(&formats, &source, &packed), []);
}

#[test]
fn a_decimal_hashes_as_its_raw_integer() {
    let hash = |raw: i64| {
        (
            state_hash(&Dec::<2>::from_raw(raw)).ok(),
            state_hash(&raw).ok(),
        )
    };
    for raw in [0, 2345, -1, i64::MIN, i64::MAX] {
        let (decimal, integer) = hash(raw);
        assert!(decimal.is_some() && decimal == integer, "{raw}");
    }
}

#[test]
fn a_binary_form_refuses_a_raw_value_the_unit_cannot_hold() {
    let bytes = postcard::to_allocvec(&101_i64).unwrap_or_default();
    assert!(postcard::from_bytes::<Percent>(&bytes).is_err());
    let bytes = postcard::to_allocvec(&Percent(100)).unwrap_or_default();
    assert_eq!(
        postcard::from_bytes::<Percent>(&bytes).ok(),
        Some(Percent(100))
    );
}

proptest! {
    #[test]
    fn any_value_round_trips_through_postcard(raw in any::<i64>(), speed in any::<i32>()) {
        let row = Offer {
            id: "a".into(),
            price: Dec::from_raw(raw),
            drop: Percent(50),
            speed: Fx::from_raw(speed),
            limit: Some(Dec::from_raw(raw)),
        };
        let bytes = postcard::to_allocvec(&row).unwrap_or_default();
        prop_assert_eq!(postcard::from_bytes::<Offer>(&bytes).ok(), Some(row));
    }
}
