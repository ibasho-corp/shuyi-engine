//! The probe's format, its import settings and its metadata, as an
//! outside crate's own tests check them.

use std::path::Path;

use shuyi::assets::{Bundle, Format, Formats, Layer};
use shuyi_cli::catalog::{ModuleCrate, skill_of};

use super::*;

/// A small file.
const HELLO: &[u8] = b"probe\n# a comment\ngreeting = hello from outside\ncolour = teal\n";

/// The files of a bundle with `hello.probe` in two folders, one of them
/// shouting, sorted by path as `Layer::table` needs.
static FILES: &[(&str, &[u8])] = &[
    ("hello.probe", HELLO),
    ("loud/_folder.meta", b"(shout: (shout: true))"),
    ("loud/hello.probe", HELLO),
];

fn bundle() -> Bundle {
    Bundle::new(vec![Layer::table("files", FILES)])
}

fn probe_formats() -> Formats {
    let mut probe = Formats::new();
    crate::formats(&mut probe).unwrap();
    probe
}

#[test]
fn a_small_file_decodes() {
    let def = ProbeText.decode(&AssetPath::new("hello.probe"), HELLO, &DecodeCx::new());
    let expected = ProbeDef {
        greeting: "hello from outside".into(),
        lines: vec![("colour".into(), "teal".into())],
    };
    assert_eq!(def, Ok(expected));
}

#[test]
fn a_broken_file_is_refused_with_each_error_and_its_line() {
    let file = AssetPath::new("broken.probe");
    let cx = DecodeCx::new();
    let errors = ProbeText.decode(&file, b"hello\n", &cx).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].line, Some(1));
    assert!(errors[0].message.contains("starts with"), "{errors:?}");

    let errors = ProbeText
        .decode(&file, b"probe\ngreeting = hi\nno equals\nnor here\n", &cx)
        .unwrap_err();
    let lines: Vec<Option<u32>> = errors.iter().map(|e| e.line).collect();
    assert_eq!(lines, [Some(3), Some(4)]);

    let errors = ProbeText.decode(&file, b"probe\n", &cx).unwrap_err();
    assert!(errors[0].message.contains("greeting"), "{errors:?}");

    // Bytes that aren't text: the engine's `TextFormat` refuses them.
    assert!(ProbeText.decode(&file, b"\xff", &cx).is_err());
}

#[test]
fn the_formats_load_it_with_the_import_settings_of_its_folder() {
    let formats = probe_formats();
    assert_eq!(formats.ids::<ProbeDef>(), ["probe-text"]);
    assert_eq!(formats.import_settings_sections(), ["shout"]);
    let bundle = bundle();
    let problems = formats.check_import_settings(&bundle);
    assert!(problems.is_empty(), "{problems:?}");
    let quiet: ProbeDef = formats.load(&bundle, "hello.probe").unwrap();
    assert_eq!(quiet.greeting, "hello from outside");
    let loud: ProbeDef = formats.load(&bundle, "loud/hello.probe").unwrap();
    assert_eq!(loud.greeting, "HELLO FROM OUTSIDE");
}

#[test]
fn its_formats_join_the_engines_standard_ones() {
    let mut standard = Formats::standard();
    assert_eq!(crate::formats(&mut standard), Ok(()));
    // A second call is refused: the format is registered already.
    assert!(crate::formats(&mut standard).is_err());
}

#[test]
fn its_metadata_is_the_shape_the_catalog_reads() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let module = ModuleCrate::read(dir)
        .unwrap()
        .expect("[package.metadata.shuyi]");
    assert_eq!(module.name, "shuyi-probe");
    assert_eq!(module.feature(), "probe");
    assert_eq!(module.info.answers, []);
    assert_eq!(module.info.serves, ["top-down-grid"]);
    assert_eq!(module.info.formats.as_deref(), Some("shuyi_probe::formats"));
}

#[test]
fn its_skill_is_the_one_in_its_package() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(skill_of(dir, "shuyi-probe"), Some(dir.join("skill")));
}
