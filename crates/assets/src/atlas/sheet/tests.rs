//! `sheet.ron`: its names and rectangles against the pixels, each error at
//! its line, the packed atlas, and an `atlas.ron` and a picture set over it.
use proptest::prelude::*;

use super::*;
use crate::atlas::AtlasRon;
use crate::atlas::tests::png_of;
use crate::format::Format;
use crate::format::builtin_tests::bundle;
use crate::image::ImageTable;
use crate::picture_set::{PictureRules, PictureSetDef};

/// A picture whose every pixel says where it is.
fn marked(w: u32, h: u32) -> Image {
    let mut image = Image::filled(w, h, [0, 0, 0, 255]);
    for y in 0..h {
        for x in 0..w {
            let at = [(x % 251) as u8, (y % 251) as u8, 7, 255];
            image.set_pixel(x, y, at);
        }
    }
    image
}

fn clear(image: &mut Image, rect: ImageRect) {
    for y in rect.y..rect.y + rect.h {
        for x in rect.x..rect.x + rect.w {
            image.set_pixel(x, y, [0, 0, 0, 0]);
        }
    }
}

fn files(sheet: &str, image: &Image) -> &'static Bundle {
    bundle(vec![
        ("icons/sheet.ron", sheet.as_bytes().to_vec()),
        ("icons/sheet.png", png_of(image)),
    ])
}

fn read(sheet: &str, image: &Image) -> Result<Atlas, Vec<String>> {
    let files = files(sheet, image);
    Formats::standard()
        .load::<Atlas>(files, "icons/sheet.ron")
        .map_err(|e| e.iter().map(ToString::to_string).collect())
}

/// The pixels of sprite `name`.
fn pixels(atlas: &Atlas, name: &str) -> Image {
    let placed = atlas.get(name).unwrap_or_else(|| panic!("no {name}"));
    crop(atlas.pages()[placed.page].image(), placed.rect)
}

fn one_error(sheet: &str, image: &Image) -> String {
    let errors = read(sheet, image).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors[0].clone()
}

#[test]
fn a_grid_of_8_by_4_cells_gives_each_cell_by_name() {
    let image = marked(8 * 6, 4 * 5);
    let names: Vec<String> = (0..32).map(|i| format!("\"c{i}\"")).collect();
    let sheet = format!(
        "(image: \"sheet.png\", cell: (6, 5), names: [{}])",
        names.join(", ")
    );
    let atlas = read(&sheet, &image).unwrap();
    assert_eq!(atlas.sprites().count(), 32);
    for i in 0..32 {
        let by_hand = crop(&image, ImageRect::cell((i % 8, i / 8), (6, 5), (0, 0)));
        assert_eq!(pixels(&atlas, &format!("icons/c{i}")), by_hand, "c{i}");
    }
    assert_eq!(atlas.pages().len(), 1);
}

#[test]
fn origin_and_gap_may_differ_across_and_down() {
    // Margin 1 and 2, gaps 3 and 4, cells 5 × 6, 2 × 2 of them.
    let image = marked(1 + 5 + 3 + 5, 2 + 6 + 4 + 6);
    let sheet = "(image: \"sheet.png\", cell: (5, 6), origin: (1, 2), gap: (3, 4), \
                 names: {\"a\": (0, 0), \"d\": (1, 1)})";
    let atlas = read(sheet, &image).unwrap();
    let at = |x, y| crop(&image, ImageRect { x, y, w: 5, h: 6 });
    assert_eq!(pixels(&atlas, "icons/a"), at(1, 2));
    assert_eq!(pixels(&atlas, "icons/d"), at(9, 12));
}

#[test]
fn a_margin_or_a_gap_after_the_last_cell_is_whole() {
    let names = "names: [\"a\"])";
    for (w, sheet) in [
        (
            12,
            "(image: \"sheet.png\", cell: (10, 10), origin: (1, 1), ",
        ),
        (13, "(image: \"sheet.png\", cell: (10, 10), gap: (3, 3), "),
    ] {
        read(&format!("{sheet}{names}"), &marked(w, w)).unwrap();
    }
}

