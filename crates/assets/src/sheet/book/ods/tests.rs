use super::super::super::tests::ods_content;
use super::super::tests::{At, room};
use super::super::{TOO_MUCH, UNPACKED_MAX};
use super::*;

/// The cells of a table of `rows`, gathered in `room`.
fn gathered(rows: &str, room: Cells) -> Result<At, Refused> {
    let text = format!("<table:table>{rows}</table:table>");
    let mut xml = Xml::new(&text);
    xml.next()?;
    Ok(cells(&mut xml, room)?.into_iter().collect())
}

fn read_cells(rows: &str) -> Result<At, Refused> {
    gathered(rows, Cells::new())
}

/// The value of the one cell `cell`.
fn one(cell: &str) -> Result<At, Refused> {
    read_cells(&format!("<table:table-row>{cell}</table:table-row>"))
}

/// `rows` rows of a cell of the number 1, `columns` columns wide.
fn filled(rows: u64, columns: u64) -> String {
    format!(
        r#"<table:table-row table:number-rows-repeated="{rows}"><table:table-cell office:value-type="float" office:value="1" table:number-columns-repeated="{columns}"/></table:table-row>"#
    )
}

#[test]
fn the_table_wanted_is_read_and_the_first_of_a_name() {
    let table = |name: &str, n: u32| {
        format!(
            r#"<table:table table:name="{name}"><table:table-row><table:table-cell office:value-type="float" office:value="{n}"/></table:table-row></table:table>"#
        )
    };
    let tables = table("A&amp;B", 2) + &table("A&amp;B", 3) + "<table:named-expressions/>";
    let content = ods_content(&filled(1, 1)).replace(
        "</office:spreadsheet>",
        &format!("{tables}</office:spreadsheet>"),
    );
    let of = |wanted| {
        let sheet = read(&content, wanted)?;
        Ok((sheet.name, sheet.cells.into_values().collect::<Vec<_>>()))
    };
    assert_eq!(of(""), Ok(("Items".into(), vec![Ok("1".into())])));
    assert_eq!(of("A&B"), Ok(("A&B".into(), vec![Ok("2".into())])));
    assert_eq!(
        of("C"),
        Err(Refused::Bad(
            "the workbook has no sheet `C`; it has `Items`, `A&B`, `A&B`".into()
        ))
    );
}

#[test]
fn rows_and_cells_are_where_the_repeats_before_put_them() {
    let rows = format!(
        r#"<table:table-column/><table:table-header-rows><table:table-row table:number-rows-repeated="2"/></table:table-header-rows><table:table-row-group><table:table-row-group>{}</table:table-row-group></table:table-row-group><table:table-row><table:table-cell table:number-columns-repeated="3"/><table:covered-table-cell><text:p>a</text:p></table:covered-table-cell><other/></table:table-row>"#,
        filled(2, 2)
    );
    let one = || Ok("1".to_owned());
    let read = vec![
        ((2, 0), one()),
        ((2, 1), one()),
        ((3, 0), one()),
        ((3, 1), one()),
        ((4, 3), Ok("a".to_owned())),
    ];
    assert_eq!(read_cells(&rows), Ok(read));
}

#[test]
fn repeated_cells_are_kept_up_to_the_limits() {
    let count = |cells, bytes| gathered(&filled(10, 7), room(bytes, cells)).map(|c| c.len());
    assert_eq!(count(70, 70), Ok(70));
    assert_eq!(count(69, 70), Err(TOO_MUCH));
    assert_eq!(count(70, 69), Err(TOO_MUCH));
}

#[test]
fn a_cell_with_a_value_is_within_the_grid() {
    let past = Refused::Bad("a cell is past the sheet's grid".into());
    let count = |rows, columns| gathered(&filled(rows, columns), room(1, 1)).map(|c| c.len());
    // Within the grid, it is the limit of cells that refuses them.
    assert_eq!(count(1 << 20, 1), Err(TOO_MUCH));
    assert_eq!(count(1, 1 << 14), Err(TOO_MUCH));
    assert_eq!(count((1 << 20) + 1, 1), Err(past));
    for (rows, columns) in [(1, (1 << 14) + 1), (u64::MAX, u64::MAX)] {
        let why = count(rows, columns);
        assert_eq!(
            why,
            Err(Refused::Bad("a cell is past the sheet's grid".into()))
        );
    }
}

