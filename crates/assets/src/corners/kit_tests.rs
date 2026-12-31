//! The sheets cut from bought kits: a Tiled tileset (`.tsx`), a patch and
//! a quarter kit, each against a sheet built by hand from its layout.

use super::recipe::{self, Make};
use super::*;
use crate::tiled_tileset::{self as tsx, SetKind as Kind};

use core::fmt::Write as _;

use proptest::prelude::*;

/// A tile's side in these kits.
const N: u32 = 4;

/// `v`, a byte.
fn byte(v: u32) -> u8 {
    u8::try_from(v).unwrap()
}

/// A sheet of `size` pictures, mix `m`'s pixel `(x, y)` `pixel(m, x, y)`,
/// mix 0's clear.
fn by_hand(size: (u32, u32), pixel: impl Fn(u8, u32, u32) -> [u8; 4]) -> Image {
    let mut sheet = Image::filled(size.0 * 8, size.1 * 2, [0; 4]);
    for m in 1..16u8 {
        let at = sheet_rect((0, 0), size, m);
        for y in 0..size.1 {
            for x in 0..size.0 {
                put(&mut sheet, (at.x + x, at.y + y), pixel(m, x, y));
            }
        }
    }
    sheet
}

/// The sheet the recipe `text` makes, its files from `text_of` and
/// `picture`.
fn made(
    text: &str,
    text_of: impl Fn(&str) -> Result<String, String>,
    picture: impl Fn(&str) -> Result<Image, String>,
) -> Result<Image, String> {
    let recipe = recipe::parse("w.corners.ron", text).map_err(|e| e.to_string())?;
    recipe.sheet_reading(text_of, picture)
}

/// No text files.
fn no_text(_: &str) -> Result<String, String> {
    Err("no such file".to_owned())
}

