use proptest::prelude::*;
use serde::Deserialize;

use super::*;
use crate::format::{Format, TEXT_MAX_BYTES};

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Enemy {
    name: String,
    hp: u32,
    boss: bool,
    drop: Option<String>,
    kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Kind {
    Slime,
    Bat,
}

#[derive(Debug, PartialEq)]
struct Enemies(Vec<Enemy>);

impl AssetKind for Enemies {
    const NAME: &str = "enemies";
}

impl From<Vec<Enemy>> for Enemies {
    fn from(rows: Vec<Enemy>) -> Self {
        Self(rows)
    }
}

const ENEMIES: &str = "name, hp, boss, drop, kind
slime, 3, false, , Slime
bat, 5, true, wing, Bat
";

fn decode(format: &Csv<Enemies, Enemy>, text: &[u8]) -> Result<Enemies, Vec<ContentError>> {
    format.decode(&AssetPath::new("data/enemies.csv"), text, &DecodeCx::new())
}

fn read(text: &str) -> Result<Enemies, Vec<ContentError>> {
    decode(&Csv::new(), text.as_bytes())
}

/// The errors of `text`.
fn errors(text: &str) -> Vec<ContentError> {
    match read(text) {
        Err(errors) => errors,
        Ok(read) => panic!("an error expected: {read:?}"),
    }
}

/// The one error of `text`.
fn one_error(text: &str) -> ContentError {
    match <[ContentError; 1]>::try_from(errors(text)) {
        Ok([e]) => e,
        Err(errors) => panic!("one error expected: {errors:?}"),
    }
}

fn table() -> Enemies {
    Enemies(vec![
        Enemy {
            name: "slime".into(),
            hp: 3,
            boss: false,
            drop: None,
            kind: Kind::Slime,
        },
        Enemy {
            name: "bat".into(),
            hp: 5,
            boss: true,
            drop: Some("wing".into()),
            kind: Kind::Bat,
        },
    ])
}

#[test]
fn reads_a_table_by_its_header() {
    assert_eq!(read(ENEMIES), Ok(table()));
    // The columns in any order, and quoted cells.
    let shuffled = "kind,drop,boss,hp,name\nSlime,,false,3,slime\nBat,\"wing\",true,5,\"bat\"\n";
    assert_eq!(read(shuffled), Ok(table()));
}

#[test]
fn a_column_the_row_lacks_is_ignored_and_a_field_the_header_lacks_is_named() {
    let more = "name,hp,boss,drop,kind,note\nslime,3,false,,Slime,green\nbat,5,true,wing,Bat,\n";
    assert_eq!(read(more), Ok(table()));
    let e = one_error("name,boss,drop,kind\nslime,false,,Slime\n");
    assert_eq!(
        (e.line, e.message.as_str()),
        (Some(2), "missing field `hp`")
    );
    // A missing `Option` is `None`, as serde reads it.
    let no_drop = read("name,hp,boss,kind\nslime,3,false,Slime\nbat,5,true,Bat\n");
    let drops = no_drop.map(|t| t.0.into_iter().map(|e| e.drop).collect::<Vec<_>>());
    assert_eq!(drops, Ok(vec![None, None]));
}

#[test]
fn its_ids_extensions_delimiters_and_limit() {
    let csv = Csv::<Enemies, Enemy>::new();
    assert_eq!(
        (Format::id(&csv), Format::extensions(&csv)),
        ("csv", ["csv"].as_slice())
    );
    assert_eq!(Format::max_bytes(&csv), TEXT_MAX_BYTES);
    let tsv = Csv::<Enemies, Enemy>::tsv();
    assert_eq!(
        (Format::id(&tsv), Format::extensions(&tsv)),
        ("tsv", ["tsv"].as_slice())
    );
    let named = Csv::<Enemies, Enemy>::named("semi", &["txt"], b';');
    assert_eq!(Format::id(&named), "semi");
    assert_eq!(Format::id(&Csv::<Enemies, Enemy>::default()), "csv");
    let shown = format!("{named:?}");
    assert_eq!(
        shown,
        r#"Csv { id: "semi", extensions: ["txt"], delimiter: ';' }"#
    );
}

#[test]
fn reads_tabs_and_a_delimiter_of_its_own() {
    let tabs = ENEMIES.replace(", ", "\t");
    assert_eq!(decode(&Csv::tsv(), tabs.as_bytes()), Ok(table()));
    let semi = ENEMIES.replace(", ", ";");
    assert_eq!(
        decode(&Csv::named("semi", &["csv"], b';'), semi.as_bytes()),
        Ok(table())
    );
}

#[test]
fn reads_what_a_spreadsheet_saves_a_mark_and_crlf() {
    let saved = format!("\u{feff}{}", ENEMIES.replace('\n', "\r\n"));
    assert_eq!(read(&saved), Ok(table()));
    // Lines still count from the header's.
    let bad = format!(
        "\u{feff}{}",
        ENEMIES.replace(", 5,", ", five,").replace('\n', "\r\n")
    );
    let e = one_error(&bad);
    assert_eq!(e.line, Some(3));
    // Every kind of error, after CRLF line ends and a blank line.
    let short = "\u{feff}name, hp\r\n\r\nslime\r\nbat, 5\r\n";
    let short = row_errors::<Named>(short);
    assert_eq!(
        short,
        [(Some(3), "the row has 1 cells, the header 2".to_owned())]
    );
    let twice = row_errors::<Named>("\r\nname, name\r\nbat, bat\r\n");
    assert_eq!(twice.first().map(|e| e.0), Some(Some(2)));
    let bad_cell = row_errors::<Named>("name, hp\r\nslime, 1\r\n\r\nbat, x\r\n");
    assert_eq!(bad_cell.first().map(|e| e.0), Some(Some(4)));
}

/// A row of a name and a number.
#[derive(Debug, Deserialize)]
#[expect(dead_code, reason = "only read, to fail")]
struct Named {
    name: String,
    hp: u8,
}

#[test]
fn a_bad_cell_names_its_column_at_its_line() {
    let e = one_error(&ENEMIES.replace(", 5,", ", five,"));
    assert_eq!(e.line, Some(3));
    assert_eq!(e.column, None);
    assert_eq!(e.code, Some(codes::PARSE));
    assert_eq!(
        e.message,
        "column `hp`: invalid digit found in string: `five`"
    );
    assert_eq!(
        e.to_string(),
        "data/enemies.csv:3: column `hp`: invalid digit found in string: `five`"
    );
}

#[test]
fn every_bad_row_is_an_error() {
    let text = ENEMIES
        .replace("3, false", "-3, false")
        .replace("true, wing, Bat", "yes, wing, Bat");
    let errors = errors(&text);
    let found: Vec<(Option<u32>, &str)> = errors
        .iter()
        .map(|e| (e.line, e.message.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (Some(2), "column `hp`: invalid digit found in string: `-3`"),
            (
                Some(3),
                "column `boss`: provided string was not `true` or `false`: `yes`"
            ),
        ]
    );
}

#[test]
fn an_unknown_variant_names_the_column() {
    let e = one_error(&ENEMIES.replace("Bat\n", "Ghost\n"));
    assert_eq!(e.line, Some(3));
    assert!(
        e.message
            .starts_with("column `kind`: unknown variant `Ghost`"),
        "{e}"
    );
}

#[test]
fn a_short_row_and_a_long_row_are_each_an_error_at_their_line() {
    let text = "name, hp, boss, drop, kind\nslime, 3, false\nbat, 5, true, wing, Bat, extra\n";
    let found: Vec<(Option<u32>, String)> = errors(text)
        .into_iter()
        .map(|e| (e.line, e.message))
        .collect();
    assert_eq!(
        found,
        [
            (Some(2), "the row has 3 cells, the header 5".to_owned()),
            (Some(3), "the row has 6 cells, the header 5".to_owned()),
        ]
    );
}

#[test]
fn a_header_with_a_name_twice_is_an_error_at_its_line() {
    let text = "name, hp, boss, hp, drop, kind\nslime, 3, false, 4, , Slime\n";
    let errors = errors(text);
    let first = errors.first().map(|e| (e.line, e.message.as_str()));
    assert_eq!(
        first,
        Some((
            Some(1),
            "the header names the column `hp` twice (columns 2 and 4)"
        ))
    );
}

/// A row with a nested field.
#[derive(Debug, Deserialize)]
#[expect(dead_code, reason = "only read, to fail")]
struct Nested {
    name: String,
    stats: Stats,
}

#[derive(Debug, Deserialize)]
#[expect(dead_code, reason = "only read, to fail")]
struct Stats {
    hp: u32,
}

/// A row with a list.
#[derive(Debug, Deserialize)]
#[expect(dead_code, reason = "only read, to fail")]
struct Listed {
    name: String,
    drops: Vec<String>,
}

/// A row with an enum variant that holds data.
#[derive(Debug, Deserialize)]
#[expect(dead_code, reason = "only read, to fail")]
struct Tagged {
    name: String,
    loot: Loot,
}

#[derive(Debug, Deserialize)]
enum Loot {
    #[expect(dead_code, reason = "only read, to fail")]
    Gold(u32),
}

/// A kind of the rows `R`, for the nested tests.
struct Rows<R>(Vec<R>);

impl<R: 'static> AssetKind for Rows<R> {
    const NAME: &str = "rows";
}

