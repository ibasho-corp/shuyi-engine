use shuyi_assets::lang::Lang;

use super::*;
use crate::codec::decode_png;
use crate::frame_png::{Script, Shot as Painted};
use crate::game::{GameArg, GameLang};
use crate::project::Config;

/// A fresh empty folder under the system temp folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Paints a square of `--scale`'s grey, 16 pixels on a side; `--scale 7`
/// fails.
struct Greys;

impl GameTools for Greys {
    fn frame_options(&self) -> &[GameOption] {
        &[]
    }

    fn frame(&self, _: &[GameArg], _: &Script, scale: Option<u32>) -> Result<Painted, String> {
        let grey = scale.unwrap_or(1);
        if grey == 7 {
            return Err("the game fails".to_owned());
        }
        let grey = u8::try_from(grey * 20).unwrap();
        let image = Image::filled(16, 16, [grey, grey, grey, 0xff]);
        Ok(Painted::new(image, "square"))
    }

    fn lang(&self) -> Result<GameLang, String> {
        Ok(GameLang {
            lang: Lang::default(),
            variants: Vec::new(),
        })
    }
}

/// A project in `root` whose gallery names each of `entries` with its
/// `--scale`.
fn project(root: &Path, entries: &[(&str, &str)]) -> Project {
    let gallery = entries
        .iter()
        .map(|(name, scale)| {
            let args = vec!["--scale".to_owned(), (*scale).to_owned()];
            ((*name).to_owned(), Shot::new(args))
        })
        .collect();
    let config = Config {
        gallery,
        ..Config::default()
    };
    Project::new(root, config)
}

fn drawn(project: &Project, only: &[&str]) -> Drawn {
    let only: Vec<String> = only.iter().map(|p| (*p).to_owned()).collect();
    draw(project, &Greys, &only, Path::new("out")).unwrap()
}

fn size(file: &Path) -> (u32, u32) {
    let (width, height, _) = decode_png(&fs::read(file).unwrap()).unwrap();
    (width, height)
}

#[test]
fn the_report_groups_changed_new_and_same() {
    let dir = scratch("gallery-groups");
    let first = project(&dir, &[("a", "1"), ("b", "2"), ("c", "3")]);
    let made = drawn(&first, &[]);
    assert_eq!(made.new, ["a", "b", "c"]);
    assert_eq!(
        made.report(),
        "frame-png: → out\nnew: 1 a, 2 b, 3 c\nsheet: out/changed.png"
    );

    let again = drawn(&first, &[]);
    assert_eq!(again.same, ["a", "b", "c"]);
    assert_eq!(again.report(), "frame-png: same (3) → out");
    assert!(!dir.join("out/changed.png").exists());

    // One changed: no sheet, and no numbers.
    let one = drawn(&project(&dir, &[("a", "4"), ("b", "2"), ("c", "3")]), &[]);
    assert_eq!(one.report(), "frame-png: → out\nchanged: a\nsame (2)");
    assert!(!dir.join("out/changed.png").exists());

    // The changed are listed, and numbered, before the new.
    let two = drawn(&project(&dir, &[("a", "4"), ("c", "5"), ("d", "1")]), &[]);
    assert_eq!(
        (two.changed.as_slice(), two.new.as_slice()),
        (&["c".to_owned()][..], &["d".to_owned()][..])
    );
    let report = two.report();
    assert!(
        report.starts_with("frame-png: → out\nchanged: 1 c\nnew: 2 d\nsame (1)\n"),
        "{report}"
    );
    let (_, _, sheet) = decode_png(&fs::read(dir.join("out/changed.png")).unwrap()).unwrap();
    // Two cells of 16 × 16 under their strips, `c`'s grey first.
    let greys: Vec<u8> = sheet.chunks(4).map(|p| p[0]).collect();
    let at = |grey| greys.iter().position(|g| *g == grey).unwrap() % 38;
    assert!(at(100) < at(20), "{} {}", at(100), at(20));
}