#[test]
fn a_grid_and_free_rectangles_read_from_one_sheet() {
    let image = marked(20, 30);
    let sheet = "(image: \"sheet.png\", cell: (10, 10), \
                 names: {\"cell\": (1, 0), \"bar\": (x: 3, y: 21, w: 14, h: 7)})";
    let atlas = read(sheet, &image).unwrap();
    let bar = ImageRect {
        x: 3,
        y: 21,
        w: 14,
        h: 7,
    };
    assert_eq!(pixels(&atlas, "icons/bar"), crop(&image, bar));
    assert_eq!(atlas.sprites().count(), 2);
    // Rectangles only need no `cell`.
    let only = "(image: \"sheet.png\", names: {\"bar\": (x: 3, y: 21, w: 14, h: 7)})";
    assert_eq!(
        pixels(&read(only, &image).unwrap(), "icons/bar"),
        crop(&image, bar)
    );
}

#[test]
fn skip_empty_names_the_next_cell_with_something_in_it() {
    let mut image = marked(30, 10);
    clear(&mut image, ImageRect::cell((1, 0), (10, 10), (0, 0)));
    let sheet = "(image: \"sheet.png\", cell: (10, 10), skip_empty: true, names: [\"a\", \"c\"])";
    let atlas = read(sheet, &image).unwrap();
    let third = ImageRect::cell((2, 0), (10, 10), (0, 0));
    assert_eq!(pixels(&atlas, "icons/c"), crop(&image, third));
    let more = one_error(
        "(image: \"sheet.png\", cell: (10, 10), skip_empty: true,\n names: [\"a\", \"c\",\n \"d\"])",
        &image,
    );
    assert!(more.contains("icons/sheet.ron:3"), "{more}");
    assert!(more.contains("not all with something in them"), "{more}");
}

#[test]
fn each_problem_of_a_name_is_told_at_its_line() {
    let mut image = marked(20, 10);
    clear(&mut image, ImageRect::cell((1, 0), (10, 10), (0, 0)));
    let head = "(image: \"sheet.png\", cell: (10, 10),\n names: ";
    for (names, line, why) in [
        ("[\"a\",\n \"b\"])", 3, "transparent"),
        ("{\"a\": (0, 0),\n \"b\": (1, 0)})", 3, "transparent"),
        ("{\"a\": (0, 0),\n \"b\": (2, 0)})", 3, "outside the sheet"),
        ("{\"a\": (0, 0),\n \"b\": (0, 1)})", 3, "outside the sheet"),
        ("[\"a\",\n \"a\"])", 3, "used twice"),
        ("{\"a\": (0, 0),\n \"a\": (0, 0)})", 3, "twice"),
        (
            "{\"a\": (0, 0),\n \"b\": (x: 15, y: 0, w: 6, h: 2)})",
            3,
            "outside the 20×10",
        ),
        (
            "{\"a\": (0, 0),\n \"b\": (x: 0, y: 0, w: 0, h: 2)})",
            3,
            "0×2",
        ),
        (
            "{\"a\": (0, 0),\n \"b\": (x: 10, y: 0, w: 4, h: 4)})",
            3,
            "transparent",
        ),
        ("{\"a\": (0, 0),\n \"b#c\": (0, 0)})", 3, "no `#` or `/`"),
        ("[\"b/c\"])", 2, "no `#` or `/`"),
    ] {
        let told = one_error(&format!("{head}{names}"), &image);
        assert!(
            told.contains(&format!("icons/sheet.ron:{line}")),
            "{names}: {told}"
        );
        assert!(told.contains(why), "{names}: {told}");
    }
}