#[test]
fn every_recipe_in_the_module_docs_is_read() {
    let mut docs = String::new();
    for line in include_str!("recipe.rs").lines() {
        if let Some(line) = line.strip_prefix("//!") {
            writeln!(docs, "{}", line.strip_prefix(' ').unwrap_or(line)).unwrap();
        }
    }
    let blocks: Vec<&str> = docs
        .split("```ron\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap())
        .collect();
    assert_eq!(blocks.len(), 5);
    for block in blocks {
        assert!(recipe::parse("doc.corners.ron", block).is_ok(), "{block}");
    }
}

// The .tsx reader.

#[test]
fn tags_are_read_with_their_parents_and_lines() {
    let xml = "<?xml version=\"1.0\"?>\n<!-- a <comment> with > in it -->\n\
               <a x=\"1\" y='two &amp; &lt;3&gt;'>\n  <b/>\n  <c z=\"a>b\"></c>\n</a><d/>";
    let tags = tsx::tags(xml).unwrap();
    let names: Vec<_> = tags
        .iter()
        .map(|t| (t.name.as_str(), &*t.parent, t.line))
        .collect();
    assert_eq!(
        names,
        [("a", "", 3), ("b", "a", 4), ("c", "a", 5), ("d", "", 6)]
    );
    assert_eq!(tags[0].get("y"), Some("two & <3>"));
    assert_eq!(tags[2].get("z"), Some("a>b"));
    assert_eq!(tags[1].get("x"), None);
    // A skip ends past its whole `-->`, `?>` or `]]>`: a `<` just before
    // one is still skipped.
    for xml in ["<!--<a--><b/>", "<?<a?><b/>", "<![CDATA[<a]]><b/>"] {
        let names: Vec<_> = tsx::tags(xml)
            .unwrap()
            .into_iter()
            .map(|t| t.name)
            .collect();
        assert_eq!(names, ["b"], "{xml}");
    }
    // A tag or a skip over several lines moves the lines after it.
    let xml = "<a\n x=\"1\"/><b/>\n<!-- one\ntwo --><c/>";
    let lines: Vec<_> = tsx::tags(xml).unwrap().iter().map(|t| t.line).collect();
    assert_eq!(lines, [1, 2, 4]);
}

#[test]
fn entities_are_written_out_once() {
    assert_eq!(tsx::unescape("&quot;&apos;&#65;&#x42;&#X43;"), "\"'ABC");
    // `&amp;lt;` is the text `&lt;`, and an unknown entity stays.
    assert_eq!(tsx::unescape("&amp;lt; &nbsp; & a"), "&lt; &nbsp; & a");
    // Numbered ones with leading zeroes, as XML allows; past `char`, text.
    assert_eq!(tsx::unescape("tiles&#x0000002e;png"), "tiles.png");
    assert_eq!(tsx::unescape("&#000065;&#x10FFFF;"), "A\u{10FFFF}");
    assert_eq!(
        tsx::unescape("&#x110000;&#99999999999;"),
        "&#x110000;&#99999999999;"
    );
    // A million `&`s with no `;` are read in linear time, not quadratic.
    let many = "&".repeat(1_000_000);
    assert_eq!(tsx::unescape(&many), many);
}

#[test]
fn a_bad_tag_says_its_line() {
    let line = |xml: &str| tsx::tags(xml).unwrap_err().line;
    assert_eq!(line("<a>\n<b x=1/>"), Some(2));
    assert_eq!(line("\n\n<a x=\"1"), Some(3));
    assert_eq!(line("<!-- open"), Some(1));
    let e = tsx::tags("<a x=1>").unwrap_err();
    assert_eq!(e.in_file("k.tsx"), "k.tsx:1: <a>'s x isn't `x=\"…\"`");
}

/// The two spellings' corners: terrain 1 (`Soil & sand`) at mix `m`'s
/// corners, terrain 0 (grass) at the others.
fn corners(m: u8, soil: usize, grass: usize) -> [usize; 4] {
    [8, 4, 2, 1].map(|bit| if m & bit == 0 { grass } else { soil })
}

/// Each tile of the farm kit: its id and corners, in the file's order, in
/// terrain numbers from 0 (grass, soil, water; `None` for none).
fn farm_tiles() -> Vec<(u32, [Option<usize>; 4])> {
    let mut tiles: Vec<_> = (0..16u8)
        .map(|m| (u32::from(m) * 7 % 16, corners(m, 1, 0).map(Some)))
        .collect();
    // A second all-soil tile; soil and water at mix 8; soil with two
    // others; soil and nothing at mix 1.
    tiles.push((16, [Some(1); 4]));
    tiles.push((17, [Some(1), Some(2), Some(2), Some(2)]));
    tiles.push((18, [Some(1), Some(2), Some(0), Some(1)]));
    tiles.push((19, [None, None, None, Some(1)]));
    tiles
}

const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
    <tileset version=\"1.2\" name=\"farm\" tilewidth=\"4\" tileheight=\"4\" spacing=\"2\" margin=\"1\" \
    tilecount=\"20\" columns=\"5\">\n <image source=\"farm.png\" trans=\"ff00ff\" width=\"30\" height=\"24\"/>\n";

/// The farm kit as older Tiled writes it: terrains and each tile's
/// `terrain`.
fn older_tsx() -> String {
    let mut xml = HEADER.to_owned();
    xml.push_str(" <terraintypes>\n  <terrain name=\"grass\" tile=\"0\"/>\n");
    xml.push_str("  <terrain name=\"Soil &amp; sand\" tile=\"15\"/>\n");
    xml.push_str("  <terrain name=\"water\" tile=\"16\"/>\n </terraintypes>\n");
    for (id, corners) in farm_tiles() {
        let corners = corners.map(|c| c.map_or(String::new(), |c| c.to_string()));
        let terrain = corners.join(",");
        writeln!(xml, "  <tile id=\"{id}\" terrain=\"{terrain}\"/>").unwrap();
    }
    xml.push_str("</tileset>\n");
    xml
}

/// The farm kit as newer Tiled writes it: a Wang set of corners, after a
/// set of edges.
fn wang_tsx() -> String {
    let mut xml = HEADER.to_owned();
    xml.push_str(" <wangsets>\n  <wangset name=\"Paths\" type=\"edge\" tile=\"-1\">\n");
    xml.push_str("   <wangcolor name=\"road\" color=\"#ff0000\" tile=\"-1\" probability=\"1\"/>\n");
    xml.push_str("   <wangtile tileid=\"3\" wangid=\"1,0,1,0,0,0,0,0\"/>\n  </wangset>\n");
    xml.push_str("  <wangset name=\"Farm\" type=\"corner\" tile=\"-1\">\n");
    for name in ["grass", "Soil &amp; sand", "water"] {
        let colour = "color=\"#00ff00\" tile=\"-1\" probability=\"1\"";
        writeln!(xml, "   <wangcolor name=\"{name}\" {colour}/>").unwrap();
    }
    for (id, corners) in farm_tiles() {
        // From 1, 0 for none; top, top-right, …, top-left.
        let [tl, tr, bl, br] = corners.map(|c| c.map_or(0, |c| c + 1));
        let wangid = format!("0,{tr},0,{br},0,{bl},0,{tl}");
        writeln!(xml, "   <wangtile tileid=\"{id}\" wangid=\"{wangid}\"/>").unwrap();
    }
    xml.push_str("  </wangset>\n </wangsets>\n</tileset>\n");
    xml
}

#[test]
fn both_spellings_read_the_same_corners() {
    let older = tsx::parse(&older_tsx()).unwrap();
    let wang = tsx::parse(&wang_tsx()).unwrap();
    assert_eq!((older.tile, older.margin, older.spacing), ((4, 4), 1, 2));
    assert_eq!((older.columns, older.clear), (Some(5), Some([255, 0, 255])));
    assert_eq!(older.image, "farm.png");
    let soil = "Soil & sand";
    assert_eq!(older.sets[0].names, ["grass", soil, "water"]);
    assert_eq!(older.sets[0].kind, Kind::Terrains);
    assert_eq!(
        wang.sets[0].kind,
        Kind::Other("Paths".into(), "edge".into())
    );
    assert_eq!(wang.sets[1].kind, Kind::Corner("Farm".into()));
    assert_eq!(older.sets[0].tiles, wang.sets[1].tiles);
    for read in [&older, &wang] {
        let mixes = read.mixes(soil, None).unwrap();
        // Mix 8: its grass tile, then its water one; 18 has two others.
        assert_eq!(mixes[8], [8 * 7 % 16, 17]);
        assert_eq!(mixes[15], [15 * 7 % 16, 16]);
        assert_eq!(mixes[1], [7, 19]);
        assert_eq!(mixes[0], Vec::<u32>::new());
        let grass = read.mixes(soil, Some("grass")).unwrap();
        assert_eq!((&grass[8][..], &grass[1][..]), (&[8][..], &[7][..]));
        // Grass's own mixes are soil's turned inside out.
        assert_eq!(read.mixes("grass", Some(soil)).unwrap()[7], [8 * 7 % 16]);
    }
}

#[test]
fn a_tile_is_placed_past_the_margin_and_spacing() {
    let mut read = tsx::parse(&older_tsx()).unwrap();
    assert_eq!(read.tile_place(0, 30), (1, 1));
    assert_eq!(read.tile_place(7, 30), (13, 7));
    // With no `columns`, Tiled's count: (30 − 1 + 2) / 6 = 5.
    read.columns = None;
    assert_eq!(read.tile_place(7, 30), (13, 7));
    assert_eq!(read.tile_place(7, 36), (7, 7));
    // `columns="0"` is no count: Tiled's own.
    let zero = tsx::parse(&older_tsx().replace("columns=\"5\"", "columns=\"0\"")).unwrap();
    assert_eq!(zero.columns, None);
    assert_eq!(zero.tile_place(7, 30), (13, 7));
}

#[test]
fn a_terrain_with_no_tiles_is_known_and_has_no_mixes() {
    let xml = format!(
        "{HEADER} <terraintypes><terrain name=\"grass\" tile=\"0\"/></terraintypes>\n</tileset>\n"
    );
    let read = tsx::parse(&xml).unwrap();
    assert_eq!(read.sets.len(), 1);
    let mixes = read.mixes("grass", None).unwrap();
    assert!(mixes.iter().all(Vec::is_empty));
}

proptest! {
    /// Any grid a file writes places a tile without a panic, and a recipe
    /// on it fails as a tile outside its picture, not by overflowing.
    #[test]
    fn any_grid_is_placed_without_a_panic(
        side in 1..=u32::MAX,
        spacing in any::<u32>(),
        margin in any::<u32>(),
        columns in proptest::option::of(1..=u32::MAX),
        id in any::<u32>(),
        width in any::<u32>(),
    ) {
        let mut read = tsx::parse(&older_tsx()).unwrap();
        (read.tile, read.spacing, read.margin, read.columns) = ((side, side), spacing, margin, columns);
        let _ = read.tile_place(id, width);
    }
}

#[test]
fn a_grid_past_the_numbers_is_a_tile_outside_its_picture() {
    let huge = || {
        older_tsx()
            .replace("spacing=\"2\"", "spacing=\"4294967295\"")
            .replace(" columns=\"5\"", "")
    };
    let e = made(TILED, farm(huge), farm_picture).unwrap_err();
    assert!(
        e.starts_with("w.corners.ron:2: tile ") && e.contains("lies outside tiles/farm.png"),
        "{e}"
    );
}

#[test]
fn a_tsx_that_cant_be_read_says_why() {
    let problem = |xml: &str| tsx::parse(xml).unwrap_err().in_file("k.tsx");
    assert_eq!(problem("<a/>"), "k.tsx: no <tileset>");
    let e = problem("<tileset tilewidth=\"4\" tileheight=\"0\"/>");
    assert_eq!(e, "k.tsx:1: <tileset> has no tileheight over 0");
    let e = problem(
        "<tileset tilewidth=\"4\" tileheight=\"4\"><tile id=\"0\"><image source=\"a.png\"/></tile></tileset>",
    );
    assert_eq!(e, "k.tsx: no <image> of the whole tileset");
    let older = older_tsx();
    let e = problem(&older.replace("terrain=\"1,1,1,1\"", "terrain=\"1,1,1,3\""));
    assert!(e.contains("tile 9's terrain \"1,1,1,3\" isn't four"), "{e}");
    let e = problem(&wang_tsx().replace("wangid=\"0,2,0,2,0,2,0,2\"", "wangid=\"0,2,0,2\""));
    assert!(e.contains("tile 9's wangid \"0,2,0,2\" isn't 8"), "{e}");
    let e = problem(&older.replace("trans=\"ff00ff\"", "trans=\"pink\""));
    assert_eq!(e, "k.tsx:3: <image>'s trans \"pink\" isn't a colour");
    // Six digits exactly: eight, which start as a colour, are not one.
    let e = problem(&older.replace("trans=\"ff00ff\"", "trans=\"ff00ff00\""));
    assert_eq!(e, "k.tsx:3: <image>'s trans \"ff00ff00\" isn't a colour");
}

#[test]
fn a_terrain_must_be_in_a_set_of_corners() {
    let wang = tsx::parse(&wang_tsx()).unwrap();
    let e = wang.mixes("road", None).unwrap_err();
    assert!(e.contains("Wang set \"Paths\", of type edge"), "{e}");
    let e = wang.mixes("sand", None).unwrap_err();
    assert_eq!(
        e,
        "no terrain \"sand\" (it has road, grass, Soil & sand, water)"
    );
    let e = wang.mixes("grass", Some("road")).unwrap_err();
    assert_eq!(e, "no terrain \"road\" beside \"grass\" in its set");
    // A Wang set as Tiled wrote it before 1.5.
    let old = wang_tsx().replace("wangid=\"0,2,0,2,0,2,0,2\"", "wangid=\"0x22222222\"");
    let e = tsx::parse(&old).unwrap().mixes("grass", None).unwrap_err();
    assert!(
        e.starts_with("Wang set \"Farm\" is as Tiled wrote it before 1.5"),
        "{e}"
    );
}

proptest! {
    #[test]
    fn any_text_is_read_or_refused_without_a_panic(
        xml in "[<>/=\"' a-z!?&;#x0-9\n-]{0,200}",
        any in any::<String>(),
    ) {
        for text in [xml, any] {
            let _ = tsx::parse(&text);
            let _ = tsx::unescape(&text);
        }
    }
}

// Tiled.

/// The farm kit's picture, 30 × 24: tile `id`'s pixel `(x, y)` is `[10
/// id, x, y, 255]`, with the margin and spacing round it, and tile 7's
/// top-left the colour that stands for nothing.
fn farm_png() -> Image {
    let mut image = Image::filled(30, 24, [9, 9, 9, 255]);
    for id in 0..20u8 {
        let (column, row) = (u32::from(id) % 5, u32::from(id) / 5);
        for y in 0..N {
            for x in 0..N {
                let pixel = [10 * id, byte(x), byte(y), 255];
                put(&mut image, (1 + column * 6 + x, 1 + row * 6 + y), pixel);
            }
        }
    }
    put(&mut image, (13, 7), [255, 0, 255, 255]);
    image
}

/// The farm kit's files.
fn farm(spelling: fn() -> String) -> impl Fn(&str) -> Result<String, String> {
    move |path| match path {
        "tiles/farm.tsx" => Ok(spelling()),
        _ => no_text(path),
    }
}

fn farm_picture(path: &str) -> Result<Image, String> {
    match path {
        "tiles/farm.png" => Ok(farm_png()),
        _ => Err("no such file".to_owned()),
    }
}

const TILED: &str = r#"(
    make: Tiled(tsx: "tiles/farm.tsx", terrain: "Soil & sand", outside: Some("grass")),
    out: "tiles/soil-corners.png",
)
"#;

