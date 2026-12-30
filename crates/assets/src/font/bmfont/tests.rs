//! The `BMFont` reader's tests: each tag it reads, quoted values, the pairs
//! it drops, and each file it refuses, naming the line.
use super::*;
use crate::format::builtin_tests::{TINY_FNT, bundle, tiny_font_files};

/// The font in `source`, read alone (its pages unread), or its errors as
/// shown.
fn read(source: &str) -> Result<ProportionalFont, Vec<String>> {
    parse("a.fnt", source)
        .map(|(font, _)| font)
        .map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

/// The errors of `source`.
fn refused(source: &str) -> Vec<String> {
    read(source).err().unwrap_or_default()
}

/// A font of one page `a.png` with `lines` after its `common` line.
fn with(lines: &str) -> String {
    format!("info face=x\ncommon lineHeight=10 base=8 pages=1\npage id=0 file=a.png\n{lines}")
}

#[test]
fn each_tag_it_reads_is_read() {
    let font = read(TINY_FNT).unwrap();
    assert_eq!((font.line_height, font.baseline), (8, 7));
    assert_eq!(font.pages, ["tiny_0.png", "tiny_1.png"]);
    let v = Glyph::new(
        0,
        ImageRect {
            x: 6,
            y: 0,
            w: 5,
            h: 7,
        },
        6,
    );
    assert_eq!(font.glyphs.get(&'V'), Some(&v));
    assert_eq!(font.glyphs[&'Ж'].offset, (0, 1));
    assert_eq!(font.glyphs[&'Ж'].page, 1);
    assert_eq!(font.kerning.get(&('A', 'V')), Some(&-1));
    // Each glyph's line, for the errors of its page.
    let (_, lines) = parse("a.fnt", TINY_FNT).unwrap();
    assert_eq!(lines.get(&'A'), Some(&7));
}

#[test]
fn a_quoted_value_may_hold_spaces_and_equals_signs() {
    let font = read(
        "info face=\"A Font = Nice\" size=8\ncommon lineHeight=9 base=7 pages=1\n\
         page id=0 file=\"my pages/a 0.png\"\n",
    )
    .unwrap();
    assert_eq!(font.pages, ["my pages/a 0.png"]);
    assert_eq!(
        split("page id=0 file=\"a b\"  x=1"),
        Ok(("page", vec![("id", "0"), ("file", "a b"), ("x", "1")]))
    );
    assert_eq!(split("chars"), Ok(("chars", vec![])));
    assert_eq!(
        split("page file=\"a"),
        Err("the value of file has no closing quote".to_owned())
    );
    assert_eq!(
        split("page id 0"),
        Err("\"id\" is not a key=value pair".to_owned())
    );
}

#[test]
fn other_tags_and_keys_are_skipped_and_a_page_count_defaults_to_one() {
    let font = read(
        "info face=x\r\ncommon lineHeight=4 base=4 scaleW=8 alphaChnl=1\r\npage id=0 file=a.png\r\n\
         chars count=1\r\nchar id=97 x=0 y=0 width=1 height=1 xoffset=-1 yoffset=2 xadvance=2 \
         chnl=15 letter=\"a\"\r\nwhatever is=here\r\n",
    )
    .unwrap();
    assert_eq!(font.pages.len(), 1);
    // No `page` key: page 0.
    assert_eq!(font.glyphs[&'a'].page, 0);
    assert_eq!(font.glyphs[&'a'].offset, (-1, 2));
}

#[test]
fn a_kerning_pair_naming_no_glyph_is_dropped() {
    let font = read(&with(
        "char id=65 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=1\n\
         kerning first=65 second=65 amount=1\n\
         kerning first=65 second=66 amount=1\n\
         kerning first=-1 second=65 amount=1\n\
         kerning first=65 second=55296 amount=1\n",
    ))
    .unwrap();
    assert_eq!(font.kerning, BTreeMap::from([(('A', 'A'), 1)]));
}

#[test]
fn each_file_it_refuses_names_the_line() {
    let char_line = |rest: &str| {
        with(&format!(
            "char x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=1 {rest}\n"
        ))
    };
    assert_eq!(
        refused("info face=x\ncommon lineHeight=8 base=7 packed=1\n")[0],
        "a.fnt:2: packed=1: its glyphs are packed into the pages' colour channels, which the \
         engine doesn't read; export the text form (in BMFont's export options, the file format \
         \"Text\"), with packing off"
    );
    assert_eq!(
        refused(&char_line("id=55296")),
        ["a.fnt:4: id=55296 is not a Unicode scalar value"]
    );
    assert_eq!(
        refused(&char_line("id=-1")),
        ["a.fnt:4: id=-1 doesn't fit: it is out of range"]
    );
    assert_eq!(
        refused(&char_line("id=65 page=1")),
        ["a.fnt:4: 'A' (U+0041) is on page 1, past the 1 page(s) common names"]
    );
    assert_eq!(
        refused(&with("page id=1 file=b.png\n")),
        ["a.fnt:4: page 1 is past the 1 page(s) common names"]
    );
    assert_eq!(
        refused("common lineHeight=8 base=7 pages=2\npage id=0 file=a.png\n"),
        ["a.fnt:1: page 1 has no page line"]
    );
    assert_eq!(
        refused("common lineHeight=70000 base=7\npage id=0 file=a.png\n"),
        [
            "a.fnt:1: lineHeight=70000 doesn't fit: it is out of range",
            "a.fnt: it has no common line"
        ]
    );
    assert_eq!(
        refused(&char_line("id=65 xoffset=40000")),
        ["a.fnt:4: xoffset=40000 doesn't fit: it is out of range"]
    );
    assert_eq!(
        refused(&char_line("id=six")),
        ["a.fnt:4: id=six is not a whole number"]
    );
    assert_eq!(refused(&with("char id=65 x=0\n")), ["a.fnt:4: it has no y"]);
    assert_eq!(
        refused(&with(
            "char id=65 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=1\n\
             char id=65 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=1\n"
        )),
        ["a.fnt:5: a second char line for 'A' (U+0041)"]
    );
    assert_eq!(
        refused(&with("page id=0 file=b.png\ncommon lineHeight=1 base=1\n")),
        ["a.fnt:4: a second page 0", "a.fnt:5: a second common line"]
    );
    assert_eq!(
        refused(&with("page file=b.png\npage id=2\n")),
        ["a.fnt:4: it has no id", "a.fnt:5: it has no file"]
    );
    assert_eq!(refused("info face=x\n"), ["a.fnt: it has no common line"]);
    let legacy = "info face=x charset=\"ANSI\" unicode=0\ncommon lineHeight=8 base=7\npage id=0 file=a.png\n";
    assert_eq!(
        refused(legacy),
        [
            "a.fnt:1: unicode=0: its ids are codes of the charset \"ANSI\", not Unicode; export \
             it with Unicode on"
        ]
    );
    // A file that doesn't say is read as Unicode, as BMFont writes it.
    assert!(read(&with("")).is_ok());
}

#[test]
fn the_binary_and_xml_forms_are_refused_with_what_to_do() {
    let file = AssetPath::new("fonts/a.fnt");
    let shown = |bytes: &[u8]| {
        BmFont::default()
            .decode(&file, bytes, &DecodeCx::new())
            .unwrap_err()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    let text = "export the text form (in BMFont's export options, the file format \"Text\")";
    assert_eq!(
        shown(b"BMF\x03\xff\xfe"),
        [format!(
            "fonts/a.fnt: a BMFont file in the binary form: {text}"
        )]
    );
    let xml = format!("a BMFont file in the XML form: {text}");
    assert_eq!(
        shown(b"<?xml version=\"1.0\"?>\n<font>"),
        [format!("fonts/a.fnt: {xml}")]
    );
    assert_eq!(
        shown(b"\xef\xbb\xbf  <font>"),
        [format!("fonts/a.fnt: {xml}")]
    );
    // Neither is sniffed as the text form; a byte order mark before it is.
    let format = BmFont::default();
    assert!(!format.sniff(b"BMF\x03"));
    assert!(!format.sniff(b"<?xml"));
    assert!(format.sniff(b"\xef\xbb\xbfinfo face=x"));
}

#[test]
fn a_bmfont_reads_its_pages_beside_it_and_names_a_glyphs_line() {
    let files = bundle(tiny_font_files());
    let file = AssetPath::in_bundle(files, "fonts/tiny.fnt");
    let cx = DecodeCx::in_bundle(files);
    let font = BmFont::default().decode(&file, TINY_FNT.as_bytes(), &cx);
    assert_eq!(font.map(|f| f.glyphs.len()), Ok(4));
    let wide = TINY_FNT.replace("x=6  y=0  width=5", "x=6  y=0  width=50");
    let errors = BmFont::default()
        .decode(&file, wide.as_bytes(), &cx)
        .unwrap_err();
    assert_eq!(errors[0].line, Some(8));
}
