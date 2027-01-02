use std::collections::BTreeMap;

use shuyi_assets::font::{FALLBACK_GLYPH, FontTable, Glyph, ProportionalFont};
use shuyi_assets::image::{ImageInfo, ImageRect};
use shuyi_ui::frame::Cell;

use super::*;

/// The console background in these tests.
const CLEAR: Rgb = Rgb::new(16, 16, 16);

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// A 24×16 atlas of three 8×16 cells: ' ', then 'A' (a solid 4×4 block
/// in its top-left corner) and the fallback '?' (its left column).
fn tiny_atlas() -> (FontAtlasDef, Vec<u8>) {
    let def = FontAtlasDef::new(
        8,
        16,
        BTreeMap::from([(' ', 0), ('A', 1), (FALLBACK_GLYPH, 2)]),
        3,
    );
    let mut rgba = vec![0; 24 * 16 * 4];
    let mut set = |x: usize, y: usize| rgba[(y * 24 + x) * 4..][..4].copy_from_slice(&[255; 4]);
    for y in 0..4 {
        for x in 8..12 {
            set(x, y);
        }
    }
    for y in 0..16 {
        set(16, y);
    }
    (def, encode_png(24, 16, &rgba).unwrap())
}

#[test]
fn a_bad_atlas_image_is_an_error() {
    let (atlas, _) = tiny_atlas();
    let table = ImageTable::default();
    let err = Painter::new(atlas, b"not a png", &table, |_| None::<&[u8]>, CLEAR).err();
    assert!(err.unwrap().starts_with("font atlas image"));
}

/// A game's options: one flag, one with a value.
const GAME: [GameOption; 2] = [
    GameOption {
        flag: "--map",
        value: None,
        help: "the map alone",
    },
    GameOption {
        flag: "--light",
        value: Some("NAME"),
        help: "fight in this light\nwhatever the battle says",
    },
];

#[test]
fn parses_steps_in_order_and_the_games_options() {
    let parsed = parse_args(
        &args(&[
            "out.png",
            "--keys",
            "F2 Up",
            "--wait",
            "0.5",
            "--pad",
            "South East+DpadDown",
            "--light",
            "dusk",
            "--keys",
            "f",
            "--scale",
            "3",
            "--map",
        ]),
        &GAME,
    )
    .unwrap();
    let game = |flag: &str, value: Option<&str>| GameArg {
        flag: flag.to_owned(),
        value: value.map(str::to_owned),
    };
    assert_eq!(
        parsed,
        Options {
            out: PathBuf::from("out.png"),
            script: Script::new(vec![
                Step::Keys("F2 Up".into()),
                Step::Wait(0.5),
                Step::Pad("South East+DpadDown".into()),
                Step::Keys("f".into()),
            ]),
            scale: Some(3),
            target: None,
            game: vec![game("--light", Some("dusk")), game("--map", None)],
            capture: None,
        }
    );
    let on = parse_args(&args(&["a.png", "--target", "playdate"]), &GAME).unwrap();
    assert_eq!(on.target.as_deref(), Some("playdate"));
    assert!(parse_args(&args(&["a.png", "--target"]), &GAME).is_err());
    let zero = parse_args(&args(&["a.png", "--wait", "0", "--scale", "8"]), &[]).unwrap();
    assert_eq!(
        (zero.script.steps, zero.scale),
        (vec![Step::Wait(0.0)], Some(8))
    );
    let plain = parse_args(&args(&["a.png"]), &GAME).unwrap();
    assert_eq!((plain.scale, plain.game), (None, Vec::new()));
    assert!(plain.script.steps.is_empty(), "{:?}", plain.script.steps);
}

#[test]
fn the_debug_channels_are_on_from_the_first_step() {
    let parsed = parse_args(
        &args(&[
            "a.png",
            "--keys",
            "f",
            "--debug",
            "grid",
            "--debug",
            "boxes,net",
        ]),
        &GAME,
    )
    .unwrap();
    assert_eq!(
        parsed.script.steps,
        [Step::Debug("grid,boxes,net".into()), Step::Keys("f".into())]
    );
    let all = parse_args(&args(&["a.png", "--debug", "all"]), &GAME).unwrap();
    assert_eq!(all.script.steps, [Step::Debug("all".into())]);
    for bad in [
        &["a.png", "--debug"][..],
        &["a.png", "--debug", "Grid"],
        &["a.png", "--debug", "a,,b"],
    ] {
        assert!(parse_args(&args(bad), &GAME).is_err(), "{bad:?}");
    }
    assert!(usage("tools", &GAME, "").contains("  --debug CHANNELS     the debug view's channels"));
}