#[test]
fn a_file_problem_says_what_to_change() {
    let image = marked(20, 20);
    for (sheet, why) in [
        (
            "(image: \"sheet.png\", names: [\"a\"])",
            "needs `cell: (w, h)`",
        ),
        (
            "(image: \"sheet.png\", names: {\"a\": (0, 0)})",
            "needs `cell: (w, h)`",
        ),
        (
            "(image: \"sheet.png\", cell: (0, 4), names: [\"a\"])",
            "at least (1, 1)",
        ),
        (
            "(image: \"sheet.png\", cell: (7, 10), names: [\"a\"])",
            "not a whole number",
        ),
        (
            "(image: \"sheet.png\", cell: (10, 30), names: {\"a\": (0, 0)})",
            "not a whole number",
        ),
        (
            "(image: \"sheet.png\", cell: (10, 10), names: [])",
            "`names` is empty",
        ),
        ("(image: \"sheet.png\", names: {})", "`names` is empty"),
        (
            "(image: \"gone.png\", names: [\"a\"])",
            "gone.png isn't in the assets",
        ),
        ("(names: [\"a\"])", "image"),
        ("(image: \"sheet.png\")", "names"),
        ("(image: \"sheet.png\", names: 3)", "a list of names"),
        (
            "(image: \"sheet.png\", names: {\"a\": true})",
            "a cell (column, row)",
        ),
        (
            "(image: \"sheet.png\", names: {\"a\": (1, 2, 3)})",
            "two numbers",
        ),
        ("(image: \"sheet.png\", names: {\"a\": (1)})", "two numbers"),
    ] {
        let errors = read(sheet, &image).unwrap_err().join("; ");
        assert!(errors.contains("icons/sheet.ron"), "{sheet}: {errors}");
        assert!(errors.contains(why), "{sheet}: {errors}");
    }
}

#[test]
fn a_sheet_needs_its_bundle_and_a_readable_picture() {
    let file = AssetPath::new("sheet.ron");
    let errors = SheetRon::default()
        .decode(&file, b"(image: \"a.png\", names: [])", &DecodeCx::new())
        .unwrap_err();
    assert!(errors[0].to_string().contains("without the bundle"));
    let bad = bundle(vec![
        ("sheet.ron", b"(image: \"a.png\", names: [\"a\"])".to_vec()),
        ("a.png", b"not a png".to_vec()),
    ]);
    assert!(Formats::standard().load::<Atlas>(bad, "sheet.ron").is_err());
    assert!(cut_at(bad, "gone/sheet.ron", &pixel_formats()).is_err());
    let binary = bundle(vec![("sheet.ron", vec![0xff])]);
    assert!(cut_at(binary, "sheet.ron", &pixel_formats()).is_err());
}

#[test]
fn a_sheet_at_the_root_names_its_pictures_alone_and_pages_grow_to_fit() {
    let names: Vec<String> = (0..16).map(|i| format!("\"c{i}\"")).collect();
    let files = bundle(vec![
        (
            "sheet.ron",
            format!(
                "(image: \"s.png\", cell: (8, 8), names: [{}])",
                names.join(",")
            )
            .into_bytes(),
        ),
        ("s.png", png_of(&marked(32, 32))),
    ]);
    let atlas = Formats::standard()
        .load::<Atlas>(files, "sheet.ron")
        .unwrap();
    assert!(atlas.get("c15").is_some());
    assert_eq!((atlas.pages().len(), atlas.page_size()), (1, 64));
    // A texture limit holds, over more pages.
    let limited = SheetRon::new().with_max_side(16);
    let bytes = files.bytes("sheet.ron").unwrap();
    let atlas = limited
        .decode(
            &AssetPath::in_bundle(files, "sheet.ron"),
            &bytes,
            &DecodeCx::in_bundle(files),
        )
        .unwrap();
    assert_eq!(atlas.page_size(), 16);
    assert!(atlas.pages().len() > 1);
}

