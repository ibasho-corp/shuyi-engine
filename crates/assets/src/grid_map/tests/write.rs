//! Tests of [`MapText::write_back`]: Hello, Grid's stage, small hand-written
//! maps, and random edits of random maps.

use proptest::prelude::*;

use super::super::*;
use super::{FORMAT, Map, Thing, arb_map, terrain};
use crate::ron_text::{remove_entry, set_entry};

/// Hello, Grid's stage, as the example ships it.
const STAGE: &str = include_str!("../../../../../examples/hello-grid/files/stage.map");

/// Hello, Grid's features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Piece {
    Hero,
    Foe,
}

impl MapFeature for Piece {}

/// Hello, Grid's terrains, by id.
fn stage_terrain(id: &str) -> Option<u8> {
    ["floor", "wall", "goal"]
        .iter()
        .position(|&t| t == id)
        .and_then(|i| u8::try_from(i).ok())
}

const WALL: u8 = 1;

fn stage_format() -> MapText<u8, Piece> {
    MapText::new(MapFormat::new(&[DEFAULT_TILES], 64), stage_terrain)
}

fn read_stage(text: &str) -> GridMap<u8, Piece> {
    parse(
        "stage.map",
        text,
        &MapFormat::new(&[DEFAULT_TILES], 64),
        stage_terrain,
    )
    .unwrap_or_else(|e| panic!("{e:?}"))
}

/// The lines of `a` and `b` that differ, as `(line, a's, b's)`.
fn changed_lines<'a>(a: &'a str, b: &'a str) -> Vec<(usize, &'a str, &'a str)> {
    let (a, b): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
    assert_eq!(a.len(), b.len(), "the line count changed");
    (0..a.len())
        .filter(|&i| a[i] != b[i])
        .map(|i| (i + 1, a[i], b[i]))
        .collect()
}

#[test]
fn moving_the_hero_changes_only_the_features_line() {
    let mut map = read_stage(STAGE);
    let hero = map.features.remove(&Pos::new(1, 8)).unwrap();
    map.features.insert(Pos::new(2, 8), hero);
    let out = stage_format().write_back(STAGE, &map).unwrap();
    assert_eq!(
        changed_lines(STAGE, &out),
        [(
            7,
            "    features: { (1, 8): Hero, (9, 7): Foe },",
            "    features: { (9, 7): Foe, (2, 8): Hero },"
        )]
    );
    assert!(out.starts_with("// The stage, in the engine's `.map` format"));
    assert_eq!(read_stage(&out), map);
}

#[test]
fn a_wall_set_changes_only_its_row() {
    let mut map = read_stage(STAGE);
    let cells: Vec<u8> = map.tiles.cells().to_vec();
    let mut cells = cells;
    cells[12 + 2] = WALL;
    map.tiles = Grid::from_cells(12, 10, cells).unwrap();
    let out = stage_format().write_back(STAGE, &map).unwrap();
    assert_eq!(
        changed_lines(STAGE, &out),
        [(11, "#.........>#", "#.#.......>#")]
    );
    assert_eq!(read_stage(&out), map);
}

#[test]
fn the_stage_written_back_unchanged_is_the_same_text() {
    let map = read_stage(STAGE);
    assert_eq!(stage_format().write_back(STAGE, &map).unwrap(), STAGE);
    // The same with Windows line endings.
    let crlf = STAGE.replace('\n', "\r\n");
    assert_eq!(stage_format().write_back(&crlf, &map).unwrap(), crlf);
}