/// The sheet of the farm kit's tile `id(m)` for each mix `m`.
fn farm_sheet(id: impl Fn(u8) -> u8) -> Image {
    by_hand((N, N), |m, x, y| {
        let id = id(m);
        // Tile 7's top-left is the clear colour.
        if (id, x, y) == (7, 0, 0) {
            [0; 4]
        } else {
            [10 * id, byte(x), byte(y), 255]
        }
    })
}

#[test]
fn a_tiled_recipe_cuts_each_mixs_tile_in_either_spelling() {
    let want = farm_sheet(|m| m * 7 % 16);
    assert_eq!(made(TILED, farm(older_tsx), farm_picture), Ok(want.clone()));
    assert_eq!(made(TILED, farm(wang_tsx), farm_picture), Ok(want));
    let recipe = recipe::parse("w.corners.ron", TILED).unwrap();
    let Make::Tiled { pick, outside, .. } = &recipe.make else {
        panic!("{:?}", recipe.make);
    };
    assert_eq!((*pick, outside.as_deref()), (0, Some("grass")));
}

#[test]
fn pick_chooses_among_a_mixs_tiles_and_past_the_last_is_the_last() {
    let any = TILED.replace(", outside: Some(\"grass\")", ", pick: 1");
    let want = farm_sheet(|m| match m {
        8 => 17,
        15 => 16,
        1 => 19,
        m => m * 7 % 16,
    });
    assert_eq!(made(&any, farm(older_tsx), farm_picture), Ok(want));
    let grass = TILED.replace("))", "), pick: 5)");
    let want = farm_sheet(|m| if m == 15 { 16 } else { m * 7 % 16 });
    assert_eq!(made(&grass, farm(wang_tsx), farm_picture), Ok(want));
}