impl<R> From<Vec<R>> for Rows<R> {
    fn from(rows: Vec<R>) -> Self {
        Self(rows)
    }
}

/// The messages of `text` read as rows `R`, with their lines.
fn row_errors<R: DeserializeOwned + 'static>(text: &str) -> Vec<(Option<u32>, String)> {
    let read = Csv::<Rows<R>, R>::new().decode(
        &AssetPath::new("a.csv"),
        text.as_bytes(),
        &DecodeCx::new(),
    );
    read.err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| (e.line, e.message))
        .collect()
}

#[test]
fn a_nested_field_says_to_use_ron_or_json() {
    let nested = format!("column `stats`: {NESTED}");
    assert_eq!(
        row_errors::<Nested>("name, stats\nslime, 3\n"),
        [(Some(2), nested)]
    );
    let listed = format!("column `drops`: {NESTED}");
    assert_eq!(
        row_errors::<Listed>("name, drops\nslime, goo\n"),
        [(Some(2), listed)]
    );
    let tagged = format!("column `loot`: {NESTED}");
    assert_eq!(
        row_errors::<Tagged>("name, loot\nslime, Gold\n"),
        [(Some(2), tagged)]
    );
    assert!(NESTED.contains("RON or JSON"));
}

/// A row of every flat cell type.
#[derive(Debug, PartialEq, Deserialize)]
struct Flat {
    i: i64,
    u: u128,
    f: f64,
    c: char,
    unit: (),
    #[serde(with = "serde_bytes_like")]
    bytes: Vec<u8>,
    id: Id,
    maybe: Option<u8>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Id(u16);

/// Bytes read as serde's bytes, not a list.
mod serde_bytes_like {
    use core::fmt;