#[test]
fn two_characters_for_one_terrain_both_stay() {
    let source = "// Two floors.\n(\n  name: \"T\",\n  legend: { '.': \"plain\", ',': \"plain\", 'T': \"forest\" },\n)\n---\n.,,.\n,..,\n";
    let mut map: Map = super::parse_map(source).unwrap();
    // Plant a forest at (1, 1), a `.`: every `,` stays.
    let mut cells = map.tiles.cells().to_vec();
    cells[4 + 1] = 1;
    map.tiles = Grid::from_cells(4, 2, cells).unwrap();
    let out = text_format().write_back(source, &map).unwrap();
    assert_eq!(out, source.replace(",..,", ",T.,"));
    // And a plain where the forest was is the legend's first character.
    let mut back = map.clone();
    let mut cells = back.tiles.cells().to_vec();
    cells[4 + 1] = 0;
    back.tiles = Grid::from_cells(4, 2, cells).unwrap();
    let again = text_format().write_back(&out, &back).unwrap();
    assert_eq!(again, source.replace(",..,", ",,.,"));
}

fn text_format() -> MapText<u16, Thing> {
    MapText::new(FORMAT, terrain)
}

#[test]
fn a_terrain_with_no_character_is_an_error_at_its_tile() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n)\n---\n...\n...\n";
    let mut map: Map = super::parse_map(source).unwrap();
    let mut cells = map.tiles.cells().to_vec();
    cells[3 + 2] = 2;
    map.tiles = Grid::from_cells(3, 2, cells).unwrap();
    let error = text_format().write_back(source, &map).unwrap_err();
    assert_eq!(error, WriteError::NoCharacter { at: Pos::new(2, 1) });
    assert_eq!(
        error.to_string(),
        "tile (2, 1): its terrain has no character in the legend"
    );
    // With the water in the legend, it is written as its new entry.
    map.legend.names.insert('~', "water".to_owned());
    map.legend.terrains.insert('~', 2);
    let out = text_format().write_back(source, &map).unwrap();
    assert_eq!(
        out,
        "(\n  name: \"T\",\n  legend: { '.': \"plain\", '~': \"water\" },\n)\n---\n...\n..~\n"
    );
}

#[test]
fn a_source_that_doesnt_parse_is_an_error() {
    let map: Map = super::parse_map(&format!("{}..\n", super::HEADER)).unwrap();
    let error = text_format().write_back("(name: 1)", &map).unwrap_err();
    assert!(
        matches!(&error, WriteError::Parse(e) if !e.is_empty()),
        "{error:?}"
    );
    assert!(error.to_string().starts_with("the source doesn't parse:"));
}

#[test]
fn name_look_features_and_size_change_where_they_are() {
    let source = "// Top.\n(\n  name: \"T\", // the name\n  legend: { '.': \"plain\" },\n  // The looks.\n  look: (tiles: \"indoor\"),\n)\n---\n..\n..\n\n";
    let map: Map = super::parse_map(source).unwrap();
    let mut changed = map.clone();
    changed.name = "Renamed".to_owned();
    changed.look = MapLook::default();
    changed
        .features
        .insert(Pos::new(2, 0), Thing::Sign("Hi".to_owned()));
    changed.tiles = Grid::from_cells(3, 3, vec![0; 9]).unwrap();
    let out = text_format().write_back(source, &changed).unwrap();
    assert_eq!(
        out,
        "// Top.\n(\n  name: \"Renamed\", // the name\n  legend: { '.': \"plain\" },\n  // The looks.\n  look: (tiles:\"outdoor\"),\n  features: { (2, 0): Sign(\"Hi\") },\n)\n---\n...\n...\n...\n\n"
    );
    assert_eq!(super::parse_map(&out), Ok(changed.clone()));
    // The last feature taken out leaves the field, empty; a smaller map
    // drops its tiles.
    let mut smaller = changed;
    smaller.features.clear();
    smaller.tiles = Grid::from_cells(1, 1, vec![0]).unwrap();
    let out = text_format().write_back(&out, &smaller).unwrap();
    assert!(out.contains("  features: {},\n"), "{out}");
    assert!(out.ends_with(")\n---\n.\n\n"), "{out}");
    assert_eq!(super::parse_map(&out), Ok(smaller));
}

#[test]
fn an_emptied_features_map_keeps_its_comment() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: {\n    // The sign.\n    (0, 0): Sign(\"Hi\"),\n  },\n)\n---\n.\n";
    let mut map: Map = super::parse_map(source).unwrap();
    map.features.clear();
    let out = text_format().write_back(source, &map).unwrap();
    assert_eq!(
        out,
        "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: {\n    // The sign.\n  },\n)\n---\n.\n"
    );
    assert_eq!(super::parse_map(&out), Ok(map));
}

