use super::super::tests::{ods_content, zipped};
use super::*;

const TOO_BIG: Refused = Refused::TooBig("the sheets' repeated cells are more than is read");

#[test]
fn a_zip_is_unpacked_up_to_its_limit_and_no_further() {
    let zip = zipped(&[("a", &[0; 600]), ("b", &[0; 400])]);
    assert_eq!(unpack(&zip, 1000), Ok(None));
    assert_eq!(
        unpack(&zip, 999),
        Err(Refused::TooBig("the workbook unpacks to more than is read"))
    );
}

#[test]
fn an_ods_files_content_is_what_is_counted() {
    let mime = ("mimetype", ODS_MIME);
    let zip = zipped(&[mime, ("content.xml", b"<a/>")]);
    assert_eq!(unpack(&zip, 1000), Ok(Some(b"<a/>".to_vec())));
}

/// A row of `repeat` times a cell with a value, `columns` columns wide.
fn filled(repeat: u64, columns: u64) -> String {
    ods_content(&format!(
        r#"<table:table-row table:number-rows-repeated="{repeat}"><table:table-cell office:value="1" table:number-columns-repeated="{columns}"/></table:table-row>"#
    ))
}

#[test]
fn repeated_cells_are_counted_up_to_the_limit_of_cells() {
    let content = filled(10, 7);
    assert_eq!(walk(content.as_bytes(), u64::MAX, 70), Ok(()));
    assert_eq!(walk(content.as_bytes(), u64::MAX, 69), Err(TOO_BIG));
}

#[test]
fn every_tables_cells_add_up() {
    let one = filled(10, 7);
    let table = &one
        [one.find("<table:table ").unwrap_or(0)..one.find("</office:spreadsheet>").unwrap_or(0)];
    let two = one.replace(
        "</office:spreadsheet>",
        &format!("{table}</office:spreadsheet>"),
    );
    assert_eq!(walk(two.as_bytes(), u64::MAX, 140), Ok(()));
    assert_eq!(walk(two.as_bytes(), u64::MAX, 139), Err(TOO_BIG));
}

#[test]
fn repeated_cells_are_counted_up_to_the_limit_of_bytes() {
    let cell = r#"<table:table-cell office:value="1" table:number-columns-repeated="3"></table:table-cell>"#;
    let content = ods_content(&format!(
        r#"<table:table-row table:number-rows-repeated="2">{cell}</table:table-row>"#
    ));
    let bytes = u64::try_from(cell.len()).unwrap_or(0) * 3 * 2;
    assert_eq!(walk(content.as_bytes(), bytes, u64::MAX), Ok(()));
    assert_eq!(walk(content.as_bytes(), bytes - 1, u64::MAX), Err(TOO_BIG));
}

#[test]
fn the_spaces_a_cell_adds_count_up_to_calamines_cap() {
    let cell = |spaces: u64| {
        format!(
            r#"<table:table-cell office:value-type="string"><text:p><text:s text:c="{spaces}"></text:s></text:p></table:table-cell>"#
        )
    };
    let fits = |spaces: u64, bytes: u64| {
        let content = ods_content(&format!(
            "<table:table-row>{}</table:table-row>",
            cell(spaces)
        ));
        walk(content.as_bytes(), bytes, u64::MAX).is_ok()
    };
    let length = |spaces| u64::try_from(cell(spaces).len()).unwrap_or(0);
    assert!(fits(100, length(100) + 100));
    assert!(!fits(100, length(100) + 99));
    assert!(fits(40_000, length(40_000) + SPACES_MAX));
    assert!(!fits(40_000, length(40_000) + SPACES_MAX - 1));
}

#[test]
fn cells_without_a_value_cost_nothing_however_often_repeated() {
    let content = ods_content(
        r#"<table:table-row table:number-rows-repeated="1048576"><table:table-cell table:style-name="a" table:number-columns-repeated="16384"/></table:table-row>"#,
    );
    assert_eq!(walk(content.as_bytes(), 0, 0), Ok(()));
}

#[test]
fn a_value_is_seen_in_an_attribute_a_child_or_text() {
    for cell in [
        r#"<table:table-cell office:value="1"/>"#,
        r#"<table:table-cell table:formula="of:=1"/>"#,
        r#"<table:table-cell calcext:value-type="error"/>"#,
        "<table:covered-table-cell><text:p/></table:covered-table-cell>",
        "<table:table-cell>a</table:table-cell>",
    ] {
        let content = ods_content(&format!("<table:table-row>{cell}</table:table-row>"));
        assert_eq!(
            walk(content.as_bytes(), u64::MAX, 0),
            Err(TOO_BIG),
            "{cell}"
        );
    }
}