#[test]
fn empty_cells_cost_nothing_however_often_repeated() {
    let most = u64::MAX;
    let rows = format!(
        r#"<table:table-row table:number-rows-repeated="{most}"><table:table-cell table:number-columns-repeated="{most}"/><table:table-cell table:number-columns-repeated="{most}"><text:p> </text:p></table:table-cell></table:table-row>"#
    );
    assert_eq!(gathered(&rows, room(0, 0)), Ok(Vec::new()));
}

#[test]
fn a_repeat_of_no_count_is_refused() {
    for n in ["0", "-1", "a", ""] {
        let row = format!(r#"<table:table-row table:number-rows-repeated="{n}"/>"#);
        let why = format!("`table:number-rows-repeated` is no count: `{n}`");
        assert_eq!(read_cells(&row), Err(Refused::Bad(why)));
    }
}

#[test]
fn each_type_of_cell_is_read_or_refused() {
    let typed = |kind: &str, rest: &str| {
        one(&format!(
            r#"<table:table-cell office:value-type="{kind}" {rest}</table:table-cell>"#
        ))
    };
    for (kind, rest, value) in [
        ("float", r#"office:value="1.50">"#, Ok("1.5")),
        (
            "percentage",
            r#"office:value="0.5"><text:p>50%</text:p>"#,
            Ok("0.5"),
        ),
        (
            "currency",
            r#"office:value="3" office:currency="EUR">"#,
            Ok("3"),
        ),
        ("float", "><text:p>1</text:p>", Err(UNREADABLE)),
        (
            "boolean",
            r#"office:boolean-value="true"><text:p>YES</text:p>"#,
            Ok("true"),
        ),
        ("boolean", ">", Err(UNREADABLE)),
        ("date", r#"office:date-value="2026-12-30">"#, Err(DATE)),
        ("time", r#"office:time-value="PT1H">"#, Err(DATE)),
        ("string", "><text:p>a</text:p>", Ok("a")),
        (
            "string",
            r#"office:string-value="b"><text:p>a</text:p>"#,
            Ok("b"),
        ),
        ("void", "><text:p>a</text:p>", Ok("a")),
        ("other", ">", Err(UNREADABLE)),
        ("error", ">", Err(ERROR)),
        // As LibreOffice writes a formula's error.
        (
            "string",
            r#"office:string-value="" calcext:value-type="error"><text:p>#DIV/0!</text:p>"#,
            Err(ERROR),
        ),
    ] {
        let value = value.map(str::to_owned);
        assert_eq!(
            typed(kind, rest),
            Ok(vec![((0, 0), value)]),
            "{kind} {rest}"
        );
    }
}

#[test]
fn a_cells_text_is_its_paragraphs() {
    for (inner, text) in [
        ("<text:p>a</text:p><text:p>b</text:p>", "a\nb"),
        ("<text:p>a \n\t b</text:p>", "a b"),
        (
            "<text:p>a<text:s text:c=\"3\"/>b<text:s/>c</text:p>",
            "a   b c",
        ),
        (
            "<text:p>a<text:tab/>b<text:line-break/>c</text:p>",
            "a\tb\nc",
        ),
        (
            "<text:p><text:span>a<text:a>b</text:a></text:span>&amp;c</text:p>",
            "ab&c",
        ),
        (
            "<text:p>a<text:note><text:p>no</text:p></text:note>b</text:p>",
            "ab",
        ),
        (
            "<office:annotation><text:p>no</text:p></office:annotation><text:p>a</text:p>",
            "a",
        ),
        (
            "<draw:frame><text:p>no</text:p></draw:frame><text:p>a</text:p>",
            "a",
        ),
    ] {
        let read = one(&format!("<table:table-cell>{inner}</table:table-cell>"));
        assert_eq!(read, Ok(vec![((0, 0), Ok(text.to_owned()))]), "{inner}");
    }
}

#[test]
fn the_spaces_a_cell_asks_for_are_counted() {
    let spaces = |n: u64, bytes: u64| {
        let row = format!(
            r#"<table:table-row><table:table-cell><text:p><text:s text:c="{n}"/></text:p></table:table-cell></table:table-row>"#
        );
        gathered(&row, room(bytes, 9))
    };
    assert_eq!(spaces(100, 100), Ok(Vec::new()));
    assert_eq!(spaces(100, 99), Err(TOO_MUCH));
    assert_eq!(spaces(u64::MAX, UNPACKED_MAX), Err(TOO_MUCH));
}