#[test]
fn rejects_bad_arguments() {
    for bad in [
        &[][..],
        &["a.png", "b.png"],
        &["a.png", "--keys"],
        &["a.png", "--keys", "NoSuchKey"],
        &["a.png", "--pad", "Nope"],
        &["a.png", "--pad", "South+Nope"],
        &["a.png", "--wait", "-1"],
        &["a.png", "--wait", "soon"],
        &["a.png", "--scale", "0"],
        &["a.png", "--scale", "9"],
        &["a.png", "--light"],
        &["a.png", "--bogus"],
        &["--bogus"],
    ] {
        assert!(parse_args(&args(bad), &GAME).is_err(), "{bad:?}");
    }
    // An option of no game's is unknown.
    let error = parse_args(&args(&["a.png", "--map"]), &[]).unwrap_err();
    assert_eq!(error, "unknown option: --map");
}

#[test]
fn the_usage_lists_the_games_options_and_notes() {
    let usage = usage("tools", &GAME, "Pictures of bought art stay private.");
    assert!(usage.starts_with("usage: tools frame-png <out.png> [steps] [options]\n"));
    assert!(usage.contains("  --scale N            whole-number scale, 1 to 8"));
    assert!(
        usage.contains("\n  --map                the map alone\n"),
        "{usage}"
    );
    assert!(
        usage.contains(
            "\n  --light NAME         fight in this light\n                       \
             whatever the battle says\n"
        ),
        "{usage}"
    );
    assert!(usage.ends_with("\n\nPictures of bought art stay private."));
    let plain = super::usage("shuyi", &[], "");
    assert!(
        plain.ends_with("whatever the player's keymap binds to it."),
        "{plain}"
    );
    assert!(
        plain.contains("  --act Confirm      press the game's action"),
        "{plain}"
    );
}

/// A game that shows a 2 × 1 picture and says what it was given.
struct Snapshot;

impl GameTools for Snapshot {
    fn frame_options(&self) -> &[GameOption] {
        &GAME
    }

    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        if options.iter().any(|o| o.flag == "--map") {
            return Err("--map: no battle on screen (title)".to_owned());
        }
        let width = scale.unwrap_or(2);
        Ok(Shot {
            image: Image::filled(width, 1, Rgb::new(1, 2, 3)),
            shows: format!("{} steps", script.steps.len()),
            warning: options.first().map(|o| format!("{o:?}")),
        })
    }

    fn lang(&self) -> Result<crate::GameLang, String> {
        Err("no languages".to_owned())
    }
}

/// A fresh empty directory under the system temp directory.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-frame-png-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn run_writes_the_games_picture_and_says_what_it_shows() {
    let dir = temp_dir("run");
    let options = parse_args(&args(&["out/a.png", "--keys", "f", "--scale", "3"]), &GAME).unwrap();
    let said = run(&dir, &options, &Snapshot, None).unwrap();
    assert_eq!(said, "frame-png: 1 steps → out/a.png (3×1)");
    let (w, h, rgba) = decode_png(&fs::read(dir.join("out/a.png")).unwrap()).unwrap();
    assert_eq!((w, h), (3, 1));
    assert_eq!(&rgba[..4], &[1, 2, 3, 255]);
    // The game's warning follows; its error is the command's.
    let options = parse_args(&args(&["b.png", "--light", "dusk"]), &GAME).unwrap();
    let said = run(&dir, &options, &Snapshot, None).unwrap();
    assert!(
        said.starts_with("frame-png: 0 steps → b.png (2×1)\nwarning: "),
        "{said}"
    );
    let options = parse_args(&args(&["c.png", "--map"]), &GAME).unwrap();
    let error = run(&dir, &options, &Snapshot, None).unwrap_err();
    assert_eq!(error, "--map: no battle on screen (title)");
    assert!(!dir.join("c.png").exists());
    // A folder that can't be made, or a file that can't be written.
    fs::write(dir.join("file"), "x").unwrap();
    let options = parse_args(&args(&["file/d.png"]), &GAME).unwrap();
    assert!(
        run(&dir, &options, &Snapshot, None)
            .unwrap_err()
            .starts_with("creating ")
    );
    fs::create_dir_all(dir.join("e.png")).unwrap();
    let options = parse_args(&args(&["e.png"]), &GAME).unwrap();
    assert!(
        run(&dir, &options, &Snapshot, None)
            .unwrap_err()
            .starts_with("writing ")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_one_bit_target_is_painted_as_its_display_shows_it() {
    let dir = temp_dir("target");
    let profiles = crate::contract::target::engine_profiles().unwrap();
    let options = parse_args(&args(&["a.png", "--target", "playdate"]), &GAME).unwrap();
    let playdate = Some(&profiles["playdate"].profile);
    assert_eq!(
        run(&dir, &options, &Snapshot, playdate).unwrap_err(),
        "the game's tools don't offer frame-png --target on a one-bit target \
         (GameTools::frame_one_bit)"
    );
    assert!(!dir.join("a.png").exists());
    // A target in colour shows the game's own frame.
    let desktop = Some(&profiles["desktop"].profile);
    let said = run(&dir, &options, &Snapshot, desktop).unwrap();
    assert_eq!(said, "frame-png: 0 steps → a.png (2×1)");
    let usage = usage("shuyi", &GAME, "");
    assert!(usage.contains("  --target ID          as target ID's display shows it"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_summary_warns_about_bought_art() {
    let frame = Image {
        width: 2,
        height: 1,
        rgba: vec![0; 8],
    };
    assert_eq!(
        summary("title → a.png", &frame, None),
        "frame-png: title → a.png (2×1)"
    );
    assert_eq!(
        summary("title → a.png", &frame, Some("bought art")),
        "frame-png: title → a.png (2×1)\nwarning: bought art"
    );
}

#[test]
fn a_16_bit_picture_without_alpha_decodes_to_rgba8() {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, 1, 1);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Sixteen);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&[0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc])
            .unwrap();
    }
    assert_eq!(
        decode_png(&out).unwrap(),
        (1, 1, vec![0x12, 0x56, 0x9a, 255])
    );
}