#[test]
fn an_atlas_of_a_folder_packs_a_sheets_pictures_beside_its_loose_ones() {
    let files = bundle(vec![
        (
            "atlas.ron",
            b"(from: \"art/\", page_size: 64, recursive: true)".to_vec(),
        ),
        ("art/coin.png", png_of(&marked(4, 4))),
        ("art/deep/gem.png", png_of(&marked(3, 3))),
        (
            "art/icons/sheet.ron",
            b"(image: \"s.png\", cell: (8, 8), names: [\"sword\"])".to_vec(),
        ),
        ("art/icons/s.png", png_of(&marked(8, 8))),
    ]);
    let atlas = Formats::standard()
        .load::<Atlas>(files, "atlas.ron")
        .unwrap();
    let names: Vec<&str> = atlas.sprites().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["art/coin.png", "art/deep/gem.png", "art/icons/sword"]
    );
    // Without `recursive`, the folders below aren't read.
    let flat = files.bytes("atlas.ron").unwrap();
    let flat = core::str::from_utf8(&flat)
        .unwrap()
        .replace(", recursive: true", "");
    let atlas = AtlasRon::new()
        .read(
            &AssetPath::in_bundle(files, "atlas.ron"),
            &flat,
            &DecodeCx::in_bundle(files),
        )
        .unwrap();
    let names: Vec<&str> = atlas.sprites().map(|(name, _)| name).collect();
    assert_eq!(names, ["art/coin.png"]);
}

#[test]
fn an_atlas_reports_a_bad_sheet_and_a_name_the_folder_already_has() {
    let atlas = |sheet: &str| {
        let files = bundle(vec![
            ("atlas.ron", b"(from: \"art\", page_size: 64)".to_vec()),
            ("art/sheet.ron", sheet.as_bytes().to_vec()),
            ("art/s.png", png_of(&marked(8, 8))),
            ("art/coin.png", png_of(&marked(4, 4))),
        ]);
        Formats::standard()
            .load::<Atlas>(files, "atlas.ron")
            .map(|_| ())
            .map_err(|e| e[0].to_string())
    };
    let bad = atlas("(image: \"s.png\", names: [\"a\"])").unwrap_err();
    assert!(bad.contains("art/sheet.ron"), "{bad}");
    let taken = atlas("(image: \"s.png\", cell: (8, 8), names: [\"coin.png\"])").unwrap_err();
    assert!(taken.contains("already"), "{taken}");
}

#[test]
fn a_picture_set_names_a_sheets_picture() {
    let files = bundle(vec![
        (
            "ana/sheet.ron",
            b"(image: \"s.png\", cell: (8, 8), names: [\"calm\", \"glad\"])".to_vec(),
        ),
        ("ana/s.png", png_of(&marked(16, 8))),
    ]);
    let images = ImageTable::load(files, &[]).unwrap();
    let rules = PictureRules::new(&["happy"], (8, 8));
    let set = |value: &str| {
        let source = format!("(id: \"ana\", pictures: {{\n\"happy\": \"{value}\"}})");
        PictureSetDef::from_source("ana.ron", "ana", &source, &rules).unwrap()
    };
    let def = set("ana/sheet.ron#glad");
    let got = def
        .resolve("ana.ron", "", &images, Some(files), &rules)
        .unwrap();
    let happy = got.get("happy").unwrap();
    assert_eq!(happy.image.path(), "ana/s.png");
    assert_eq!(
        happy.rect,
        ImageRect {
            x: 8,
            y: 0,
            w: 8,
            h: 8
        }
    );
    assert_eq!(happy.size, ImageInfo::new(8, 8));
    for (value, bundle, why) in [
        ("ana/sheet.ron#sad", Some(files), "names no picture \"sad\""),
        ("ana/gone.ron#sad", Some(files), "isn't a readable sheet"),
        ("ana/sheet.ron#glad", None, "without the bundle"),
    ] {
        let errors = set(value)
            .resolve("ana.ron", "", &images, bundle, &rules)
            .unwrap_err();
        let told = errors[0].to_string();
        assert!(told.contains("ana.ron:2"), "{told}");
        assert!(told.contains(why), "{told}");
    }
}