#[test]
fn a_tiled_recipe_names_its_file_and_what_is_missing() {
    let e = made(
        &TILED.replace("Soil & sand", "sand"),
        farm(older_tsx),
        farm_picture,
    );
    let want =
        "w.corners.ron:2: tiles/farm.tsx: no terrain \"sand\" (it has grass, Soil & sand, water)";
    assert_eq!(e, Err(want.to_owned()));
    // No tile of mix 9 (`#..#`, tile 15).
    let gone = || older_tsx().replace("<tile id=\"15\" terrain=\"1,0,0,1\"/>", "");
    let e = made(TILED, farm(gone), farm_picture).unwrap_err();
    let want = "w.corners.ron:2: tiles/farm.tsx has no tile of terrain \"Soil & sand\" with \
                corners #..# (mix 9), the others \"grass\"";
    assert_eq!(e, want);
    // A tile outside the picture.
    let small = |path: &str| {
        farm_picture(path).map(|i| i.crop(ImageRect::cell((0, 0), (20, 24), (0, 0))).unwrap())
    };
    let e = made(TILED, farm(older_tsx), small).unwrap_err();
    // Mix 2's tile, 14, is the first in column 4.
    let outside = "w.corners.ron:2: tile 14 of tiles/farm.tsx, 4×4 pixels at (25, 13), lies \
                   outside tiles/farm.png, 20×24 pixels";
    assert_eq!(e, outside);
    // The .tsx's own problem, and one that isn't there.
    let bad = || older_tsx().replace("columns=\"5\"", "columns=\"five\"");
    let e = made(TILED, farm(bad), farm_picture).unwrap_err();
    assert_eq!(
        e,
        "tiles/farm.tsx:2: <tileset>'s columns \"five\" isn't a number"
    );
    let e = made(
        &TILED.replace("farm.tsx", "gone.tsx"),
        farm(older_tsx),
        farm_picture,
    );
    assert_eq!(e, Err("tiles/gone.tsx: no such file".to_owned()));
    // `sheet` reads no text.
    let recipe = recipe::parse("w.corners.ron", TILED).unwrap();
    let e = recipe.sheet(farm_picture).unwrap_err();
    assert!(e.contains("Recipe::sheet_reading"), "{e}");
}

// Patch.

/// The kit's quarter `q` (top-left, top-right, bottom-left, bottom-right)
/// that `(x, y)` of a tile is in.
fn quarter(x: u32, y: u32) -> usize {
    usize::from(x >= N / 2) + 2 * usize::from(y >= N / 2)
}

/// A patch of 5 × 3 tiles at (8, 4) of a 48 × 20 picture: the tile at
/// (column, row) holds `[column, row, 10 x + y, 255]` in the quarters of
/// its mix that are in (as a drawn kit does), and is clear in the rest.
fn patch_png() -> Image {
    let mut mixes = [0u8; 15];
    for (m, (column, row)) in [
        (1, (0, 0)),
        (3, (1, 0)),
        (2, (2, 0)),
        (5, (0, 1)),
        (15, (1, 1)),
        (10, (2, 1)),
        (4, (0, 2)),
        (12, (1, 2)),
        (8, (2, 2)),
        (14, (3, 0)),
        (13, (4, 0)),
        (11, (3, 1)),
        (7, (4, 1)),
    ] {
        mixes[row * 5 + column] = m;
    }
    let mut image = Image::filled(48, 20, [0; 4]);
    for (cell, m) in (0u32..).zip(mixes) {
        let (column, row) = (cell % 5, cell / 5);
        for y in 0..N {
            for x in 0..N {
                let bit = [8, 4, 2, 1][quarter(x, y)];
                if m & bit != 0 {
                    let pixel = [byte(column), byte(row), byte(10 * x + y), 255];
                    put(&mut image, (8 + column * N + x, 4 + row * N + y), pixel);
                }
            }
        }
    }
    image
}