#[test]
fn a_step_the_harness_cant_play_is_refused() {
    assert!(Step::Keys("Enter Shift+Space".into()).check().is_ok());
    assert!(
        Step::Keys("Nope".into())
            .check()
            .unwrap_err()
            .starts_with("keys: ")
    );
    assert!(Step::Pad("South East+DpadDown".into()).check().is_ok());
    assert!(
        Step::Pad("South+Nope".into())
            .check()
            .unwrap_err()
            .starts_with("pad: ")
    );
    let wait = |seconds| Script::new(vec![Step::Wait(seconds)]);
    assert!(check(&wait(0.0)).is_ok());
    assert!(check(&wait(MAX_WAIT)).is_ok());
    for bad in [-0.5, f32::NAN, f32::INFINITY] {
        let error = check(&wait(bad)).unwrap_err();
        assert!(error.starts_with("step 1: wait: "), "{error}");
        assert!(
            error.ends_with("is not a number of seconds, 0 or more"),
            "{error}"
        );
    }
    // The Harness's longest wait: its 2000 frames.
    let error = check(&wait(MAX_WAIT + 0.1)).unwrap_err();
    assert!(
        error.starts_with("step 1: wait: at most 33.3 seconds"),
        "{error}"
    );
    let script = Script::new(vec![Step::Wait(1.0), Step::Keys("Nope".into())]);
    assert!(check(&script).unwrap_err().starts_with("step 2: keys: "));
    assert!(check(&Script::default()).is_ok());
}

#[test]
fn a_step_is_read_from_its_flag() {
    assert_eq!(
        parse_step("--keys", "Up"),
        Some(Ok(Step::Keys("Up".into())))
    );
    assert_eq!(
        parse_step("--script", "Up"),
        Some(Ok(Step::Keys("Up".into())))
    );
    assert_eq!(
        parse_step("--pad", "South"),
        Some(Ok(Step::Pad("South".into())))
    );
    assert_eq!(parse_step("--wait", "0.5"), Some(Ok(Step::Wait(0.5))));
    assert_eq!(
        parse_step("--act", "Confirm"),
        Some(Ok(Step::Act("Confirm".into())))
    );
    assert_eq!(
        parse_step("--act", ""),
        Some(Err("--act: no action named".into()))
    );
    assert_eq!(
        parse_step("--wait", "soon"),
        Some(Err("--wait: not a number of seconds: soon".into()))
    );
    let negative = parse_step("--wait", "-1").unwrap().unwrap_err();
    assert!(negative.starts_with("--wait: -1 is not"), "{negative}");
    // The longest wait is the Harness's, checked with the script.
    assert_eq!(parse_step("--wait", "100"), Some(Ok(Step::Wait(100.0))));
    let long = parse_args(&args(&["a.png", "--wait", "100"]), &[]).unwrap_err();
    assert!(long.starts_with("step 1: wait: at most 33.3"), "{long}");
    assert!(
        parse_step("--keys", "Nope")
            .unwrap()
            .unwrap_err()
            .starts_with("--keys: ")
    );
    assert_eq!(parse_step("--scale", "2"), None);
}

#[test]
fn a_crank_step_is_read_checked_and_kept_in_order() {
    for (text, degrees) in [("30", 30.0), ("-30", -30.0), ("0.5", 0.5)] {
        assert_eq!(parse_step("--crank", text), Some(Ok(Step::Crank(degrees))));
    }
    assert_eq!(
        parse_step("--crank", "far"),
        Some(Err("--crank: not a number of degrees: far".into()))
    );
    let nan = parse_step("--crank", "NaN").unwrap().unwrap_err();
    assert!(nan.starts_with("--crank: "), "{nan}");
    assert!(Step::Crank(f32::INFINITY).check().is_err());
    let parsed = parse_args(
        &args(&["a.png", "--pad", "South", "--crank", "-30", "--pad", "East"]),
        &[],
    )
    .unwrap();
    assert_eq!(
        parsed.script.steps,
        vec![
            Step::Pad("South".into()),
            Step::Crank(-30.0),
            Step::Pad("East".into())
        ]
    );
    assert!(parse_args(&args(&["a.png", "--crank", "far"]), &[]).is_err());
}