proptest! {
    #[test]
    fn any_grid_that_fits_gives_columns_by_rows_cells_inside_the_picture(
        cell in (1_u32..6, 1_u32..6),
        count in (1_u32..5, 1_u32..5),
        origin in (0_u32..4, 0_u32..4),
        gap in (0_u32..4, 0_u32..4),
    ) {
        let side = |n: u32, cell: u32, origin: u32, gap: u32| origin + n * cell + (n - 1) * gap;
        let image = marked(
            side(count.0, cell.0, origin.0, gap.0),
            side(count.1, cell.1, origin.1, gap.1),
        );
        let names: Vec<String> = (0..count.0 * count.1).map(|i| format!("\"c{i}\"")).collect();
        let sheet = format!(
            "(image: \"sheet.png\", cell: {cell:?}, origin: {origin:?}, gap: {gap:?}, \
             names: [{}])",
            names.join(",")
        );
        let files = files(&sheet, &image);
        let cut = cut_at(files, "icons/sheet.ron", &pixel_formats()).unwrap();
        prop_assert_eq!(cut.pictures.len(), names.len());
        let info = ImageInfo::new(image.width, image.height);
        prop_assert!(cut.pictures.iter().all(|&(_, rect)| info.holds(rect)));
    }
}

#[test]
fn the_registry_finds_a_sheet_by_its_whole_name_in_any_case() {
    use crate::format::RegisterError;

    let mut formats = Formats::new();
    formats.register(SheetRon::new()).unwrap();
    assert!(formats.claims::<Atlas>("a/Sheet.RON"));
    assert!(!formats.claims::<Atlas>("a/other.ron"));
    // A second format of the name is refused, and replaces the first.
    let taken = formats.register(Named("sheet.ron")).unwrap_err();
    assert!(matches!(taken, RegisterError::FileName { .. }), "{taken}");
    assert!(taken.to_string().contains("\"sheet.ron\""), "{taken}");
    assert_eq!(formats.register(Named("kit.ron")), Ok(()));
    let mut formats = Formats::new();
    formats.register(SheetRon::new()).unwrap();
    assert_eq!(formats.replace(Named("sheet.ron")), Ok(vec!["sheet.ron"]));
    // The format that reads the name wins over one that claims the extension.
    let mut formats = Formats::standard();
    let files = files("(image: \"gone.png\", names: [])", &marked(1, 1));
    let told = formats.load::<Atlas>(files, "icons/sheet.ron").unwrap_err();
    assert!(told[0].to_string().contains("gone.png"), "{told:?}");
    assert_eq!(formats.ids::<Atlas>(), ["atlas", "sheet.ron"]);
    assert!(formats.register(SheetRon::new()).is_err());
}

/// An atlas format that reads one file name.
struct Named(&'static str);

impl Format for Named {
    type Asset = Atlas;

    fn id(&self) -> &'static str {
        "named"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &[]
    }

    fn file_names(&self) -> &'static [&'static str] {
        match self.0 {
            "sheet.ron" => &["sheet.ron"],
            _ => &["kit.ron"],
        }
    }

    fn decode(
        &self,
        _file: &AssetPath,
        _bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<Atlas, Vec<ContentError>> {
        Err(Vec::new())
    }
}

#[test]
fn a_page_holds_the_longest_picture_and_the_margins_round_it() {
    let sheet = "(image: \"sheet.png\", cell: (7, 7), names: [\"a\"])";
    assert_eq!(read(sheet, &marked(7, 7)).unwrap().page_size(), 16);
    // 14 px and its two margins are exactly 16.
    let exact = "(image: \"sheet.png\", cell: (14, 14), names: [\"a\"])";
    assert_eq!(read(exact, &marked(14, 14)).unwrap().page_size(), 16);
    let format = SheetRon::new();
    assert_eq!(Format::extensions(&format), [] as [&str; 0]);
    assert_eq!(Format::file_names(&format), ["sheet.ron"]);
}
