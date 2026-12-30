use super::super::super::tests::{xlsx, xlsx_parts, zip_parts};
use super::super::UNPACKED_MAX;
use super::super::tests::At;
use super::*;

/// The sheet `wanted` of the workbook `bytes`: its name and its cells.
fn sheet(bytes: &[u8], wanted: &str) -> Result<(String, Vec<String>), Refused> {
    let mut files = Files::open(bytes, UNPACKED_MAX)?;
    let sheet = read(&mut files, wanted)?;
    let shown = |((row, column), value)| format!("{row},{column} {value:?}");
    Ok((sheet.name, sheet.cells.into_iter().map(shown).collect()))
}

/// The cells of a worksheet of `rows`.
fn read_cells(rows: &str, shared: &Shared) -> Result<At, Refused> {
    let text = format!("<x:worksheet><cols/><x:sheetData>{rows}</x:sheetData></x:worksheet>");
    Ok(cells(&text, shared)?.into_iter().collect())
}

#[test]
fn a_part_is_found_from_the_folder_of_the_one_that_names_it() {
    for (folder, target, path) in [
        ("xl", "worksheets/a.xml", "xl/worksheets/a.xml"),
        ("xl", "/xl/a.xml", "xl/a.xml"),
        ("xl/b", "../a.xml", "xl/a.xml"),
        ("", "./../a.xml", "a.xml"),
    ] {
        assert_eq!(joined(folder, target), path);
    }
}