#[test]
fn a_repeat_of_no_count_is_refused() {
    for n in ["0", "-1", "a"] {
        let content = ods_content(&format!(
            r#"<table:table-row table:number-rows-repeated="{n}"></table:table-row>"#
        ));
        assert_eq!(
            walk(content.as_bytes(), u64::MAX, u64::MAX),
            Err(Refused::Bad(format!(
                "`table:number-rows-repeated` is no count: `{n}`"
            )))
        );
    }
}

#[test]
fn a_sheets_cells_are_kept_up_to_both_limits() {
    let text = DataRef::SharedString("abc");
    let mut cells = Cells {
        bytes: UNPACKED_MAX - 3,
        ..Cells::default()
    };
    assert_eq!(cells.keep((0, 0), &text), Ok(()));
    let full = Err(Refused::TooBig("the sheet holds more than is read"));
    assert_eq!(cells.keep((0, 1), &text), full);

    let mut cells = Cells::default();
    let last = u32::try_from(CELLS_MAX).unwrap_or(0);
    for row in 0..last {
        assert_eq!(cells.keep((row, 0), &DataRef::Int(1)), Ok(()));
    }
    assert_eq!(cells.keep((last, 0), &DataRef::Empty), Ok(()));
    assert_eq!(cells.keep((last, 0), &DataRef::Int(1)), full);
}

#[test]
fn an_ods_cell_is_the_text_an_xlsx_cell_is() {
    let data = [
        (Data::Int(-2), "-2"),
        (Data::Float(0.5), "0.5"),
        (Data::String(" a ".into()), "a"),
        (Data::Bool(true), "true"),
        (Data::Empty, ""),
    ];
    for (data, text) in data {
        assert_eq!(value(&borrowed(&data)), Ok(text.to_owned()));
    }
    for data in [
        Data::DateTimeIso("2026-12-30".into()),
        Data::DurationIso("PT1H".into()),
        Data::Error(calamine::CellErrorType::NA),
    ] {
        assert!(value(&borrowed(&data)).is_err(), "{data:?}");
    }
}

#[test]
fn xml_that_is_not_whole_is_refused() {
    for content in ["<a>", "<a><b></a>", "</a>"] {
        let got = part(content.as_bytes());
        assert!(matches!(got, Err(Refused::Bad(_))), "{content}: {got:?}");
    }
    assert_eq!(part(b" <a><b/></a>"), Ok(()));
    assert_eq!(part(b"\x89PNG <a>"), Ok(()));
    for content in [
        b"\xff\xfe<\0a\0".as_slice(),
        b"\xfe\xff\0<",
        b"<\0a\0/\0>\0",
    ] {
        assert_eq!(part(content), Err(bad("a file of it is not UTF-8")));
    }
}

#[test]
fn a_table_within_a_table_is_refused() {
    let nested = ods_content("<table:table></table:table>");
    assert_eq!(
        walk(nested.as_bytes(), u64::MAX, u64::MAX),
        Err(bad("a table is within a table"))
    );
}

#[test]
fn a_reference_is_within_the_grid() {
    for text in ["A1", "7", "XFD1048576", "a1:b2", "A1:A1", "ZZZ9999999", "B"] {
        assert!(in_grid(text), "{text}");
    }
    for text in [
        "AAAA1",
        "A12345678",
        "A-1",
        "A1B",
        "B1:A1",
        "A2:A1",
        "A1:B2:C3",
        "4294967296",
    ] {
        assert!(!in_grid(text), "{text}");
    }
}

#[test]
fn a_cell_row_or_dimension_past_the_grid_is_refused() {
    for content in [
        r#"<c r="AAAAAAAAAA1"/>"#,
        r#"<x:row r="99999999999"></x:row>"#,
        r#"<dimension ref="B2:A1"/>"#,
    ] {
        let got = part(content.as_bytes());
        assert!(matches!(got, Err(Refused::Bad(_))), "{content}: {got:?}");
    }
    assert_eq!(part(br#"<f ref="A:C"/>"#), Ok(()));
}

#[test]
fn a_file_that_does_not_start_as_a_zip_is_refused() {
    let mut behind = b"\xd0\xcf\x11\xe0".to_vec();
    behind.extend(zipped(&[("a", b"a")]));
    assert_eq!(unpack(&behind, 1000), Err(bad("it is not a zip")));
}