#[test]
fn a_new_shot_has_no_warning_and_a_new_script_its_steps() {
    let image = Image {
        width: 1,
        height: 1,
        rgba: vec![0, 0, 0, 255],
    };
    let literal = Shot {
        image: image.clone(),
        shows: "title".to_owned(),
        warning: None,
    };
    assert_eq!(Shot::new(image, "title"), literal);
    let steps = vec![Step::Keys("Enter".to_owned()), Step::Wait(0.5)];
    assert_eq!(Script::new(steps.clone()).steps, steps);
}

/// The committed reference picture of a line of wide and narrow glyphs.
const WIDE_REFERENCE: &str = "tests/fixtures/fonts/wide-line.png";

/// A line of narrow glyphs from the template's font and wide ones from our
/// fixture font, in two colours and on a coloured cell, drawn by the
/// raster as `frame-png` draws it: the same as its committed reference.
/// When it changes on purpose, the test writes the new picture beside the
/// old (`wide-line.new.png`): look at it, then move it over the old one.
#[test]
fn a_line_of_wide_and_narrow_glyphs_matches_its_reference() {
    use crate::font_atlas::{AtlasChars, build_wide_atlas, read_font};
    use shuyi_assets::font::CellWidths;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let narrow =
        read_font(&root.join("../../templates/shuyi-default/base/files-src/ter-u16n.bdf")).unwrap();
    let wide = read_font(&root.join("tests/fixtures/fonts/wide-16.bdf")).unwrap();
    let chars = AtlasChars::default().with_wide("口田日一");
    let atlas = build_wide_atlas(&narrow, Some(&wide), &chars);
    let png = encode_png(atlas.image.width, atlas.image.height, &atlas.image.rgba).unwrap();
    let widths = CellWidths::of(&atlas.def);
    let table = ImageTable::new(BTreeMap::new());
    let painter = Painter::new(atlas.def, &png, &table, |_| None::<&[u8]>, CLEAR).unwrap();
    let mut buf = GlyphBuffer::new(14, 1, Cell::new(' ', CLEAR, CLEAR)).with_widths(widths);
    let (gold, white) = (Rgb::new(250, 200, 60), Rgb::new(255, 255, 255));
    let x = buf.print(0, 0, "A口b田", white, CLEAR);
    let x = i32::from(x) + i32::from(buf.print(i32::from(x), 0, "日", gold, Rgb::new(40, 60, 120)));
    buf.print(x, 0, "1一!", white, CLEAR);
    let image = painter.render(&buf, 2);
    assert_eq!((image.width, image.height), (14 * 8 * 2, 16 * 2));
    assert_matches_reference(&image, WIDE_REFERENCE);
}

/// Panics unless `image` is the committed picture at `reference` (from the
/// crate's folder), writing the new picture beside it
/// (`<name>.new.png`) to look at and move over the old one when the
/// change is meant.
fn assert_matches_reference(image: &Image, reference: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(reference);
    let matches = fs::read(&path)
        .ok()
        .and_then(|bytes| decode_png(&bytes).ok())
        .is_some_and(|(w, h, rgba)| {
            (w, h, rgba) == (image.width, image.height, image.rgba.clone())
        });
    if !matches {
        let new = path.with_extension("new.png");
        fs::write(
            &new,
            encode_png(image.width, image.height, &image.rgba).unwrap(),
        )
        .unwrap();
        panic!(
            "the picture isn't its reference {reference}: the new picture is {}",
            new.display()
        );
    }
}

/// The committed pictures of one line drawn in Japanese and in Chinese.
const SETS_REFERENCES: [&str; 2] = [
    "tests/fixtures/fonts/wide-set-ja.png",
    "tests/fixtures/fonts/wide-set-zh.png",
];