fn patch_picture(path: &str) -> Result<Image, String> {
    match path {
        "tiles/cliffs.png" => Ok(patch_png()),
        _ => Err("no such file".to_owned()),
    }
}

const PATCH: &str = r#"(
    make: Patch(image: "tiles/cliffs.png", origin: (8, 4), size: (4, 4)),
    out: "tiles/cliff-corners.png",
)
"#;

#[test]
fn a_patch_cuts_each_mix_from_its_tile_and_two_across_from_two() {
    // Each mix's in quarter `q` is from the tile at `cell(m, q)`.
    let cell = |m: u8, q: usize| -> (u8, u8) {
        // Two across: `#...`'s tile in the top-left, `...#`'s in the
        // bottom-right; `.#..`'s and `..#.`'s.
        let one = match (m, q) {
            (9, 0) => 8,
            (9, _) => 1,
            (6, 1) => 4,
            (6, _) => 2,
            (m, _) => m,
        };
        match one {
            1 => (0, 0),
            3 => (1, 0),
            2 => (2, 0),
            5 => (0, 1),
            15 => (1, 1),
            10 => (2, 1),
            4 => (0, 2),
            12 => (1, 2),
            8 => (2, 2),
            14 => (3, 0),
            13 => (4, 0),
            11 => (3, 1),
            7 => (4, 1),
            _ => panic!("mix {one}"),
        }
    };
    let want = by_hand((N, N), |m, x, y| {
        let q = quarter(x, y);
        if m & [8, 4, 2, 1][q] == 0 {
            return [0; 4];
        }
        let (column, row) = cell(m, q);
        [column, row, byte(10 * x + y), 255]
    });
    assert_eq!(made(PATCH, no_text, patch_picture), Ok(want.clone()));
    // Its inside corners given where they are: the same.
    let inside = PATCH.replace(
        "size: (4, 4)",
        "size: (4, 4), inside: Some([(20, 4), (24, 4), (20, 8), (24, 8)])",
    );
    assert_eq!(made(&inside, no_text, patch_picture), Ok(want));
}

#[test]
fn a_patch_outside_its_picture_names_its_line() {
    // The first tile past the picture's right edge, in the table's order.
    let e = made(&PATCH.replace("(8, 4)", "(40, 4)"), no_text, patch_picture).unwrap_err();
    let want = "w.corners.ron:2: the patch's tile (2, 0), 4×4 pixels at (48, 4), lies \
                outside tiles/cliffs.png, 48×20 pixels";
    assert_eq!(e, want);
    let inside = PATCH.replace(
        "size: (4, 4)",
        "size: (4, 4),\n        inside: Some([(20, 4), (24, 4), (20, 8), (46, 8)])",
    );
    let e = made(&inside, no_text, patch_picture).unwrap_err();
    let want = "w.corners.ron:3: inside corner .###, 4×4 pixels at (46, 8), lies outside \
                tiles/cliffs.png, 48×20 pixels";
    assert_eq!(e, want);
    let e = made(&PATCH.replace("(4, 4)", "(0, 4)"), no_text, patch_picture).unwrap_err();
    assert_eq!(
        e,
        "w.corners.ron: the tile is empty: (0, 4) pixels across and down"
    );
    let e = made(&inside.replace("(46, 8)]", "]"), no_text, patch_picture).unwrap_err();
    assert!(e.contains("`inside` lists 4 places, not 3"), "{e}");
}

#[test]
fn one_drawn_over_another_is_blended_by_its_alpha() {
    let pixel = |p: [u8; 4]| Image::filled(1, 1, p);
    let blend = |under, top| recipe_over(&pixel(under), &pixel(top));
    assert_eq!(blend([1, 2, 3, 255], [0; 4]), [1, 2, 3, 255]);
    assert_eq!(blend([1, 2, 3, 255], [9, 9, 9, 255]), [9, 9, 9, 255]);
    assert_eq!(blend([0; 4], [9, 9, 9, 100]), [9, 9, 9, 100]);
    // Half over opaque: half of each; half over half: three quarters.
    assert_eq!(
        blend([0, 0, 200, 255], [200, 0, 0, 128]),
        [100, 0, 100, 255]
    );
    assert_eq!(blend([0, 0, 200, 128], [200, 0, 0, 128]), [134, 0, 66, 192]);
}

/// [`recipe`]'s blend of one pixel, read from a patch's two across.
fn recipe_over(under: &Image, top: &Image) -> [u8; 4] {
    // A patch of 1-pixel tiles, `#...`'s `under` and `...#`'s `top`:
    // mix 9 is one over the other.
    let mut kit = Image::filled(5, 3, [0; 4]);
    put(&mut kit, (2, 2), under.pixel(0, 0).unwrap());
    put(&mut kit, (0, 0), top.pixel(0, 0).unwrap());
    let text = "(make: Patch(image: \"k.png\", origin: (0, 0), size: (1, 1)), out: \"o.png\")";
    let sheet = made(text, no_text, |_| Ok(kit.clone())).unwrap();
    let at = sheet_rect((0, 0), (1, 1), 9);
    sheet.pixel(at.x, at.y).unwrap()
}

// Quarters.