#[test]
fn a_workbook_is_where_its_package_says() {
    // Strict addresses, other folders, and a sheet of a chart.
    let strict = "http://purl.oclc.org/ooxml/officeDocument/relationships";
    let link = |id: &str, kind: &str, target: &str| {
        format!(r#"<Relationship Id="{id}" Type="{strict}/{kind}" Target="{target}"/>"#)
    };
    let links = |all: &str| format!("<Relationships>{all}</Relationships>");
    let parts = [
        ("_rels/.rels", links(&(link("z", "a", "b") + &link("a", "officeDocument", "/w/book.xml")))),
        (
            "w/_rels/book.xml.rels",
            links(&(link("c", "chartsheet", "c.xml") + &link("d", "worksheet", "d.xml") + &link("s", "sharedStrings", "s.xml") + &link("t", "styles", "t.xml"))),
        ),
        ("w/book.xml", r#"<workbook><sheets><sheet name="C" r:id="c"/><sheet name="D" r:id="d"/><other name="E" r:id="d"/></sheets></workbook>"#.to_owned()),
        ("w/d.xml", r#"<worksheet><sheetData><row><c t="s"><v>0</v></c><c s="0"><v>1</v></c></row></sheetData></worksheet>"#.to_owned()),
        ("w/s.xml", "<sst><si><t>text</t></si></sst>".to_owned()),
        ("w/t.xml", r#"<styleSheet><cellXfs><xf numFmtId="14"/></cellXfs></styleSheet>"#.to_owned()),
    ]
    .map(|(path, text)| (path.to_owned(), text));
    let cells = vec![r#"0,0 Ok("text")"#.to_owned(), format!("0,1 Err({DATE:?})")];
    assert_eq!(sheet(&zip_parts(&parts), ""), Ok(("D".to_owned(), cells)));
    assert_eq!(
        sheet(&zip_parts(&parts), "C"),
        Err(Refused::Bad(
            "the workbook has no sheet `C`; it has `D`".into()
        ))
    );
}

#[test]
fn a_package_that_names_no_workbook_or_lacks_a_part_is_refused() {
    let whole = xlsx_parts(&[("Items", "")]);
    for (part, _) in &whole {
        let mut parts = whole.clone();
        parts.retain(|(path, _)| path != part);
        let why = bad(format!("it has no `{part}`"));
        assert_eq!(sheet(&zip_parts(&parts), ""), Err(why));
    }
    let empty = [("_rels/.rels".to_owned(), "<Relationships/>".to_owned())];
    assert_eq!(
        sheet(&zip_parts(&empty), ""),
        Err(bad("it names no workbook"))
    );
}

#[test]
fn the_first_of_two_sheets_of_a_name_is_read() {
    let one = "<row><c><v>1</v></c></row>";
    let two = "<row><c><v>2</v></c></row>";
    let bytes = xlsx(&[("Other", ""), ("A&amp;B", one), ("A&amp;B", two)]);
    let read = ("A&B".to_owned(), vec![r#"0,0 Ok("1")"#.to_owned()]);
    assert_eq!(sheet(&bytes, "A&B"), Ok(read));
}

#[test]
fn a_shared_string_joins_its_runs_without_how_it_is_said() {
    let text = "<sst><si><t> a</t></si><si><r><rPr><b/></rPr><t>b</t></r><r><t>c</t></r><rPh><t>no</t></rPh></si><si/></sst>";
    let all = vec![" a".to_owned(), "bc".to_owned(), String::new()];
    assert_eq!(strings(text, 3), Ok(all));
    assert_eq!(strings(text, 2), Err(TOO_MUCH));
    assert_eq!(strings("", 0), Ok(Vec::new()));
}

#[test]
fn a_cell_format_shows_a_date_by_its_number_or_its_own_code() {
    let of = |ids: &[u32]| {
        let formats = ids.iter().fold(String::new(), |all, id| {
            all + &format!(r#"<xf numFmtId="{id}"/>"#)
        });
        let own = r#"<numFmt numFmtId="164" formatCode="yyyy"/><numFmt numFmtId="165" formatCode="0.0"/><numFmt numFmtId="15" formatCode="0"/>"#;
        dates(&format!(
            r#"<styleSheet><numFmts>{own}</numFmts><cellStyleXfs><xf numFmtId="14"/></cellStyleXfs><cellXfs>{formats}</cellXfs></styleSheet>"#
        ))
    };
    let shown = [14, 22, 27, 36, 45, 47, 50, 58, 164];
    assert_eq!(of(&shown), Ok(vec![true; shown.len()]));
    let others = [0, 13, 15, 23, 26, 37, 44, 48, 49, 59, 165, 166];
    assert_eq!(of(&others), Ok(vec![false; others.len()]));
}

#[test]
fn a_number_format_shows_a_date_outside_its_quoted_text() {
    for code in [
        "d", "MMM", "yy", "h", "ss", "0;[Red]d", "[h]:00", "[MM]", r#""a"d"#, r"\dd", "_dd",
    ] {
        assert!(shows_date(code), "{code}");
    }
    for code in [
        "",
        "General",
        "0.00",
        r#"0" days""#,
        r"0\d",
        "0_d",
        "0*d",
        "[Red]0",
        "[$-409]0",
        "[]0",
        "@",
        "\"d",
    ] {
        assert!(!shows_date(code), "{code}");
    }
}

#[test]
fn a_position_is_within_the_grid() {
    for (text, at) in [
        ("A1", (0, 0)),
        ("b7", (6, 1)),
        ("Z1", (0, 25)),
        ("AA10", (9, 26)),
        ("XFD1048576", (1_048_575, 16_383)),
    ] {
        assert_eq!(position(text), Ok(at), "{text}");
    }
    for text in [
        "",
        "A",
        "7",
        "A0",
        "XFE1",
        "A1048577",
        "ZZZZZZZZZZZZ1",
        "A1B",
        "A-1",
        "A1:B2",
    ] {
        let why = Refused::Bad(format!("`{text}` is no cell of a sheet's grid"));
        assert_eq!(position(text), Err(why));
    }
}

#[test]
fn a_cell_that_does_not_say_where_it_is_follows_the_one_before() {
    let rows = r#"<x:row><x:c><x:v>1</x:v></x:c><other/><x:c><x:v>2</x:v></x:c></x:row><other/><x:row r="5"><x:c r="C5"><x:v>3</x:v></x:c><x:c><x:v>4</x:v></x:c></x:row><x:row><x:c><x:v>5</x:v></x:c></x:row>"#;
    let at = [
        ((0, 0), "1"),
        ((0, 1), "2"),
        ((4, 2), "3"),
        ((4, 3), "4"),
        ((5, 0), "5"),
    ];
    let read = at.map(|(at, text)| (at, Ok(text.to_owned())));
    assert_eq!(read_cells(rows, &Shared::default()), Ok(read.to_vec()));
}

#[test]
fn a_cell_past_the_grid_is_refused() {
    let cell = "<c><v>1</v></c>";
    let read = |rows: &str| read_cells(rows, &Shared::default()).map(|cells| cells.len());
    let past = Err(Refused::Bad("a cell is past the sheet's grid".into()));
    let row = |r: &str, c: &str| format!(r#"<row r="{r}"><c r="{c}"><v>1</v></c>"#);
    assert_eq!(read(&(row("1", "XFC1") + cell + "</row>")), Ok(2));
    assert_eq!(read(&(row("1", "XFD1") + cell + "</row>")), past);
    let last = row("1048576", "A1048576") + "</row>";
    assert_eq!(read(&last), Ok(1));
    assert_eq!(read(&(last + "<row>" + cell + "</row>")), past);
    assert!(read(&row("1048577", "A1")).is_err());
}

#[test]
fn each_type_of_cell_is_read_or_refused() {
    let shared = Shared {
        strings: vec!["no".into(), " text ".into()],
        dates: vec![false, true],
    };
    for (cell, value) in [
        ("><v>1.50</v>", Ok("1.5")),
        (r#" t="n"><f>1+1</f><v>2</v>"#, Ok("2")),
        (r#" s="0"><v>1</v>"#, Ok("1")),
        (r#" s="1"><v>1</v>"#, Err(DATE)),
        (r#" s="2"><v>1</v>"#, Ok("1")),
        (r#" t="d"><v>2026-12-30</v>"#, Err(DATE)),
        (r#" t="s"><v>1</v>"#, Ok("text")),
        (r#" t="s"><v>2</v>"#, Err(UNREADABLE)),
        (r#" t="s"><v>-1</v>"#, Err(UNREADABLE)),
        (r#" t="str" s="1"><f>A1</f><v>a</v>"#, Ok("a")),
        (
            r#" t="inlineStr"><is><r><t>a</t></r><r><t>b</t></r></is>"#,
            Ok("ab"),
        ),
        (r#" t="b"><v>1</v>"#, Ok("true")),
        (r#" t="b"><v>x</v>"#, Err(UNREADABLE)),
        (r#" t="e"><v>#N/A</v>"#, Err(ERROR)),
        (r#" t="e">"#, Err(ERROR)),
        (r#" t="z"><v>1</v>"#, Err(UNREADABLE)),
        ("><v>x</v>", Err(UNREADABLE)),
    ] {
        let read = read_cells(&format!("<row><c{cell}</c></row>"), &shared);
        let value = value.map(str::to_owned);
        assert_eq!(read, Ok(vec![((0, 0), value)]), "{cell}");
    }
    for empty in [
        r#" s="1">"#,
        r#" t="s"><v/>"#,
        "><f>A1</f>",
        r#" t="d"><v> </v>"#,
    ] {
        let read = read_cells(&format!("<row><c{empty}</c></row>"), &shared);
        assert_eq!(read, Ok(Vec::new()), "{empty}");
    }
}