/// A map of `source`, one row of plain tiles, with `features`.
fn signs(source: &str, features: &[((i32, i32), &str)]) -> Map {
    let mut map: Map = super::parse_map(source).unwrap();
    map.features = features
        .iter()
        .map(|&((x, y), words)| (Pos::new(x, y), Thing::Sign(words.to_owned())))
        .collect();
    map
}

#[test]
fn a_key_is_found_by_the_value_it_reads_as() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: { (+0,0): Sign(\"A\"), (1, 0): Sign(\"B\") },\n)\n---\n..\n";
    // Taken out, though written `(+0,0)`.
    let map = signs(source, &[((1, 0), "B")]);
    let out = text_format().write_back(source, &map).unwrap();
    assert!(out.contains("features: { (1, 0): Sign(\"B\") },"), "{out}");
    // Changed where it is, as it is written.
    let map = signs(source, &[((0, 0), "C"), ((1, 0), "B")]);
    let out = text_format().write_back(source, &map).unwrap();
    assert!(out.contains("{ (+0,0): Sign(\"C\"), (1, 0)"), "{out}");
    // Moved, though its old place is written in hexadecimal.
    let hex = format!("{}..\n", source.replace("(1, 0)", "(0x1, 0)"));
    let moved = signs(&hex, &[((0, 0), "A"), ((0, 1), "B")]);
    let out = text_format().write_back(&hex, &moved).unwrap();
    assert!(
        out.contains("{ (+0,0): Sign(\"A\"), (0, 1): Sign(\"B\") }"),
        "{out}"
    );
}

#[test]
fn a_source_with_a_key_written_twice_doesnt_parse() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: { (0,0): Sign(\"A\"), (0, 0): Sign(\"A\") },\n)\n---\n..\n";
    let once = source.replace(", (0, 0): Sign(\"A\")", "");
    let Err(WriteError::Parse(errors)) = text_format().write_back(source, &signs(&once, &[]))
    else {
        panic!("a repeated key is a parse error");
    };
    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (Some(4), Some(33)));
    assert_eq!(errors[0].code, Some(crate::error::codes::DUPLICATE));
}

#[test]
fn a_key_spelled_two_ways_goes_every_time() {
    // Keys are compared as written, so the parser reads this one.
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: { (0,0): Sign(\"A\"), (+0, 0): Sign(\"A\") },\n)\n---\n..\n";
    let out = text_format()
        .write_back(source, &signs(source, &[]))
        .unwrap();
    assert!(out.contains("features: {},"), "{out}");
    let changed = signs(source, &[((0, 0), "B")]);
    let out = text_format().write_back(source, &changed).unwrap();
    assert_eq!(super::parse_map(&out), Ok(changed));
    assert_eq!(out.matches("Sign").count(), 1, "{out}");
}

#[test]
fn a_moved_features_comment_stays_where_it_was() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: {\n    (0, 0): Sign(\"A\"), // The start.\n  },\n)\n---\n..\n";
    let moved = signs(source, &[((1, 0), "A")]);
    let out = text_format().write_back(source, &moved).unwrap();
    assert_eq!(
        out,
        "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: {\n    // The start.\n    (1, 0): Sign(\"A\"),\n  },\n)\n---\n..\n"
    );
    // After any other white space `ron` reads (a tab, a form feed, U+0085,
    // U+200E, U+2028…), the entry taken out with nothing in its place
    // (3823).
    let blanks = [
        "\t", "\u{b}", "\u{c}", "\u{85}", "\u{200E}", "\u{200F}", "\u{2028}", "\u{2029}",
    ];
    for blank in blanks {
        let spaced = source.replace("), // The start.", &format!("),{blank}// The start."));
        let out = text_format()
            .write_back(&spaced, &signs(&spaced, &[]))
            .unwrap();
        assert!(
            out.contains("  features: {\n    // The start.\n  },\n"),
            "{blank:?}: {out:?}"
        );
        // And with it before the entry on its line: the comment is kept at
        // the entry's indentation, the character in it.
        let before = source.replace("    (0, 0)", &format!("    {blank}(0, 0)"));
        let out = text_format()
            .write_back(&before, &signs(&before, &[]))
            .unwrap();
        assert!(
            out.contains(&format!(
                "  features: {{\n    {blank}// The start.\n  }},\n"
            )),
            "{blank:?}: {out:?}"
        );
    }
    // A comma on the next line, the comment after it.
    let next = source.replace("), // The start.", ")\n    , // The start.");
    let out = text_format().write_back(&next, &signs(&next, &[])).unwrap();
    assert!(
        out.contains("  features: {\n    // The start.\n  },\n"),
        "{out:?}"
    );
    // Two spaces before it.
    let wide = source.replace("), // The start.", "),  // The start.");
    let out = text_format().write_back(&wide, &signs(&wide, &[])).unwrap();
    assert!(
        out.contains("  features: {\n    // The start.\n  },\n"),
        "{out:?}"
    );
    // A comment before a next-line comma, and one after it: both stay.
    let both = source.replace("), // The start.", ") // First.\n    , // Second.");
    let out = text_format().write_back(&both, &signs(&both, &[])).unwrap();
    assert!(
        out.contains("// First.") && out.contains("// Second."),
        "{out:?}"
    );
    assert_eq!(super::parse_map(&out), Ok(signs(&both, &[])));
    // An entry that shares its line keeps the comment on the line.
    let shared = source.replace(
        "(0, 0): Sign(\"A\"), // The start.",
        "(0, 0): Sign(\"A\"), (1, 0): Sign(\"B\"), // The start.",
    );
    let out = text_format()
        .write_back(&shared, &signs(&shared, &[((0, 0), "A")]))
        .unwrap();
    assert_eq!(out, source);
    // A comment on a one-line map's line is the field's: it stays as it is.
    let one_line = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: { (0, 0): Sign(\"A\") }, // The start.\n)\n---\n..\n";
    let out = text_format().write_back(one_line, &moved).unwrap();
    assert!(
        out.contains("{ (1, 0): Sign(\"A\") }, // The start.\n"),
        "{out}"
    );
}

#[test]
fn an_edit_that_would_take_a_comment_out_writes_nothing() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n  features: { (0, 0): /* kept */ Sign(\"A\") },\n)\n---\n..\n";
    let moved = signs(source, &[((1, 0), "A")]);
    let error = text_format().write_back(source, &moved).unwrap_err();
    assert_eq!(error, WriteError::CommentLost("/* kept */".to_owned()));
    assert_eq!(
        error.to_string(),
        "an edit would take out the comment `/* kept */`"
    );
    // A `//` in a string, a raw string or a character is no comment.
    let strings = "(\n  name: \"a // b\",\n  legend: { '/': \"plain\" },\n  features: { (0, 0): Sign(r#\"/* c */\"#) },\n)\n---\n//\n";
    let map = signs(strings, &[]);
    let out = text_format().write_back(strings, &map).unwrap();
    assert!(out.contains("features: {},"), "{out}");
}

#[test]
fn comments_are_found_outside_strings_and_characters() {
    use super::super::write::{comma_after_comments, comments};
    assert_eq!(comments("(a: \"x \\\" // y\") // z"), ["// z"]);
    assert_eq!(comments("('\\'', '/') // c\r\n"), ["// c"]);
    assert_eq!(
        comments("/* a /* b */ c */ d /* e */"),
        ["/* a /* b */ c */", "/* e */"]
    );
    assert_eq!(comments("r##\"x \"# // y\"## // z"), ["// z"]);
    assert_eq!(comments("r\"a\" // b"), ["// b"]);
    assert_eq!(comments("r#x // a"), ["// a"]);
    assert_eq!(comments("é // ü\n// v"), ["// ü", "// v"]);
    assert_eq!(comments("/* open"), ["/* open"]);
    assert_eq!(comments("\"open // x"), Vec::<&str>::new());
    assert_eq!(comments("r#\"open // x"), Vec::<&str>::new());
    assert!(comma_after_comments("// a\n  , b"));
    assert!(comma_after_comments("/* a */ /* b */,"));
    assert!(!comma_after_comments(", b"));
    assert!(!comma_after_comments("// a\n }"));
    assert!(!comma_after_comments("// a"));
}

#[test]
fn a_last_row_ending_in_a_bare_carriage_return_can_grow() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\" },\n)\n---\n..\n..\r";
    let map: Map = super::parse_map(source).unwrap();
    assert_eq!(text_format().write_back(source, &map).unwrap(), source);
    let mut taller = map;
    taller.tiles = Grid::from_cells(2, 3, vec![0; 6]).unwrap();
    let out = text_format().write_back(source, &taller).unwrap();
    assert!(out.ends_with("---\n..\n..\n..\r"), "{out:?}");
}

#[test]
fn a_row_ending_in_a_carriage_return_tile_ends_with_crlf() {
    let legend = "(\n  name: \"T\",\n  legend: { '.': \"plain\", '\\r': \"forest\" },\n)\n---\n";
    let source = format!("{legend}..\n..");
    let map: Map = super::parse_map(&source).unwrap();
    // A forest put last on each row, the last one with no line end.
    let mut changed = map;
    changed.tiles = Grid::from_cells(2, 2, vec![0, 1, 0, 1]).unwrap();
    let out = text_format().write_back(&source, &changed).unwrap();
    assert_eq!(out, format!("{legend}.\r\r\n.\r\r"));
    // Written back unchanged, a bare `\r` at the file's end stays bare.
    let bare = format!("{legend}..\n.\r\r");
    let map: Map = super::parse_map(&bare).unwrap();
    assert_eq!(text_format().write_back(&bare, &map).unwrap(), bare);
    // Shrunk to a row ending in one: it ends as the old last row did, bare,
    // with the `\r` that keeps its tile.
    let crlf = format!("{legend}.\r\r\n..");
    let mut shrunk: Map = super::parse_map(&crlf).unwrap();
    shrunk.tiles = Grid::from_cells(2, 1, vec![0, 1]).unwrap();
    let out = text_format().write_back(&crlf, &shrunk).unwrap();
    assert_eq!(out, format!("{legend}.\r\r"));
    // And with a line end, where the old last row had one.
    let ended = format!("{legend}.\r\r\n..\n");
    let out = text_format().write_back(&ended, &shrunk).unwrap();
    assert_eq!(out, format!("{legend}.\r\r\n"));
}

#[test]
fn a_carriage_return_tile_stays_a_tile() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\", '\\r': \"forest\" },\n)\n---\n.\r\r\n.\r\r\n";
    let map: Map = super::parse_map(source).unwrap();
    assert_eq!(map.tiles.width(), 2);
    assert_eq!(text_format().write_back(source, &map).unwrap(), source);
}

#[test]
fn a_map_the_text_wouldnt_read_as_is_an_error() {
    let source = "(\n  name: \"T\",\n  legend: { '.': \"plain\", ',': \"plain\" },\n)\n---\n.,\n";
    // Its legend says plain for `,` and means a forest.
    let mut map: Map = super::parse_map(source).unwrap();
    map.legend.terrains.insert(',', 1);
    map.tiles = Grid::from_cells(2, 1, vec![0, 1]).unwrap();
    let error = text_format().write_back(source, &map).unwrap_err();
    assert_eq!(error, WriteError::Mismatch);
    assert!(error.to_string().contains("names and terrains disagree"));
    // A feature off the map.
    let off = signs(source, &[((5, 5), "A")]);
    let error = text_format().write_back(source, &off).unwrap_err();
    assert!(
        matches!(&error, WriteError::Invalid(e) if !e.is_empty()),
        "{error:?}"
    );
    assert!(
        error
            .to_string()
            .starts_with("the map isn't one the format holds:")
    );
}

#[test]
fn a_last_row_with_no_line_end_keeps_none() {
    let source =
        "(\n  name: \"T\",\n  legend: { '.': \"plain\", 'T': \"forest\" },\n)\n---\n..\n..";
    let map: Map = super::parse_map(source).unwrap();
    let mut taller = map.clone();
    taller.tiles = Grid::from_cells(2, 3, vec![0, 0, 0, 0, 1, 1]).unwrap();
    let out = text_format().write_back(source, &taller).unwrap();
    assert!(out.ends_with("---\n..\n..\nTT"), "{out:?}");
    assert_eq!(super::parse_map(&out), Ok(taller));
}

#[test]
fn an_entry_is_matched_by_its_key_never_in_a_string_or_a_comment() {
    let text = "{ /* (1, 8): x */ \"(1, 8)\": A, (1, 8): B }";
    assert_eq!(
        set_entry(text, &[], "(1,8)", "C").unwrap(),
        "{ /* (1, 8): x */ \"(1, 8)\": A, (1, 8): C }"
    );
    assert_eq!(
        set_entry("{ (0, 0): A }", &[], "(1,8)", "C").unwrap(),
        "{ (0, 0): A, (1,8): C }"
    );
    assert_eq!(
        remove_entry("{ (1, 8): Hero, (9, 7): Foe }", &[], "(9,7)").unwrap(),
        "{ (1, 8): Hero }"
    );
    assert_eq!(
        remove_entry("{ (1, 8): Hero, }", &[], "(1, 8)").unwrap(),
        "{ }"
    );
}

/// `map`'s header written across lines, with comments around and in it,
/// as an author writes one; its tiles as [`print`] writes them.
fn authored(map: &Map) -> String {
    let header = Header {
        name: map.name.clone(),
        legend: map.legend.names.clone(),
        features: map
            .features
            .iter()
            .map(|(p, f)| ((p.x, p.y), f.clone()))
            .collect(),
        look: map.look.clone(),
    };
    let pretty =
        crate::ron::to_string_pretty(&header, crate::ron::pretty_config()).unwrap_or_default();
    let pretty = pretty.replacen("(\n", "(\n    // In the header.\n", 1);
    let printed = print(map).unwrap_or_default();
    // The separator line, not a `---` in the map's name.
    let tiles = &printed[printed.find("\n---\n").map_or(0, |at| at + 1)..];
    format!("// Above the header.\n{pretty}\n// Under it.\n{tiles}\n")
}

const COMMENTS: [&str; 3] = [
    "// Above the header.",
    "    // In the header.",
    "// Under it.",
];

proptest! {
    /// A map written back into its own text is that text.
    #[test]
    fn writing_back_what_was_read_changes_nothing(map in arb_map()) {
        let source = authored(&map);
        let read = super::parse_map(&source);
        prop_assert_eq!(read.as_ref(), Ok(&map));
        prop_assert_eq!(text_format().write_back(&source, &map), Ok(source));
    }

    /// Any map written into any other's text reads back as itself, and
    /// every comment of the text stays.
    #[test]
    fn writing_back_another_map_gives_that_map(from in arb_map(), to in arb_map()) {
        let source = authored(&from);
        let out = text_format().write_back(&source, &to);
        prop_assert!(out.is_ok(), "{:?}", out);
        let out = out.unwrap_or_default();
        prop_assert_eq!(super::parse_map(&out), Ok(to));
        for comment in COMMENTS {
            prop_assert!(out.lines().any(|l| l == comment), "{} lost:\n{}", comment, out);
        }
    }

    /// Random text never panics: it is an error, or a map.
    #[test]
    fn random_text_never_panics(text in "(\\PC|\n){0,80}", tail in "[.T~\n-]{0,20}", map in arb_map()) {
        let _ = text_format().write_back(&text, &map);
        let _ = text_format().write_back(&format!("{text}\n---\n{tail}"), &map);
    }
}