/// An RPG Maker autotile of 2 × 3 tiles of 4 pixels at (4, 0) of a 12 ×
/// 12 picture: its quarter at (column, row), counted in quarters, holds
/// `[16 column + row, x, y, 255]` at its pixel `(x, y)`.
fn autotile_png() -> Image {
    let mut image = Image::filled(12, 12, [7, 7, 7, 255]);
    for y in 0..12 {
        for x in 0..8 {
            let (column, row) = (x / 2, y / 2);
            let pixel = [byte(16 * column + row), byte(x % 2), byte(y % 2), 255];
            put(&mut image, (4 + x, y), pixel);
        }
    }
    image
}

fn autotile_picture(path: &str) -> Result<Image, String> {
    match path {
        "tiles/water.png" => Ok(autotile_png()),
        _ => Err("no such file".to_owned()),
    }
}

const QUARTERS: &str = r#"(
    make: Quarters(image: "tiles/water.png", origin: (4, 0), size: (4, 4), layout: RpgMaker),
    out: "tiles/water-corners.png",
)
"#;

/// RPG Maker's quarter, in quarters of its block, for a tile's quarter
/// `q` whose neighbours toward it are in or not: across, up or down, and
/// diagonal.
fn rpg_maker(q: u32, across: bool, down: bool, diagonal: bool) -> (u32, u32) {
    let (qx, qy) = (q % 2, q / 2);
    match (across, down, diagonal) {
        (false, false, _) => (3 * qx, 2 + 3 * qy),
        (true, false, _) => (2 - qx, 2 + 3 * qy),
        (false, true, _) => (3 * qx, 4 - qy),
        (true, true, false) => (2 + qx, qy),
        (true, true, true) => (2 - qx, 4 - qy),
    }
}

/// The sheet an RPG Maker autotile makes, by hand: picture quarter `p`
/// (in its tile `p`) is that tile's quarter `p ^ 3`.
fn autotile_sheet() -> Image {
    by_hand((N, N), |m, x, y| {
        let p = quarter(x, y);
        let is_in = |place: usize| m & [8, 4, 2, 1][place] != 0;
        if !is_in(p) {
            return [0; 4];
        }
        let q = u32::try_from(p ^ 3).unwrap();
        let (column, row) = rpg_maker(q, is_in(p ^ 1), is_in(p ^ 2), is_in(p ^ 3));
        [byte(16 * column + row), byte(x % 2), byte(y % 2), 255]
    })
}

#[test]
fn an_rpg_maker_autotile_joins_each_mix_from_its_quarters() {
    let sheet = made(QUARTERS, no_text, autotile_picture).unwrap();
    assert_eq!(sheet, autotile_sheet());
    // RPG Maker's own table: all round, the middle's (2, 4), (1, 4), (2,
    // 3), (1, 3); one alone, the outside corners (0, 2), (3, 2), (0, 5),
    // (3, 5). Mix 15 holds the tiles' quarters nearest its point, so a
    // tile's top-left quarter is its bottom-right.
    let at = |m: u8, x: u32, y: u32| {
        let rect = sheet_rect((0, 0), (N, N), m);
        sheet.pixel(rect.x + x, rect.y + y).unwrap()[0]
    };
    assert_eq!(
        [at(15, 0, 0), at(15, 2, 0), at(15, 0, 2), at(15, 2, 2)],
        [16 + 3, 32 + 3, 16 + 4, 32 + 4]
    );
    assert_eq!(at(8, 0, 0), 48 + 5);
    assert_eq!(at(1, 2, 2), 2);
    // Three in: the out tile's quarter is clear, the inside corner's is
    // the top-right tile's.
    assert_eq!(at(14, 2, 2), 0);
    assert_eq!(at(7, 0, 0), 0);
    assert_eq!(at(7, 2, 2), 32);
}

#[test]
fn a_kits_cells_give_the_same_as_its_layout() {
    let cells = "Cells(\n            outer: [(0, 1), (1, 1), (0, 2), (1, 2)],\n            \
                 across: [(1, 1), (0, 1), (1, 2), (0, 2)],\n            \
                 down: [(0, 2), (1, 2), (0, 1), (1, 1)],\n            \
                 inside: [(1, 0), (1, 0), (1, 0), (1, 0)],\n            \
                 middle: [(1, 2), (0, 2), (1, 1), (0, 1)],\n        )";
    let text = QUARTERS.replace("RpgMaker", cells);
    assert_eq!(made(&text, no_text, autotile_picture), Ok(autotile_sheet()));
    let e = made(
        &text.replace("(1, 0), (1, 0)],", "(1, 0)],"),
        no_text,
        autotile_picture,
    );
    assert!(e.unwrap_err().contains("this lists 4 places, not 3"));
}

#[test]
fn a_quarter_kit_outside_its_picture_or_odd_says_so() {
    let e = made(
        &QUARTERS.replace("(4, 0)", "(6, 0)"),
        no_text,
        autotile_picture,
    )
    .unwrap_err();
    assert!(
        e.starts_with("w.corners.ron:2: the kit's tile (1, ")
            && e.ends_with("lies outside tiles/water.png, 12×12 pixels"),
        "{e}"
    );
    let e = made(
        &QUARTERS.replace("(4, 4)", "(4, 3)"),
        no_text,
        autotile_picture,
    )
    .unwrap_err();
    assert_eq!(
        e,
        "w.corners.ron:2: a quarter kit's tile is 4×3 pixels: its sides are even, to halve"
    );
    // An odd side across, too.
    let e = made(
        &QUARTERS.replace("(4, 4)", "(3, 4)"),
        no_text,
        autotile_picture,
    );
    assert!(e.unwrap_err().contains("is 3×4 pixels: its sides are even"));
}

// Any size.