/// An atlas with two wide sets from our fixture fonts, `ja` and
/// `zh-Hans`, each with its own `直`, made by `font-atlas` for a Japanese
/// pack and a Chinese one with its punctuation wide: `直` drawn in each
/// language is the shape of its set, and the Chinese line's quotes and
/// ellipsis are wide, each picture the same as its committed reference.
#[test]
fn a_character_draws_from_the_set_its_language_names() {
    use crate::font_atlas::{AtlasChars, build_atlas_with_sets, read_font};
    use shuyi_assets::font::CellWidths;
    use shuyi_assets::lang::{Lang, LangCode, LangFile, PackRules, from_files};
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let narrow =
        read_font(&root.join("../../templates/shuyi-default/base/files-src/ter-u16n.bdf")).unwrap();
    let fixture = |name: &str| read_font(&root.join("tests/fixtures/fonts").join(name)).unwrap();
    let (ja, zh) = (fixture("wide-16-ja.bdf"), fixture("wide-16-zh.bdf"));
    let (japanese, chinese) = ("直日", "“直简”……");
    let ui = |text: &str| format!(r#"[(key: "a.line", source: "Line", text: "{text}")]"#);
    let (ja_ui, zh_ui) = (ui(japanese), ui(chinese));
    let files = [
        ("en/ui.ron", r#"{"a.line": "Line"}"#),
        (
            "ja/lang.ron",
            r#"(name: "日", made_by: Machine, wide_font: Some("ja"))"#,
        ),
        ("ja/ui.ron", ja_ui.as_str()),
        (
            "zh-Hans/lang.ron",
            r#"(name: "简", made_by: Machine, wide_font: Some("zh-Hans"), wide_punctuation: true)"#,
        ),
        ("zh-Hans/ui.ron", zh_ui.as_str()),
    ]
    .map(|(path, source)| LangFile::new(path, Some(source)));
    let rules = PackRules::new(
        |_, _| None,
        &shuyi_assets::dialogue::NoTokens,
        shuyi_assets::dialogue::DialogueLimits::new(40, 3).with_max_text(200),
        &CellWidths::NARROW,
    );
    let lang: Lang = from_files(&files, None, str::to_owned, &rules).unwrap();
    let chars = AtlasChars::of_lang(&lang, "?");
    let atlas = build_atlas_with_sets(
        &narrow,
        &[(Some("ja"), &ja), (Some("zh-Hans"), &zh)],
        &chars,
    );
    assert_eq!(shuyi_assets::font::undrawn(&atlas.def, &lang), Vec::new());
    let png = encode_png(atlas.image.width, atlas.image.height, &atlas.image.rgba).unwrap();
    let base = CellWidths::of(&atlas.def);
    let table = ImageTable::new(BTreeMap::new());
    let painter = Painter::new(atlas.def, &png, &table, |_| None::<&[u8]>, CLEAR).unwrap();
    let white = Rgb::new(255, 255, 255);
    let mut images = Vec::new();
    for (code, text) in [("ja", japanese), ("zh-Hans", chinese)] {
        let info = &lang.pack(&LangCode::new(code).unwrap()).unwrap().info;
        let mut buf =
            GlyphBuffer::new(14, 1, Cell::new(' ', CLEAR, CLEAR)).with_widths(info.widths(&base));
        let x = buf.print(0, 0, text, white, CLEAR);
        buf.print(i32::from(x), 0, "ok", white, CLEAR);
        images.push(painter.render(&buf, 2));
    }
    // 直 starts the Japanese line, in cells 0 and 1, and follows a wide `“`
    // in the Chinese one, in cells 2 and 3: its two shapes differ.
    let glyph = |image: &Image, cell: u32| -> Vec<Option<[u8; 4]>> {
        let (from, to) = (cell * 8 * 2, (cell + 2) * 8 * 2);
        (0..image.height)
            .flat_map(|y| (from..to).map(move |x| image.pixel(x, y)))
            .collect()
    };
    assert_ne!(glyph(&images[0], 0), glyph(&images[1], 2));
    for (image, reference) in images.iter().zip(SETS_REFERENCES) {
        assert_matches_reference(image, reference);
    }
}

#[test]
fn a_drop_step_is_read_and_its_file_must_be_there() {
    // The tests run in the crate's folder.
    let here = "src/frame_png/tests.rs";
    assert_eq!(
        parse_step("--drop", here),
        Some(Ok(Step::Drop(here.into())))
    );
    let parsed = parse_args(&args(&["a.png", "--drop", here]), &[]).unwrap();
    assert_eq!(parsed.script.steps, [Step::Drop(here.into())]);
    assert_eq!(
        parse_step("--drop", " "),
        Some(Err("--drop: no file named".into()))
    );
    let missing = check(&Script::new(vec![
        Step::Wait(0.0),
        Step::Drop("no/such.wad".into()),
    ]));
    assert_eq!(
        missing.unwrap_err(),
        "step 2: drop: no/such.wad is no file in the game's folder"
    );
    assert!(check(&Script::new(vec![Step::Drop("src".into())])).is_err());
}

#[test]
fn a_dropped_file_is_the_projects_wherever_frame_png_runs() {
    let dir = temp_dir("drop");
    // The tests run in the crate's folder, which has no `levels/one.txt`.
    let drop = args(&["a.png", "--drop", "levels/one.txt"]);
    let options = parse_args(&drop, &GAME).unwrap();
    let error = run(&dir, &options, &Snapshot, None).unwrap_err();
    assert!(
        error.ends_with("is no file in the game's folder"),
        "{error}"
    );
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::write(dir.join("levels/one.txt"), "a level").unwrap();
    let said = run(&dir, &options, &Snapshot, None).unwrap();
    assert!(said.starts_with("frame-png: 1 steps → a.png"), "{said}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
#[cfg(unix)]
fn a_game_folder_whose_path_isnt_text_is_refused_by_name_not_misread() {
    use std::os::unix::ffi::OsStrExt;
    let root = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/shuyi-\xff-game"));
    let script = Script::new(vec![Step::Drop("level.txt".into())]);
    let error = check_at(&script, root).unwrap_err();
    assert!(
        error.starts_with("step 1: drop: level.txt: the game's folder "),
        "{error}"
    );
    assert!(error.ends_with("isn't UTF-8 text, as a dropped file's path must be"));
}

mod capture;
mod formats;

/// A proportional font's page: 24 × 8, its glyphs' boxes white.
const RUN_PAGE: &str = "fonts/boxes_0.png";
/// The cell font's picture, [`tiny_atlas`]'s.
const RUN_CELLS: &str = "fonts/tiny.png";

/// A proportional font of boxes on one 24 × 8 page, lines 8 pixels apart:
/// `A`, `V` and `B` 4 × 6 (`A` then `V` kerned a pixel closer), `j` 2 × 5
/// a pixel right and 3 down, the space 2 pixels; and its page, each
/// glyph's box white.
fn box_font() -> (ProportionalFont, Vec<u8>) {
    // (character, left edge on the page, width, height, offset, advance)
    let glyphs = [
        ('A', 0, 4, 6, (0, 0), 5),
        ('V', 4, 4, 6, (0, 0), 5),
        ('B', 8, 4, 6, (0, 0), 5),
        ('j', 12, 2, 5, (1, 3), 4),
        (' ', 0, 0, 0, (0, 0), 2),
    ];
    let mut font = ProportionalFont::new(8);
    font.baseline = 6;
    font.pages = vec!["boxes_0.png".into()];
    let mut rgba = vec![0; 24 * 8 * 4];
    for (c, x, w, h, offset, advance) in glyphs {
        let mut glyph = Glyph::new(0, ImageRect { x, y: 0, w, h }, advance);
        glyph.offset = offset;
        font.glyphs.insert(c, glyph);
        for py in 0..h {
            for px in x..x + w {
                let at = usize::try_from((py * 24 + px) * 4).unwrap();
                rgba[at..at + 4].copy_from_slice(&[255; 4]);
            }
        }
    }
    font.kerning.insert(('A', 'V'), -1);
    (font, encode_png(24, 8, &rgba).unwrap())
}

/// Text runs as `frame-png` paints them, at scale 2, on a blue ground of
/// 12 × 6 cells: `AVB jAB` plain in the page's white, outlined in gold
/// and black, shadowed in red 2 pixels right and down, `AB B` centred in
/// 88 pixels, and `AA?A` in the cell font `tiny_atlas` made a text font
/// with `insert_cells` (its `?` a column, its `A` a 4 × 4 box), cyan,
/// outlined. Review a change with `cargo insta review`.
#[test]
fn text_runs_match_their_reference() {
    use shuyi_ui::frame::text::{Shadow, TextAlign, TextStyle};
    let (atlas, atlas_png) = tiny_atlas();
    let (font, page_png) = box_font();
    let table = ImageTable::new(BTreeMap::from([
        (RUN_PAGE, ImageInfo::new(24, 8)),
        (RUN_CELLS, ImageInfo::new(24, 16)),
    ]));
    let mut fonts = FontTable::new();
    let boxes = fonts.insert("fonts/boxes", font, &table).unwrap();
    let cells = fonts.insert_cells("fonts/tiny", &atlas, table.id(RUN_CELLS).unwrap());
    let file = |path: &str| match path {
        RUN_PAGE => Some(page_png.clone()),
        RUN_CELLS => Some(atlas_png.clone()),
        _ => None,
    };
    let painter = Painter::new(atlas.clone(), &atlas_png, &table, file, CLEAR).unwrap();
    let ground = Rgb::new(40, 60, 120);
    let mut buf = GlyphBuffer::new(12, 6, Cell::new(' ', ground, ground));
    let (gold, black, red) = (
        Rgb::new(250, 200, 60),
        Rgb::new(0, 0, 0),
        Rgb::new(200, 40, 50),
    );
    let face = |id| fonts.get(id).unwrap();
    let text = "AVB jAB";
    let plain = TextStyle::new(boxes);
    let mut outlined = plain;
    outlined.color = Some(gold);
    outlined.outline = Some(black);
    let mut shadowed = plain;
    shadowed.shadow = Some(Shadow::new(red, 2, 2));
    let mut centred = outlined;
    centred.max_width = Some(88);
    centred.align = TextAlign::Center;
    let mut in_cells = TextStyle::new(cells);
    in_cells.color = Some(Rgb::new(90, 220, 240));
    in_cells.outline = Some(black);
    let runs = [
        (boxes, text, (4, 4), plain),
        (boxes, text, (4, 18), outlined),
        (boxes, text, (4, 32), shadowed),
        (boxes, "AB B", (4, 48), centred),
        (cells, "AA?A", (4, 64), in_cells),
    ];
    for (font, text, at, style) in runs {
        assert!(
            buf.add_text(face(font), text, at, &style).is_some(),
            "{text}"
        );
    }
    assert_eq!(buf.texts().len(), 5);
    assert!(buf.texts().iter().all(|run| !run.cut));
    let image = painter.render(&buf, 2);
    let png = encode_png(image.width, image.height, &image.rgba).unwrap();
    insta::assert_binary_snapshot!("text_runs.png", png);
}

/// The menu's text look (`menu::text`) as `frame-png` paints it, at scale
/// 3, in a palette of its own (dark panel, white text, grey dim text, an
/// orange warning, a blue focus bar) and [`box_font`] with a black shadow a pixel
/// right and down: three items scrolled to show the middle three of
/// five, the first shown dim with a warning after it, the second focused
/// with an aside, and its note under them; bars at the top and the
/// bottom for the items scrolled out. Review a change with `cargo insta
/// review`.
#[test]
fn the_menus_text_look_matches_its_reference() {
    use shuyi_ui::GameData as _;
    use shuyi_ui::frame::color::{EngineColor, Palette};
    use shuyi_ui::frame::text::{Shadow, TextStyle};
    use shuyi_ui::widgets::menu::{Label, MenuItemView, MenuView, SuffixKind, text};
    let (atlas, atlas_png) = tiny_atlas();
    let (font, page_png) = box_font();
    let table = ImageTable::new(BTreeMap::from([
        (RUN_PAGE, ImageInfo::new(24, 8)),
        (RUN_CELLS, ImageInfo::new(24, 16)),
    ]));
    let mut ctx = shuyi_ui::toy::ctx();
    let colors = [
        (EngineColor::Panel, [30, 34, 48]),
        (EngineColor::Text, [240, 240, 240]),
        (EngineColor::TextDim, [120, 124, 136]),
        (EngineColor::Warning, [250, 150, 40]),
        (EngineColor::Focus, [70, 130, 230]),
        (EngineColor::Border, [90, 94, 110]),
    ];
    let mut def = ctx.game.palette_def().clone();
    for (color, rgb) in colors {
        def.colors.insert(color.name().to_owned(), rgb);
    }
    ctx.palette = Palette::new::<EngineColor>(&def).unwrap();
    let boxes = ctx.game.fonts.insert("fonts/boxes", font, &table).unwrap();
    let file = |path: &str| (path == RUN_PAGE).then(|| page_png.clone());
    let painter = Painter::new(atlas, &atlas_png, &table, file, CLEAR).unwrap();
    let item = |label: &str| MenuItemView::new(Label::Text(label.into()));
    let mut items: Vec<_> = ["AB", "VAB", "BjA", "AVB", "B"].map(item).into();
    items[1].enabled = false;
    items[1].suffix = Some(("B".to_owned(), SuffixKind::Warning));
    items[2].focused = true;
    items[2].suffix = Some(("AV".to_owned(), SuffixKind::Aside));
    items[2].note = Some("jAB AB".to_owned());
    let mut view = MenuView::new(items);
    (view.first_shown, view.shown) = (1, 3);
    let mut style = TextStyle::new(boxes);
    style.shadow = Some(Shadow::new(Rgb::new(0, 0, 0), 1, 1));
    let mut buf = GlyphBuffer::new(6, 3, Cell::new(' ', CLEAR, CLEAR));
    let (w, h) = text::size(&ctx, &view, &style);
    // "BjA" and "AV" are 14 and 9 pixels, each a pixel more with the shadow.
    assert_eq!((w, h), (15 + 4 + 10 + 8, 3 * 8 + 8 + 8));
    text::paint(&ctx, &view, &mut buf, (4, 4), &style);
    assert_eq!(buf.texts().len(), 6);
    assert!(buf.texts().iter().all(|run| !run.cut));
    let image = painter.render(&buf, 3);
    let png = encode_png(image.width, image.height, &image.rgba).unwrap();
    insta::assert_binary_snapshot!("menu_text_look.png", png);
}

/// Each step flag of ticket 3472, as `run`, `scene`, `frame-png` and
/// `attach` read them.
#[test]
fn each_held_and_pointer_flag_gives_its_step() {
    let flags: &[(&str, &str, &str)] = &[
        ("--down", "Right", r#"down("Right")"#),
        ("--up", "Right", r#"up("Right")"#),
        ("--pad-down", "South", r#"pad_down("South")"#),
        ("--pad-up", "South", r#"pad_up("South")"#),
        ("--act-down", "Jump", r#"act_down("Jump")"#),
        ("--act-up", "Jump", r#"act_up("Jump")"#),
        (
            "--hold",
            "Right:0.5",
            r#"hold(keys: "Right", seconds: 0.5)"#,
        ),
        ("--hold", "pad:South:1", r#"hold(pad: "South", seconds: 1)"#),
        ("--hold", "act:Jump:1", r#"hold(act: "Jump", seconds: 1)"#),
        ("--point", "8,16", "point(x: 8, y: 16)"),
        ("--click", "8, 16", "click(x: 8, y: 16)"),
        ("--click-text", "Play", r#"click_text("Play")"#),
        ("--click-hit", "0:2", "click_hit(widget: 0, item: 2)"),
        ("--wheel", "-2", "wheel(-2)"),
        ("--pointer-down", "", "pointer_down"),
        ("--pointer-up", "", "pointer_up"),
        ("--leave-pointer", "", "leave_pointer"),
    ];
    for (flag, value, written) in flags {
        let mut steps = Vec::new();
        let taken = more_step(&mut steps, flag, &mut || Ok((*value).to_owned()));
        assert_eq!(taken, Ok(true), "{flag}");
        let shown = steps[0].to_string();
        assert!(!shown.is_empty(), "{flag}");
        assert_eq!(shown.split('(').next(), written.split('(').next(), "{flag}");
    }
    assert_eq!(
        more_step(&mut Vec::new(), "--nope", &mut || Ok(String::new())),
        Ok(false)
    );
}

#[test]
fn right_and_double_change_the_click_before_them_and_nothing_else() {
    let none = &mut || Ok(String::new());
    let mut steps = Vec::new();
    more_step(&mut steps, "--click-hit", &mut || Ok("1:2".to_owned())).unwrap();
    more_step(&mut steps, "--right", none).unwrap();
    more_step(&mut steps, "--double", none).unwrap();
    assert_eq!(
        steps,
        [Step::ClickHit {
            widget: 1,
            item: 2,
            right: true,
            double: true
        }]
    );
    let mut steps = vec![Step::Wheel(1)];
    for flag in ["--right", "--double"] {
        let error = more_step(&mut steps, flag, none).unwrap_err();
        assert!(error.contains("right after a click"), "{error}");
    }
}

#[test]
fn a_wrong_step_value_says_what_to_write() {
    for (flag, value, said) in [
        ("--hold", "Right", "NAME:SECONDS"),
        ("--hold", "Right:soon", "NAME:SECONDS"),
        ("--hold", "mouse:Left:1", "NAME:SECONDS"),
        ("--point", "8", "X,Y"),
        ("--click", "a,b", "X,Y"),
        ("--click-hit", "7", "WIDGET:ITEM"),
        ("--wheel", "up", "whole number"),
    ] {
        let mut steps = Vec::new();
        let error = more_step(&mut steps, flag, &mut || Ok(value.to_owned())).unwrap_err();
        assert!(error.contains(said), "{flag} {value}: {error}");
        assert_eq!(steps, []);
    }
}

#[test]
fn what_a_script_leaves_down_is_said() {
    let script = |steps: Vec<Step>| Script::new(steps);
    assert_eq!(
        held_limit(&script(vec![
            Step::Down("Right".to_owned()),
            Step::Up("Right".to_owned())
        ])),
        None
    );
    let limit = held_limit(&script(vec![Step::Down("Right".to_owned())])).unwrap();
    assert!(
        limit.contains("Right") && limit.contains("one more frame"),
        "{limit}"
    );
}

/// A 64 × 64 ring of one-pixel stripes, drawn as `frame-png` draws it at
/// 64, 32 and 16 pixels: its own pixels, then each size its settings list
/// (ticket 3851). Review a change with `cargo insta review`.
#[test]
fn a_picture_at_three_sizes_matches_its_reference() {
    use shuyi_assets::bundle::{Bundle, Layer as Files};
    use shuyi_assets::image::sizes::downscale;
    use shuyi_ui::frame::{Layer, Rect, Sprite};
    let mut rgba = Vec::new();
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let from = (x - 32).pow(2) + (y - 32).pow(2);
            let stripe = (x + y) % 2 == 0;
            rgba.extend(match from {
                400..=900 if stripe => [250, 200, 60, 255],
                400..=900 => [200, 40, 50, 255],
                _ => [0, 0, 0, 0],
            });
        }
    }
    let ring: &'static [u8] = encode_png(64, 64, &rgba).unwrap().leak();
    let bundle = Bundle::new(vec![Files::table(
        "base",
        Box::leak(Box::new([
            ("ring.png", ring),
            ("ring.png.meta", &b"(sizes: (px: [32, 16]))"[..]),
        ])),
    )]);
    let table = ImageTable::load(&bundle, &[]).unwrap();
    let (atlas, atlas_png) = tiny_atlas();
    let read = |path: &str| bundle.bytes(path);
    let painter = Painter::new(atlas, &atlas_png, &table, read, CLEAR).unwrap();
    let mut buf = GlyphBuffer::new(15, 4, Cell::new(' ', CLEAR, CLEAR));
    let id = table.id("ring.png").unwrap();
    for (x, side) in [(0, 64), (68, 32), (104, 16)] {
        let (src, dest) = (Rect::new(0, 0, 64, 64), Rect::new(x, 0, side, side));
        buf.add_sprite(Sprite::new(id, src, dest, Layer::Under));
    }
    let image = painter.render(&buf, 1);
    for (left, side) in [(68, 32), (104, 16)] {
        let made = downscale(64, 64, &rgba, (side, side));
        // The ring's top, where it is opaque: the size's own pixels.
        let (x, y) = (side / 2, side / 8);
        let at = usize::try_from(4 * (y * side + x)).unwrap();
        assert_eq!(made[at + 3], 255);
        assert_eq!(image.pixel(left + x, y).unwrap()[..3], made[at..at + 3]);
    }
    let png = encode_png(image.width, image.height, &image.rgba).unwrap();
    insta::assert_binary_snapshot!("picture_sizes.png", png);
}