#[test]
fn a_thirteenth_picture_goes_on_a_second_sheet_and_the_next_run_removes_both() {
    let dir = scratch("gallery-pages");
    let names: Vec<String> = (10..23).map(|n| format!("s{n}")).collect();
    let entries: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "1")).collect();
    let project = project(&dir, &entries);
    let made = drawn(&project, &[]);
    assert_eq!(made.sheets, ["changed.png", "changed-2.png"]);
    // 12 in 4 columns and 3 rows, then 1.
    assert_eq!(size(&dir.join("out/changed.png")), (74, 98));
    assert_eq!(size(&dir.join("out/changed-2.png")), (20, 34));
    assert!(made.report().contains("13 s22"));

    assert_eq!(drawn(&project, &[]).sheets, Vec::<String>::new());
    assert!(!dir.join("out/changed.png").exists());
    assert!(!dir.join("out/changed-2.png").exists());
}

#[test]
fn only_draws_what_it_names_and_an_unmatched_name_is_an_error() {
    let dir = scratch("gallery-only");
    let entries = [("shop-buy", "1"), ("shop-sell", "2"), ("title", "3")];
    let first = project(&dir, &entries);
    assert_eq!(drawn(&first, &["title"]).new, ["title"]);
    assert!(!dir.join("out/shop-buy.png").exists());
    let title = fs::read(dir.join("out/title.png")).unwrap();

    let changed = project(
        &dir,
        &[("shop-buy", "1"), ("shop-sell", "2"), ("title", "4")],
    );
    assert_eq!(drawn(&changed, &["shop-*"]).new, ["shop-buy", "shop-sell"]);
    assert_eq!(fs::read(dir.join("out/title.png")).unwrap(), title);

    let only = ["title".to_owned(), "shop".to_owned()];
    assert_eq!(
        draw(&changed, &Greys, &only, Path::new("out")).unwrap_err(),
        "--only shop: shuyi.ron's `gallery` has no such entry: it has shop-buy, shop-sell, title"
    );
    assert!(draw(&project(&dir, &[]), &Greys, &[], Path::new("out")).is_err());
}

#[test]
fn a_failing_entry_is_named_and_the_others_are_drawn() {
    let dir = scratch("gallery-fails");
    let mut project = project(&dir, &[("a", "1"), ("b", "7"), ("d", "2")]);
    project
        .config
        .gallery
        .insert("c".to_owned(), Shot::new(vec!["--wait".to_owned()]));
    let made = drawn(&project, &[]);
    assert_eq!(made.new, ["a", "d"]);
    let failed: Vec<&str> = made.failed.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(failed, ["b", "c"]);
    assert_eq!(made.failed[0].1, "the game fails");
    assert!(
        made.failed[1].1.starts_with("shuyi.ron's `gallery`, `c`: "),
        "{}",
        made.failed[1].1
    );
    assert!(dir.join("out/a.png").exists() && !dir.join("out/b.png").exists());
}

#[test]
fn a_picture_written_with_another_compression_is_the_same() {
    let dir = scratch("gallery-compression");
    let project = project(&dir, &[("a", "1")]);
    drawn(&project, &[]);
    let file = dir.join("out/a.png");
    let (width, height, rgba) = decode_png(&fs::read(&file).unwrap()).unwrap();
    let mut other = Vec::new();
    let mut encoder = png::Encoder::new(&mut other, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::NoCompression);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&rgba).unwrap();
    writer.finish().unwrap();
    assert_ne!(other, fs::read(&file).unwrap());
    fs::write(&file, &other).unwrap();

    assert_eq!(drawn(&project, &[]).same, ["a"]);
    assert_eq!(fs::read(&file).unwrap(), other);
    // A file that is no picture has changed.
    fs::write(&file, b"no picture").unwrap();
    assert_eq!(drawn(&project, &[]).changed, ["a"]);
}

#[test]
fn the_part_parses_as_shots_does_and_no_entry_takes_a_sheets_name() {
    let text = r#"(gallery: {"shop-1": (args: ["--scale", "1"]), "changed-of-mind": (args: [])})"#;
    assert_eq!(Config::parse(text).unwrap().gallery.len(), 2);
    for (name, why) in [
        ("Shop", "is no shot's name"),
        ("changed", "is the name of a sheet"),
        ("changed-2", "is the name of a sheet"),
    ] {
        let error = Config::parse(&format!(r#"(gallery: {{"{name}": (args: [])}})"#)).unwrap_err();
        assert!(
            error.starts_with("gallery: `") && error.contains(why),
            "{error}"
        );
    }
}