/// A `.tsx` of 16 `w × h` tiles, tile `m` mix `m`'s, with no `columns`.
fn flat_tsx((w, h): (u32, u32)) -> String {
    let mut tiles = String::new();
    for m in 0..16u8 {
        let terrain = corners(m, 1, 0).map(|c| c.to_string()).join(",");
        write!(tiles, "<tile id=\"{m}\" terrain=\"{terrain}\"/>").unwrap();
    }
    format!(
        "<tileset tilewidth=\"{w}\" tileheight=\"{h}\"><image source=\"k.png\"/>\
         <terraintypes><terrain name=\"grass\"/><terrain name=\"soil\"/></terraintypes>{tiles}</tileset>"
    )
}

proptest! {
    #[test]
    fn a_tiled_sheet_is_its_tiles_size_and_flat_from_a_flat_kit(
        w in 1..=32u32,
        h in 1..=32u32,
        across in 1..=16u32,
        colour in any::<[u8; 3]>(),
    ) {
        let colour = [colour[0], colour[1], colour[2], 255];
        // 16 tiles, `across` to a row.
        let image = Image::filled(across * w, 16_u32.div_ceil(across) * h, colour);
        let text = "(make: Tiled(tsx: \"k.tsx\", terrain: \"soil\"), out: \"o.png\")";
        let read = |_: &str| Ok(flat_tsx((w, h)));
        let sheet = made(text, read, |_| Ok(image.clone())).unwrap();
        prop_assert_eq!((sheet.width, sheet.height), (8 * w, 2 * h));
        for m in 1..16u8 {
            let at = sheet_rect((0, 0), (w, h), m);
            for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                prop_assert_eq!(sheet.pixel(at.x + x, at.y + y), Some(colour), "mix {}", m);
            }
        }
    }
}

proptest! {
    /// A patch's and a quarter kit's sheets are their tiles' size, and a
    /// flat kit gives flat pictures, a quarter kit's out quarters clear.
    #[test]
    fn a_patch_or_quarter_sheet_is_its_tiles_size_and_flat_from_a_flat_kit(
        half_w in 1..=16u32,
        half_h in 1..=16u32,
        odd in any::<bool>(),
        colour in any::<[u8; 3]>(),
    ) {
        let colour = [colour[0], colour[1], colour[2], 255];
        let (w, h) = (2 * half_w, 2 * half_h);
        // A patch's side may be odd; a quarter kit's halves.
        let kits = [
            ("Patch(", (w - u32::from(odd), h)),
            ("Quarters(layout: RpgMaker, ", (w, h)),
        ];
        for (make, (w, h)) in kits {
            let image = Image::filled(5 * w, 3 * h, colour);
            let text = format!(
                "(make: {make}image: \"k.png\", origin: (0, 0), size: ({w}, {h})), out: \"o.png\")"
            );
            let sheet = made(&text, no_text, |_| Ok(image.clone())).unwrap();
            prop_assert_eq!((sheet.width, sheet.height), (8 * w, 2 * h));
            let quarters = make.starts_with("Quarters");
            for m in 1..16u8 {
                let at = sheet_rect((0, 0), (w, h), m);
                for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                    let q = usize::from(x >= half_w) + 2 * usize::from(y >= half_h);
                    let out = quarters && m & [8, 4, 2, 1][q] == 0;
                    let want = if out { [0; 4] } else { colour };
                    prop_assert_eq!(sheet.pixel(at.x + x, at.y + y), Some(want), "mix {} of {}", m, make);
                }
            }
        }
    }
}

// Loops, the tiles a recipe takes, and recipes built in code.

/// Tiles 3 and 8 animated, the second's frames shared with a terrain tag.
fn animated_tsx() -> String {
    older_tsx().replace(
        "</tileset>",
        " <tile id=\"40\">\n  <animation>\n   <frame tileid=\"40\" duration=\"200\"/>\n   \
             <frame tileid=\"41\" duration=\"100\"/>\n  </animation>\n </tile>\n \
             <tile id=\"3\">\n  <animation>\n   <frame tileid=\"5\" duration=\"0\"/>\n  \
             </animation>\n </tile>\n</tileset>",
    )
}

#[test]
fn a_tiles_animation_reads_its_frames_in_order() {
    let read = tsx::parse(&animated_tsx()).unwrap();
    assert_eq!(read.animations.len(), 2);
    assert_eq!(read.animations[&40], [(40, 200), (41, 100)]);
    assert_eq!(read.animations[&3], [(5, 0)]);
    // The rest reads as without them.
    let plain = tsx::parse(&older_tsx()).unwrap();
    assert!(plain.animations.is_empty());
    assert_eq!(read.sets, plain.sets);
}

#[test]
fn a_stray_or_bad_frame_names_its_line_and_tile() {
    let problem = |body: &str| {
        let xml = format!(
            "<tileset tilewidth=\"4\" tileheight=\"4\">\n<image source=\"a.png\"/>\n{body}\n\
             </tileset>"
        );
        tsx::parse(&xml).unwrap_err().in_file("a.tsx")
    };
    let frame = "<frame tileid=\"1\" duration=\"9\"/>";
    let stray = "a.tsx:3: a <frame> isn't in a <tile>'s <animation>";
    assert_eq!(problem(frame), stray);
    assert_eq!(problem(&format!("<animation>{frame}</animation>")), stray);
    assert_eq!(problem(&format!("<tile id=\"2\">{frame}</tile>")), stray);
    let animated = |id: &str, frame: &str| {
        problem(&format!(
            "<tile{id}>\n<animation>{frame}</animation></tile>"
        ))
    };
    assert_eq!(animated("", frame), "a.tsx:3: an animated <tile> has no id");
    let id = " id=\"2\"";
    assert_eq!(
        animated(id, "<frame duration=\"9\"/>"),
        "a.tsx:4: tile 2: a <frame> has no tileid"
    );
    assert_eq!(
        animated(id, "<frame tileid=\"1\"/>"),
        "a.tsx:4: tile 2: a <frame> has no duration"
    );
    assert_eq!(
        animated(id, "<frame tileid=\"1\" duration=\"slow\"/>"),
        "a.tsx:4: tile 2: <frame>'s duration \"slow\" isn't a number"
    );
    let one = format!("<tile id=\"2\"><animation>{frame}</animation></tile>");
    assert_eq!(
        problem(&format!("{one}\n{one}")),
        "a.tsx:4: tile 2 has two animations"
    );
    let e = tsx::parse("<a").unwrap_err();
    assert_eq!(e.to_string(), "line 1: a tag isn't closed");
    let e = tsx::parse("<a/>").unwrap_err();
    assert_eq!(e.to_string(), "no <tileset>");
}

