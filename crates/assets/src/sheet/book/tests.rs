use super::super::tests::{ods, ods_content, xlsx_parts, zip_parts, zipped};
use super::*;

/// Cells, each with where it is.
pub(super) type At = Vec<((u32, u32), Value)>;

/// Cells with room for `left` bytes of text and `max` cells.
pub(super) fn room(left: u64, max: usize) -> Cells {
    Cells {
        kept: Values::new(),
        left,
        max,
    }
}

#[test]
fn a_zips_files_are_unpacked_up_to_a_limit_together() {
    let zip = zipped(&[("a", &[b'a'; 600]), ("b", &[b'b'; 400]), ("c", b"\xff")]);
    let both = |left| {
        let mut files = Files::open(&zip, left)?;
        Ok((files.need("a")?.len(), files.need("B")?.len()))
    };
    assert_eq!(both(1000), Ok((600, 400)));
    let too_big = Refused::TooBig("the workbook unpacks to more than is read");
    assert_eq!(both(999), Err(too_big));

    let mut files = Files::open(&zip, 1000).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(files.read("d"), Ok(None));
    assert_eq!(files.need("d"), Err(bad("it has no `d`")));
    assert_eq!(files.need("c"), Err(bad("`c` is not UTF-8")));
}

#[test]
fn the_mimetype_says_which_format_it_is() {
    let row = r#"<table:table-row><table:table-cell office:value-type="float" office:value="1"/></table:table-row>"#;
    let sheet = read(&ods(&ods_content(row)), "").map(|s| (s.name, s.cells));
    let one = Values::from([((0, 0), Ok("1".to_owned()))]);
    assert_eq!(sheet, Ok(("Items".to_owned(), one.clone())));

    let mut parts = xlsx_parts(&[("Prices", "<row><c><v>1</v></c></row>")]);
    parts.push(("mimetype".to_owned(), "another".to_owned()));
    let sheet = read(&zip_parts(&parts), "").map(|s| (s.name, s.cells));
    assert_eq!(sheet, Ok(("Prices".to_owned(), one)));
}

#[test]
fn a_number_is_the_shortest_text_that_reads_back_to_it() {
    for (text, read) in [
        ("3", "3"),
        (" 3.0 ", "3"),
        ("1E3", "1000"),
        ("-0.10", "-0.1"),
        ("0.30000000000000004", "0.30000000000000004"),
    ] {
        assert_eq!(number(text), Ok(read.to_owned()));
    }
    for text in ["NaN", "inf", "1e999", "a", ""] {
        assert_eq!(number(text), Err(UNREADABLE), "{text}");
    }
}

#[test]
fn a_bool_is_a_digit_or_a_word() {
    for (text, read) in [
        ("1", "true"),
        ("true", "true"),
        ("0", "false"),
        ("false", "false"),
    ] {
        assert_eq!(boolean(text), Ok(read.to_owned()));
    }
    assert_eq!(boolean("2"), Err(UNREADABLE));
}

#[test]
fn a_sheets_cells_are_kept_up_to_both_limits() {
    let text = Ok(" abc ".to_owned());
    let mut cells = room(3, 9);
    assert_eq!(cells.keep((0, 0), &text), Ok(()));
    assert_eq!(cells.kept, [((0, 0), Ok("abc".to_owned()))].into());
    assert_eq!(cells.keep((0, 1), &text), Err(TOO_MUCH));

    let mut cells = room(99, 2);
    for value in [&text, &Err(ERROR), &Ok(" ".to_owned())] {
        let at = (0, u32::try_from(cells.kept.len()).unwrap_or(0));
        assert_eq!(cells.keep(at, value), Ok(()));
    }
    assert_eq!(cells.kept.len(), 2);
    assert_eq!(cells.keep((0, 2), &text), Err(TOO_MUCH));
}