    use serde::de::{Deserializer, Visitor};

    use crate::prelude::*;

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        struct Bytes;
        impl Visitor<'_> for Bytes {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("bytes")
            }
            fn visit_bytes<E>(self, v: &[u8]) -> Result<Vec<u8>, E> {
                Ok(v.to_vec())
            }
        }
        d.deserialize_byte_buf(Bytes)
    }
}

#[test]
fn reads_every_flat_cell() {
    let text = "i, u, f, c, unit, bytes, id, maybe\n-4, 340282366920938463463374607431768211455, 1.5, é, , ab, 7, 9\n";
    let read = Csv::<Rows<Flat>, Flat>::new()
        .decode(&AssetPath::new("a.csv"), text.as_bytes(), &DecodeCx::new())
        .map(|rows| rows.0);
    let flat = Flat {
        i: -4,
        u: u128::MAX,
        f: 1.5,
        c: 'é',
        unit: (),
        bytes: b"ab".to_vec(),
        id: Id(7),
        maybe: Some(9),
    };
    assert_eq!(read, Ok(vec![flat]));
    let bad_char = row_errors::<Flat>("i, u, f, c, unit, bytes, id, maybe\n1, 1, 1, ab, , , 1, \n");
    assert_eq!(
        bad_char,
        [(
            Some(2),
            "column `c`: expected one character, found `ab`".to_owned()
        )]
    );
    let bad_unit = row_errors::<Flat>("i, u, f, c, unit, bytes, id, maybe\n1, 1, 1, a, x, , 1, \n");
    assert_eq!(
        bad_unit,
        [(
            Some(2),
            "column `unit`: expected an empty cell, found `x`".to_owned()
        )]
    );
}

#[test]
fn a_header_alone_is_an_empty_table_and_so_is_an_empty_file() {
    assert_eq!(
        read("name, hp, boss, drop, kind\n"),
        Ok(Enemies(Vec::new()))
    );
    assert_eq!(read(""), Ok(Enemies(Vec::new())));
}

#[test]
fn an_unclosed_quote_reads_to_the_end() {
    // The crate reads a quote left open as a cell to the end of the file:
    // the row is then short.
    let e = one_error("name, hp, boss, drop, kind\n\"slime, 3, false, , Slime\n");
    assert_eq!(e.line, Some(2));
    assert_eq!(e.message, "the row has 1 cells, the header 5");
}

#[test]
fn a_row_error_without_a_column_is_its_message() {
    // Shown alone (serde's errors and `std::error::Error` show it so), its
    // message; the column is added only where it becomes a `ContentError`.
    let mut shown = RowError::nested();
    shown.column = Some("hp".to_owned());
    assert_eq!(shown.to_string(), NESTED);
    let e = RowError::custom("no place").at("a.csv", 7);
    assert_eq!((e.line, e.message.as_str()), (Some(7), "no place"));
    assert_eq!(to_u32(usize::MAX), u32::MAX);
}

proptest! {
    #[test]
    fn no_bytes_panic_the_csv_format(
        random in proptest::collection::vec(any::<u8>(), 0..200),
        shaped in "(name|hp|boss|drop|kind|,| |\"|\n|\r|[a-z0-9]){0,80}",
        index in 0..ENEMIES.len(),
        with in any::<char>(),
    ) {
        let mut edited: String = ENEMIES.to_owned();
        if edited.is_char_boundary(index) {
            edited.insert(index, with);
        }
        for bytes in [random.as_slice(), shaped.as_bytes(), edited.as_bytes()] {
            let _ = read(&String::from_utf8_lossy(bytes));
            let _ = decode(&Csv::tsv(), bytes);
        }
    }
}