#[test]
fn a_tileset_inside_a_map_reads_as_its_own_file_does() {
    let alone = animated_tsx();
    let tileset = alone.split_once("?>\n").unwrap().1;
    // Another tileset, a layer's tiles and a stray frame beside it.
    let map = format!(
        "<?xml version=\"1.0\"?>\n<map tilewidth=\"9\">\n{tileset}\n \
         <tileset tilewidth=\"8\" tileheight=\"8\"><image source=\"b.png\"/>\n  \
         <tile id=\"0\" terrain=\",,,\"/><wangsets><wangset name=\"b\" type=\"corner\"/>\
         </wangsets></tileset>\n <layer><data><tile gid=\"1\"/><frame/></data></layer>\n</map>\n"
    );
    assert_eq!(tsx::parse(&map), tsx::parse(&alone));
}

/// `recipe`'s make, built in code, makes the sheet the written one does.
fn same_from_make(
    text: &str,
    text_of: impl Fn(&str) -> Result<String, String>,
    picture: impl Fn(&str) -> Result<Image, String>,
) {
    let written = recipe::parse("w.corners.ron", text).unwrap();
    let built = recipe::Recipe::from_make("w.corners.ron", written.make.clone());
    assert_eq!((built.file(), built.out.as_str()), ("w.corners.ron", ""));
    let sheet = written.sheet_reading(&text_of, &picture);
    assert!(sheet.is_ok(), "{sheet:?}");
    assert_eq!(built.sheet_reading(&text_of, &picture), sheet);
}

#[test]
fn a_recipe_built_in_code_makes_what_its_written_form_does() {
    same_from_make(TILED, farm(older_tsx), farm_picture);
    same_from_make(PATCH, no_text, patch_picture);
    same_from_make(QUARTERS, no_text, autotile_picture);
    let generated = r##"(make: Generated(tile: (image: "tiles/farm.png", at: (1, 1), size: (4, 4)),
        wobble: Some((strength: 30, cells: 4, seed: 7)),
        rim: Some((colour: "#FFFFFF", width: 1, side: Inside))), out: "w.png")"##;
    same_from_make(generated, no_text, farm_picture);
    let rotated = r#"(make: Rotated(image: "tiles/farm.png", size: (4, 4),
        pieces: [(1, 1), (7, 1), (13, 1), (19, 1), (25, 1)]), out: "w.png")"#;
    same_from_make(rotated, no_text, farm_picture);
}

#[test]
fn a_tiled_recipe_says_which_tile_each_mix_takes() {
    for (text, spelling) in [
        (TILED.to_owned(), older_tsx as fn() -> String),
        (TILED.to_owned(), wang_tsx),
        (
            TILED.replace(", outside: Some(\"grass\")", ", pick: 1"),
            older_tsx,
        ),
    ] {
        let recipe = recipe::parse("w.corners.ron", &text).unwrap();
        let tiles = recipe.tiles(farm(spelling)).unwrap();
        assert!(tiles.keys().copied().eq(1..16u8));
        let sheet = recipe.sheet_reading(farm(spelling), farm_picture);
        assert_eq!(sheet, Ok(farm_sheet(|m| u8::try_from(tiles[&m]).unwrap())));
    }
}

#[test]
fn asking_a_recipe_for_tiles_it_cant_give_says_why() {
    let tiles = |text: &str, spelling| {
        let recipe = recipe::parse("w.corners.ron", text).unwrap();
        recipe.tiles(farm(spelling)).unwrap_err()
    };
    assert_eq!(
        tiles(PATCH, older_tsx),
        "w.corners.ron: only a Tiled recipe takes a tileset's tiles"
    );
    let sand = TILED.replace("Soil & sand", "sand");
    assert!(tiles(&sand, older_tsx).starts_with("w.corners.ron:2: tiles/farm.tsx: no terrain"));
    let gone = || older_tsx().replace("<tile id=\"15\" terrain=\"1,0,0,1\"/>", "");
    assert!(tiles(TILED, gone).contains("corners #..# (mix 9)"));
    let gone = TILED.replace("farm.tsx", "gone.tsx");
    assert_eq!(tiles(&gone, older_tsx), "tiles/gone.tsx: no such file");
}

proptest! {
    #[test]
    fn any_nesting_of_frames_is_read_or_refused_without_a_panic(
        parts in proptest::collection::vec(prop::sample::select(vec![
            "<map>", "</map>", "<tileset tilewidth=\"1\" tileheight=\"1\">", "</tileset>",
            "<image source=\"a\"/>", "<tile id=\"1\">", "<tile>", "</tile>", "<animation>",
            "</animation>", "<frame tileid=\"1\" duration=\"2\"/>", "<frame/>", "<frame ",
        ]), 0..24),
    ) {
        let _ = tsx::parse(&parts.concat());
    }
}
