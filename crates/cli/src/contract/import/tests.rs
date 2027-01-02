//! `import` on files of a scratch folder.

use std::path::PathBuf;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-import-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn input(file: &str, kind: Option<&str>, print: bool) -> ImportInput {
    ImportInput {
        file: file.to_owned(),
        kind: kind.map(str::to_owned),
        print,
    }
}

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_count_is_one_thing_or_many() {
    assert_eq!(count(1, "color", "colors"), "1 color");
    assert_eq!(count(0, "color", "colors"), "0 colors");
    assert_eq!(count(3, "color", "colors"), "3 colors");
}

#[test]
fn the_standard_kinds_are_the_engines() {
    let kinds = Importers::standard().kinds();
    for kind in [
        "image",
        "sound",
        "music track",
        "palette",
        "font atlas",
        "proportional font",
        "dialogue",
        "animation set",
        "atlas",
    ] {
        assert!(kinds.contains(&kind), "{kind}: {kinds:?}");
    }
    let found = Importers::new(Formats::new()).kinds();
    assert!(found.is_empty(), "{found:?}");
    assert!(format!("{:?}", Importers::standard()).contains("palette"));
}

#[test]
fn a_folder_bundle_holds_every_file_below_it_up_to_its_limits() {
    let dir = scratch("bundle");
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("a.txt"), "aa").unwrap();
    fs::write(dir.join("sub/b.txt"), "bbb").unwrap();
    let bundle = folder_bundle(&dir, 2, 5).unwrap();
    assert_eq!(bundle.bytes("a.txt").as_deref(), Some(&b"aa"[..]));
    assert_eq!(bundle.bytes("sub/b.txt").as_deref(), Some(&b"bbb"[..]));
    let error = folder_bundle(&dir, 1, 5).unwrap_err();
    assert_eq!(error, "its folder holds more than 1 files or 5 bytes");
    assert!(folder_bundle(&dir, 2, 4).is_err());
    assert!(folder_bundle(&dir.join("nowhere"), 2, 5).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_is_read_as_every_kind_that_knows_it() {
    let dir = scratch("kinds");
    fs::write(
        dir.join("colors.ron"),
        "{ \"text\": \"#ffffff\", \"panel\": \"#000000\" }",
    )
    .unwrap();
    let importers = Importers::standard();
    let answer = import(
        &importers,
        &dir,
        &input("colors.ron", Some("palette"), false),
    );
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.op, Op::Import);
    let out = answer.result.unwrap();
    assert_eq!(out.file, "colors.ron");
    assert_eq!(
        out.read_as,
        [Imported {
            kind: "palette".into(),
            summary: "palette: 2 colors".into(),
            text: None,
        }]
    );
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    // Every kind: a palette's file is a names table too.
    let answer = import(&importers, &dir, &input("colors.ron", None, false));
    let kinds: Vec<&str> = answer
        .result
        .as_ref()
        .unwrap()
        .read_as
        .iter()
        .map(|r| r.kind.as_str())
        .collect();
    assert_eq!(kinds, ["palette", "names table"]);
    assert_eq!(
        answer.limits,
        ["it reads as 2 kinds: name the one meant with --kind"]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_sound_effect_prints_its_text_and_reads_as_a_sound_too() {
    let dir = scratch("sfx");
    let coin = shuyi_assets::sfx::preset_source("coin").unwrap();
    fs::write(dir.join("x.sfx.ron"), coin).unwrap();
    let answer = import(
        &Importers::standard(),
        &dir,
        &input("x.sfx.ron", Some("sound effect"), true),
    );
    assert!(answer.ok, "{answer:?}");
    let read = &answer.result.as_ref().unwrap().read_as;
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].summary, "sound effect: 320 ms, 988 hz to 988 hz");
    let def = shuyi_assets::sfx::preset("coin", 0).unwrap();
    assert_eq!(
        read[0].text.as_deref(),
        Some(shuyi_assets::sfx::to_text(&def).as_str())
    );
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    // Without --kind it is a sound and a sound effect, and says so.
    let both = import(
        &Importers::standard(),
        &dir,
        &input("x.sfx.ron", None, false),
    );
    let kinds: Vec<&str> = both
        .result
        .as_ref()
        .unwrap()
        .read_as
        .iter()
        .map(|r| r.kind.as_str())
        .collect();
    assert_eq!(kinds, ["sound", "sound effect"]);
    assert_eq!(
        both.limits,
        ["it reads as 2 kinds: name the one meant with --kind"]
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// A `BMFont` of one 16 × 8 page and three glyphs, one of them offset, and a
/// kerning pair.
const FNT: &str = "\
info face=\"Two Words\" size=8
common lineHeight=9 base=7 pages=1 packed=0
page id=0 file=\"two_0.png\"
char id=65 x=0 y=0 width=5 height=7 xoffset=0 yoffset=0 xadvance=6 page=0
char id=86 x=6 y=0 width=5 height=7 xoffset=0 yoffset=0 xadvance=6 page=0
char id=103 x=12 y=0 width=4 height=8 xoffset=1 yoffset=2 xadvance=5 page=0
kerning first=65 second=86 amount=-1
";

/// The start of a 16 × 8 PNG file.
fn page_header() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(16_u32.to_be_bytes());
    png.extend(8_u32.to_be_bytes());
    png.extend([8, 6, 0, 0, 0]);
    png
}

#[test]
fn a_bmfont_prints_as_our_ron_form_which_reads_back_equal() {
    let dir = scratch("bmfont");
    fs::create_dir_all(dir.join("fonts")).unwrap();
    fs::write(dir.join("fonts/two.fnt"), FNT).unwrap();
    fs::write(dir.join("fonts/two_0.png"), page_header()).unwrap();
    let answer = import(
        &Importers::standard(),
        &dir,
        &input("fonts/two.fnt", None, true),
    );
    assert!(answer.ok, "{answer:?}");
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    let read = &answer.result.as_ref().unwrap().read_as;
    assert_eq!(read.len(), 1);
    assert_eq!(
        read[0].summary,
        "proportional font: 3 glyphs, 9 pixels a line, 1 page"
    );
    let printed = read[0].text.clone().unwrap();
    // The RON form beside the page reads as the same font.
    fs::write(dir.join("fonts/two.ron"), &printed).unwrap();
    let formats = Formats::standard();
    let bundle = folder_bundle(&dir, MAX_FOLDER_FILES, MAX_FOLDER_BYTES).unwrap();
    let from_fnt = formats.load::<ProportionalFont>(&bundle, "fonts/two.fnt");
    let from_ron = formats.load::<ProportionalFont>(&bundle, "fonts/two.ron");
    assert!(from_fnt.is_ok(), "{from_fnt:?}");
    assert_eq!(from_fnt, from_ron);
    // Without its page, the `.fnt` says which file it lacks.
    fs::remove_file(dir.join("fonts/two_0.png")).unwrap();
    let lacking = import(
        &Importers::standard(),
        &dir,
        &input("fonts/two.fnt", None, false),
    );
    assert!(!lacking.ok);
    let errors = &lacking.result.as_ref().unwrap().errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].to_string().contains("two_0.png"), "{errors:?}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn print_gives_our_text_format_or_the_asset_as_read() {
    let dir = scratch("print");
    fs::write(dir.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    let as_read = import(
        &Importers::standard(),
        &dir,
        &input("colors.ron", Some("palette"), true),
    );
    let text = as_read.result.as_ref().unwrap().read_as[0]
        .text
        .clone()
        .unwrap();
    assert!(text.starts_with("PaletteDef {"), "{text}");
    assert_eq!(
        as_read.limits,
        [
            "no writer of our text format for the palette kind yet: it is printed as read, in \
             Rust's debug form"
        ]
    );
    let written = Importers::new(Formats::standard())
        .kind_with_text::<PaletteDef>(|_| "one".into(), |p| format!("{} colors", p.colors.len()));
    let answer = import(&written, &dir, &input("colors.ron", None, true));
    assert_eq!(
        answer.result.unwrap().read_as[0].text.as_deref(),
        Some("1 colors")
    );
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_no_kind_reads_gives_the_errors_of_those_that_claim_it() {
    let dir = scratch("errors");
    fs::write(dir.join("broken.ron"), "{ \"text\": 3 }").unwrap();
    fs::write(dir.join("notes.txt"), "hello").unwrap();
    let importers = Importers::standard();
    let broken = import(
        &importers,
        &dir,
        &input("broken.ron", Some("palette"), false),
    );
    assert!(!broken.ok);
    let errors = &broken.result.as_ref().unwrap().errors;
    assert_eq!(errors[0].file, "broken.ron");
    assert!(broken.limits.is_empty(), "{:?}", broken.limits);
    // Every kind that claims `.ron` says why: none says no format knows it.
    let every = import(&importers, &dir, &input("broken.ron", None, false));
    let errors = &every.result.as_ref().unwrap().errors;
    assert!(errors.len() > 1, "{errors:?}");
    assert!(errors.iter().all(|e| !e.message.starts_with("no format")));
    assert!(every.limits.is_empty(), "{:?}", every.limits);
    let unknown = import(&importers, &dir, &input("notes.txt", None, false));
    assert!(!unknown.ok);
    let error = &unknown.result.as_ref().unwrap().errors[0];
    assert!(
        error
            .message
            .starts_with("no format of these kinds knows its bytes")
    );
    assert_eq!(error.code.as_deref(), Some("SH2005"));
    assert_eq!(error.line, None);
    assert_eq!(
        unknown.limits,
        ["the importers of Tiled, LDtk and Aseprite files come with tickets 1123 and 1124"]
    );
    let missing = import(&importers, &dir, &input("gone.ron", None, false));
    assert_eq!(missing.code.as_deref(), Some("SH3004"));
    assert!(missing.error.unwrap().starts_with("gone.ron: "));
    let no_kind = import(&importers, &dir, &input("notes.txt", Some("tune"), false));
    assert_eq!(no_kind.exit_code(), 2);
    assert!(
        no_kind
            .error
            .unwrap()
            .starts_with("no kind `tune`: the kinds are image, ")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_save_bundle_reads_and_a_broken_one_says_where() {
    let dir = scratch("save-bundle");
    let bundle = "SaveBundle(\n    version: 2,\n    made: Made(\n        engine: \"0.1.0\",\n        \
                  game: \"demo 1.0\",\n        content: \"1a2b3c4d5e6f7a8b\",\n    ),\n    \
                  entries: {\n        \"garden\": (\n            version: 1\n        ),\n    },\n)\n";
    fs::write(dir.join("backup.ron"), bundle).unwrap();
    fs::write(
        dir.join("broken.ron"),
        bundle.replace("version: 2,", "version: 2"),
    )
    .unwrap();
    let importers = Importers::standard();
    assert!(importers.kinds().contains(&"save bundle"));
    let read = import(&importers, &dir, &input("backup.ron", None, true));
    assert!(read.ok, "{read:?}");
    let out = read.result.unwrap();
    assert_eq!(out.read_as.len(), 1, "{:?}", out.read_as);
    assert_eq!(out.read_as[0].kind, "save bundle");
    assert_eq!(
        out.read_as[0].summary,
        "save bundle: 1 entry, made with engine 0.1.0, game \"demo 1.0\", content \
         1a2b3c4d5e6f7a8b"
    );
    assert_eq!(out.read_as[0].text.as_deref(), Some(bundle));
    let broken = import(
        &importers,
        &dir,
        &input("broken.ron", Some("save bundle"), false),
    );
    assert!(!broken.ok);
    let errors = &broken.result.as_ref().unwrap().errors;
    assert_eq!(errors[0].file, "broken.ron");
    assert_eq!(errors[0].line, Some(3));
    assert_eq!(errors[0].code.as_deref(), Some("SH2001"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_folder_too_big_to_read_is_a_limit() {
    let dir = scratch("big");
    for i in 0..=MAX_FOLDER_FILES {
        fs::write(dir.join(format!("{i}.txt")), "").unwrap();
    }
    fs::write(dir.join("colors.ron"), "{ \"text\": \"#ffffff\" }").unwrap();
    let answer = import(
        &Importers::standard(),
        &dir,
        &input("colors.ron", Some("palette"), false),
    );
    assert!(answer.ok);
    assert_eq!(
        answer.limits,
        [
            "the files it names were not read: its folder holds more than 1000 files or 67108864 bytes"
        ]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_arguments_are_a_file_a_kind_and_print() {
    let read = parse_args(&args(&["a.ron", "--kind", "palette", "--print"])).unwrap();
    assert_eq!(read, input("a.ron", Some("palette"), true));
    assert_eq!(
        parse_args(&args(&["a.ron"])).unwrap(),
        input("a.ron", None, false)
    );
    for bad in [&[][..], &["a", "b"], &["a", "--kind"], &["a", "--bogus"]] {
        assert!(parse_args(&args(bad)).is_err(), "{bad:?}");
    }
    // A flag is never taken for the file.
    for flags in [&["--bogus"][..], &["a", "--bogus"]] {
        assert_eq!(
            parse_args(&args(flags)).unwrap_err(),
            "unknown option: --bogus"
        );
    }
}

#[test]
fn what_import_found_reads_for_people() {
    let out = ImportOutput {
        file: "a.ron".into(),
        read_as: vec![
            Imported {
                kind: "palette".into(),
                summary: "palette: 1 color".into(),
                text: Some("PaletteDef".into()),
            },
            Imported {
                kind: "names table".into(),
                summary: "names table: 1 name".into(),
                text: Some("Names\n".into()),
            },
        ],
        errors: vec![Problem::from(
            &ContentError::new("a.ron", "bad").at(1, None),
        )],
    };
    assert_eq!(
        text(&out),
        "import: a.ron is palette: 1 color\nPaletteDef\nimport: a.ron is names table: 1 \
         name\nNames\nimport: 1 error(s)\n  a.ron:1: bad\n"
    );
    // A problem with a code says it, and its help follows the list.
    let coded = ImportOutput {
        read_as: Vec::new(),
        errors: vec![Problem::from(
            &ContentError::new("a.ron", "Expected comma")
                .at(3, Some(4))
                .with_code(shuyi_assets::error::codes::PARSE),
        )],
        ..out
    };
    let help = crate::contract::codes::help_of("SH2001").unwrap();
    assert_eq!(
        text(&coded),
        format!(
            "import: 1 error(s)\n  a.ron:3:4: error[SH2001]: Expected comma\nhelp[SH2001]: {help}\n"
        )
    );
}

#[test]
fn a_ron_syntax_error_is_a_parse_problem_with_its_help() {
    let dir = scratch("syntax");
    fs::write(dir.join("colors.ron"), "{ \"text\" \"#ffffff\" }").unwrap();
    let answer = import(
        &Importers::standard(),
        &dir,
        &input("colors.ron", Some("palette"), false),
    );
    assert!(!answer.ok);
    assert_eq!(answer.exit_code(), 1);
    let json: serde_json::Value = serde_json::from_str(&answer.to_json()).unwrap();
    let problem = &json["result"]["errors"][0];
    assert_eq!(problem["code"], "SH2001", "{problem}");
    assert_eq!(
        problem["help"],
        crate::contract::codes::help_of("SH2001").unwrap()
    );
    assert_eq!(problem["line"], 1);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_new_input_reads_every_kind_and_prints_nothing() {
    let literal = ImportInput {
        file: "a.map".to_owned(),
        kind: None,
        print: false,
    };
    assert_eq!(ImportInput::new("a.map"), literal);
}

/// An animation set of three clips over the 32 × 32 `water.png` beside it.
const WATER: &str = r#"(
    image: "water.png",
    clips: {
        "waves": (frames: [(show: (x: 0, y: 0, w: 16, h: 16), ms: 250)]),
        "splash": (frames: [(show: (x: 0, y: 16, w: 16, h: 16), ms: 100)], repeat: Once),
        "wind": (frames: [(show: (x: 16, y: 0, w: 8, h: 8), ms: 80)], direction: PingPong),
    },
)"#;

/// The start of a 32 × 32 PNG file.
fn water_png() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(32_u32.to_be_bytes());
    png.extend(32_u32.to_be_bytes());
    png.extend([8, 6, 0, 0, 0]);
    png
}

#[test]
fn an_animation_set_beside_its_picture_prints_its_ron() {
    let dir = scratch("anim");
    fs::create_dir_all(dir.join("anim")).unwrap();
    fs::write(dir.join("anim/water.ron"), WATER).unwrap();
    fs::write(dir.join("anim/water.png"), water_png()).unwrap();
    let answer = import(
        &Importers::standard(),
        &dir,
        &input("anim/water.ron", None, true),
    );
    assert!(answer.ok, "{answer:?}");
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    let read = &answer.result.as_ref().unwrap().read_as;
    assert_eq!(read.len(), 1, "{read:?}");
    assert_eq!(
        read[0].summary,
        "animation set: 3 clips: splash, waves, wind"
    );
    // What it prints reads back as the same set.
    let printed = read[0].text.clone().unwrap();
    fs::write(dir.join("anim/again.ron"), &printed).unwrap();
    let bundle = folder_bundle(&dir, MAX_FOLDER_FILES, MAX_FOLDER_BYTES).unwrap();
    let formats = Formats::standard();
    let first = formats.load::<AnimationSet>(&bundle, "anim/water.ron");
    assert!(first.is_ok(), "{first:?}");
    assert_eq!(
        first,
        formats.load::<AnimationSet>(&bundle, "anim/again.ron")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_sheet_lists_its_pictures_names() {
    let dir = scratch("sheet");
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 2, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[255; 8]).unwrap();
    }
    fs::write(dir.join("s.png"), png).unwrap();
    let sheet = "(image: \"s.png\", cell: (1, 1), names: [\"sword\", \"coin\"])";
    fs::write(dir.join("sheet.ron"), sheet).unwrap();
    let answer = import(
        &Importers::standard(),
        &dir,
        &input("sheet.ron", Some("atlas"), true),
    );
    assert!(answer.ok, "{answer:?}");
    let read = &answer.result.as_ref().unwrap().read_as;
    assert_eq!(read[0].summary, "atlas: 2 pictures: coin, sword");
    assert_eq!(read[0].text.as_deref(), Some("coin\nsword\n"));
    fs::remove_dir_all(&dir).unwrap();
}
