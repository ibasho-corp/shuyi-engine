use core::fmt::Write as _;
use std::io::{Cursor, Write};

use proptest::prelude::*;
use serde::Deserialize;

use super::*;
use crate::bundle::{Bundle, Layer};
use crate::format::{Formats, decode_with};

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// A zip of `files`.
pub(super) fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (path, bytes) in files {
        zip.start_file(*path, options)
            .unwrap_or_else(|e| panic!("{e}"));
        zip.write_all(bytes).unwrap_or_else(|e| panic!("{e}"));
    }
    zip.finish().unwrap_or_else(|e| panic!("{e}")).into_inner()
}

/// The XML of an XLSX workbook of `sheets`, each its name and its rows'
/// elements.
pub(super) fn xlsx_parts(sheets: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut names = String::new();
    let mut rels = String::new();
    let mut parts = vec![(
        "_rels/.rels".to_owned(),
        format!(
            r#"<Relationships xmlns="{PACKAGE}"><Relationship Id="rId1" Type="{REL}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
        ),
    )];
    for (at, (name, rows)) in sheets.iter().enumerate() {
        let n = at + 1;
        let _ = write!(
            names,
            r#"<sheet name="{name}" sheetId="{n}" r:id="rId{n}"/>"#
        );
        let _ = write!(
            rels,
            r#"<Relationship Id="rId{n}" Type="{REL}/worksheet" Target="worksheets/sheet{n}.xml"/>"#
        );
        parts.push((
            format!("xl/worksheets/sheet{n}.xml"),
            format!(r#"<worksheet xmlns="{MAIN}"><sheetData>{rows}</sheetData></worksheet>"#),
        ));
    }
    parts.push((
        "xl/workbook.xml".to_owned(),
        format!(r#"<workbook xmlns="{MAIN}" xmlns:r="{REL}"><sheets>{names}</sheets></workbook>"#),
    ));
    parts.push((
        "xl/_rels/workbook.xml.rels".to_owned(),
        format!(r#"<Relationships xmlns="{PACKAGE}">{rels}</Relationships>"#),
    ));
    parts
}

pub(super) fn zip_parts(parts: &[(String, String)]) -> Vec<u8> {
    let files: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_bytes()))
        .collect();
    zipped(&files)
}

pub(super) fn xlsx(sheets: &[(&str, &str)]) -> Vec<u8> {
    zip_parts(&xlsx_parts(sheets))
}

/// A row of inline strings and other cells: `cells` are each a cell's XML,
/// placed in columns `A`, `B`, and so on; an empty one is left out.
fn row(n: u32, cells: &[&str]) -> String {
    let mut xml = String::new();
    for (cell, column) in cells.iter().zip('A'..='Z') {
        if !cell.is_empty() {
            let (kind, value) = cell.split_at(cell.find('<').unwrap_or(0));
            let _ = write!(xml, r#"<c r="{column}{n}" {kind}>{value}</c>"#);
        }
    }
    format!(r#"<row r="{n}">{xml}</row>"#)
}

fn s(text: &str) -> String {
    format!(r#"t="inlineStr"<is><t>{text}</t></is>"#)
}

fn header(n: u32, names: &[&str]) -> String {
    let cells: Vec<String> = names.iter().map(|name| s(name)).collect();
    let cells: Vec<&str> = cells.iter().map(String::as_str).collect();
    row(n, &cells)
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Price {
    item: String,
    cost: u32,
}

#[derive(Debug, PartialEq)]
struct Prices(Vec<Price>);

impl AssetKind for Prices {
    const NAME: &str = "prices";
}

impl From<Vec<Price>> for Prices {
    fn from(rows: Vec<Price>) -> Self {
        Self(rows)
    }
}

fn price(item: &str, cost: u32) -> Price {
    Price {
        item: item.into(),
        cost,
    }
}

fn read(bytes: &[u8]) -> Result<Prices, Vec<ContentError>> {
    decode_with(
        &Workbook::<Prices, Price>::new(),
        &AssetPath::new("p.xlsx"),
        bytes,
        &DecodeCx::new(),
    )
}

/// What `bytes` read with the settings `meta`, beside them in a bundle.
fn read_with(bytes: Vec<u8>, meta: &str) -> Result<Prices, Vec<ContentError>> {
    let files: Vec<(&'static str, &'static [u8])> = vec![
        ("p.xlsx", bytes.leak()),
        ("p.xlsx.meta", meta.to_owned().into_bytes().leak()),
    ];
    let bundle = Bundle::new(vec![Layer::table("base", files.leak())]);
    let mut formats = Formats::standard();
    formats
        .register(Workbook::<Prices, Price>::new())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(formats.check_import_settings(&bundle), []);
    formats.load(&bundle, "p.xlsx")
}

fn messages<T: fmt::Debug>(read: Result<T, Vec<ContentError>>) -> Vec<String> {
    match read {
        Ok(value) => panic!("an error expected, read {value:?}"),
        Err(errors) => errors.iter().map(|e| e.message.clone()).collect(),
    }
}

fn two_sheets() -> Vec<u8> {
    let first = header(1, &["item", "cost"]) + &row(2, &[&s("bread"), "<v>3</v>"]);
    let second = row(1, &[&s("A note above the table")])
        + &header(3, &["item", "cost"])
        + &row(4, &[&s("salt"), "<v>7</v>"]);
    xlsx(&[("Items", &first), ("Spices", &second)])
}

#[test]
fn the_first_sheet_and_the_first_row_without_settings() {
    assert_eq!(read(&two_sheets()), Ok(Prices(vec![price("bread", 3)])));
}

#[test]
fn the_settings_choose_the_sheet_and_the_header_row() {
    let meta = r#"(table: (sheet: "Spices", header_row: 2))"#;
    assert_eq!(
        read_with(two_sheets(), meta),
        Ok(Prices(vec![price("salt", 7)]))
    );
}

#[test]
fn a_missing_sheet_names_the_sheets_there_are() {
    assert_eq!(
        messages(read_with(two_sheets(), r#"(table: (sheet: "Herbs"))"#)),
        ["the workbook has no sheet `Herbs`; it has `Items`, `Spices`"]
    );
    assert_eq!(messages(read(&xlsx(&[]))), ["the workbook has no sheet"]);
}

#[test]
fn an_empty_sheet_is_an_empty_table() {
    assert_eq!(read(&xlsx(&[("Items", "")])), Ok(Prices(Vec::new())));
}

#[test]
fn a_header_row_with_nothing_in_it_is_an_error() {
    let sheet = header(1, &["item", "cost"]);
    let meta = r"(table: (header_row: 4))";
    assert_eq!(
        messages(read_with(xlsx(&[("Items", &sheet)]), meta)),
        ["sheet `Items`: row 5, the header row, is empty"]
    );
}

#[test]
fn a_cell_of_the_wrong_type_names_the_sheet_row_and_column() {
    let sheet = header(1, &["item", "cost"])
        + &row(2, &[&s("bread"), &s("three")])
        + &row(5, &[&s("salt"), "<v>1.5</v>"]);
    assert_eq!(
        messages(read(&xlsx(&[("Items", &sheet)]))),
        [
            "sheet `Items`, row 2, column `cost`: invalid digit found in string: `three`",
            "sheet `Items`, row 5, column `cost`: invalid digit found in string: `1.5`",
        ]
    );
}

#[test]
fn a_row_without_a_column_names_the_sheet_and_row() {
    let sheet = header(1, &["item"]) + &row(3, &[&s("bread")]);
    assert_eq!(
        messages(read(&xlsx(&[("Items", &sheet)]))),
        ["sheet `Items`, row 3: missing field `cost`"]
    );
}

#[test]
fn date_and_error_cells_are_refused_where_they_are() {
    let sheet = header(1, &["item", "cost"])
        + &row(2, &[r#"t="d"<v>2026-12-30</v>"#, r#"t="e"<v>#DIV/0!</v>"#]);
    assert_eq!(
        messages(read(&xlsx(&[("Items", &sheet)]))),
        [
            "sheet `Items`, row 2, column `item`: a date or time cell is not read; format it as \
             text or a number",
            "sheet `Items`, row 2, column `cost`: an error cell is not read",
        ]
    );
}

#[test]
fn a_header_named_twice_or_refused_is_an_error() {
    let sheet = row(1, &[&s("item"), &s("item"), r#"t="e"<v>#N/A</v>"#]);
    assert_eq!(
        messages(read(&xlsx(&[("Items", &sheet)]))),
        [
            "sheet `Items`, row 1, column `item`: the header names this column twice",
            "sheet `Items`, row 1, column `C`: an error cell is not read",
        ]
    );
}

#[test]
fn a_column_without_a_header_is_not_the_tables() {
    let sheet = header(1, &["item", "", "cost"])
        + &row(2, &[&s("bread"), r#"t="e"<v>#N/A</v>"#, "<v>3</v>"])
        + &row(3, &["", &s("only a note")])
        + &row(4, &[&s("  "), "", ""])
        + &row(5, &[&s(" salt "), "", "<v>7</v>"]);
    assert_eq!(
        read(&xlsx(&[("Items", &sheet)])),
        Ok(Prices(vec![price("bread", 3), price("salt", 7)]))
    );
}

#[derive(Debug, PartialEq, Deserialize)]
struct Texts {
    float: String,
    whole: String,
    yes: bool,
    no: String,
    blank: Option<u8>,
    cached: u32,
}

struct AllTexts(Vec<Texts>);

impl AssetKind for AllTexts {
    const NAME: &str = "texts";
}

impl From<Vec<Texts>> for AllTexts {
    fn from(rows: Vec<Texts>) -> Self {
        Self(rows)
    }
}

#[test]
fn each_cell_becomes_the_text_the_cell_rules_read() {
    let sheet = header(1, &["float", "whole", "yes", "no", "blank", "cached"])
        + &row(
            2,
            &[
                "<v>0.30000000000000004</v>",
                "<v>3.0</v>",
                r#"t="b"<v>1</v>"#,
                r#"t="b"<v>0</v>"#,
                "",
                "<f>6*7</f><v>42</v>",
            ],
        );
    let read = decode_with(
        &Workbook::<AllTexts, Texts>::new(),
        &AssetPath::new("t.xlsx"),
        &xlsx(&[("Items", &sheet)]),
        &DecodeCx::new(),
    )
    .map(|all| all.0);
    assert_eq!(
        read,
        Ok(vec![Texts {
            float: "0.30000000000000004".into(),
            whole: "3".into(),
            yes: true,
            no: "false".into(),
            blank: None,
            cached: 42,
        }])
    );
}

/// An ODS file whose first table's rows are `rows`.
pub(super) fn ods_content(rows: &str) -> String {
    let ns = "urn:oasis:names:tc:opendocument:xmlns";
    format!(
        r#"<office:document-content xmlns:office="{ns}:office:1.0" xmlns:table="{ns}:table:1.0" xmlns:text="{ns}:text:1.0"><office:body><office:spreadsheet><table:table table:name="Items">{rows}</table:table></office:spreadsheet></office:body></office:document-content>"#
    )
}

pub(super) fn ods(content: &str) -> Vec<u8> {
    zipped(&[
        (
            "mimetype",
            b"application/vnd.oasis.opendocument.spreadsheet".as_slice(),
        ),
        ("META-INF/manifest.xml", b"<manifest/>"),
        ("content.xml", content.as_bytes()),
    ])
}

#[test]
fn an_ods_cell_reads_and_refuses_as_an_xlsx_cell_does() {
    let text = |t: &str| {
        format!(
            r#"<table:table-cell office:value-type="string"><text:p>{t}</text:p></table:table-cell>"#
        )
    };
    let head = format!(
        "<table:table-row>{}{}</table:table-row>",
        text("item"),
        text("cost")
    );
    let good = format!(
        r#"{head}<table:table-row table:number-rows-repeated="2">{}<table:table-cell office:value-type="percentage" office:value="3"/></table:table-row>"#,
        text("bread")
    );
    assert_eq!(
        read(&ods(&ods_content(&good))),
        Ok(Prices(vec![price("bread", 3), price("bread", 3)]))
    );
    let bad = format!(
        r#"{head}<table:table-row><table:table-cell office:value-type="date" office:date-value="2026-12-30"/><table:table-cell office:value-type="error" office:string-value=""><text:p>#N/A</text:p></table:table-cell></table:table-row>"#
    );
    assert_eq!(
        messages(read(&ods(&ods_content(&bad)))),
        [
            "sheet `Items`, row 2, column `item`: a date or time cell is not read; format it as \
             text or a number",
            "sheet `Items`, row 2, column `cost`: an error cell is not read",
        ]
    );
}

#[test]
fn a_table_that_starts_away_from_a1_keeps_its_rows_and_columns() {
    let rows = r#"<table:table-row table:number-rows-repeated="3"><table:table-cell table:number-columns-repeated="9"/></table:table-row><table:table-row><table:table-cell table:number-columns-repeated="2"/><table:table-cell office:value-type="string"><text:p>item</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>cost</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell table:number-columns-repeated="2"/><table:table-cell office:value-type="string"><text:p>bread</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>x</text:p></table:table-cell></table:table-row>"#;
    let meta = r"(table: (header_row: 3))";
    assert_eq!(
        messages(read_with(ods(&ods_content(rows)), meta)),
        ["sheet `Items`, row 5, column `cost`: invalid digit found in string: `x`"]
    );
}

#[test]
fn bytes_that_are_no_workbook_are_an_error() {
    for bytes in [b"".as_slice(), b"item,cost\n", &zipped(&[("a.txt", b"a")])] {
        let message = messages(read(bytes)).join("\n");
        assert!(
            message.starts_with("not a workbook this reads: "),
            "{message}"
        );
    }
}

#[test]
fn a_format_is_named_by_its_id_and_extensions() {
    let formats = [
        (Workbook::<Prices, Price>::new(), "xlsx"),
        (Workbook::default(), "xlsx"),
        (Workbook::ods(), "ods"),
    ];
    for (format, id) in formats {
        assert_eq!((Format::id(&format), format.extensions()), (id, &[id][..]));
    }
    assert_eq!(
        format!("{:?}", Workbook::<Prices, Price>::named("a", &["b"])),
        r#"Workbook { id: "a", extensions: ["b"] }"#
    );
}

#[test]
fn columns_are_lettered_as_a_spreadsheet_letters_them() {
    let of = |n| letters(n);
    assert_eq!(
        [of(0), of(25), of(26), of(51), of(701), of(16_383)],
        ["A", "Z", "AA", "AZ", "ZZ", "XFD"]
    );
}

/// Pieces of XML a workbook's reader has opinions on.
const PIECES: &[&str] = &[
    "",
    "<",
    ">",
    "\"",
    "0",
    "-1",
    "4294967295",
    "18446744073709551615",
    "XFD1048576",
    "A0",
    r#" r="ZZZZ9""#,
    r#" t="s""#,
    "<v>99</v>",
    "<row>",
    "</row>",
    "</c>",
    r#"<dimension ref="B2:A1"/>"#,
    r#" table:number-rows-repeated="0""#,
    r#" table:number-columns-repeated="16384""#,
    "<table:table-row>",
    "</table:table-cell>",
    r#"<text:s text:c="999999999"/>"#,
    "<table:named-expressions>",
    "<table:table table:name=\"Items\">",
    "</table:table>",
    "<office:annotation>",
    "<office:annotation/>",
    "<si>",
    "</sheetData>",
    "<!--",
    "<![CDATA[",
    "<!DOCTYPE a [",
    "<?xml",
    "&amp;",
    "&#0;",
    r#" office:value-type="string""#,
    r#" calcext:value-type="error""#,
    r#" table:name="&amp;x""#,
    "&nbsp;",
    r#" s="0""#,
    r#" Target="/../xl/workbook.xml""#,
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// ADR-0007 §5: any bytes are a value or an error.
    #[test]
    fn any_bytes_decode_or_are_refused(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = read(&bytes);
    }

    /// Random bytes don't get past the zip: a workbook's XML, broken at a
    /// few places and zipped again, does.
    #[test]
    fn broken_xml_decodes_or_is_refused(
        is_ods in any::<bool>(),
        edits in proptest::collection::vec((any::<usize>(), any::<usize>(), 0..48_usize, 0..PIECES.len()), 1..5),
    ) {
        let cells = r#"<table:table-row><table:table-cell office:value-type="float" office:value="1" table:number-columns-repeated="2"/></table:table-row>"#;
        let mut parts = if is_ods {
            vec![("content.xml".to_owned(), ods_content(cells))]
        } else {
            xlsx_parts(&[("Items", &(header(1, &["item", "cost"]) + &row(2, &[&s("a"), "<v>1</v>"])))])
        };
        for (part, at, cut, piece) in edits {
            let count = parts.len();
            let text = &mut parts[part % count].1;
            let mut from = at % (text.len() + 1);
            while !text.is_char_boundary(from) {
                from -= 1;
            }
            let mut to = (from + cut).min(text.len());
            while !text.is_char_boundary(to) {
                to += 1;
            }
            text.replace_range(from..to, PIECES[piece]);
        }
        let bytes = if is_ods { ods(&parts[0].1) } else { zip_parts(&parts) };
        let _ = read(&bytes);
    }
}
