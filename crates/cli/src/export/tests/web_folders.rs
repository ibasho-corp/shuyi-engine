//! Which folder the web build's music and voice come from (ticket 4811),
//! and the web package each case makes.

use std::path::PathBuf;

use super::super::web::WEB;
use super::super::web_folders::Folders;
use super::*;
use crate::web::Part;

/// A folder for test `name`, holding `files`, each with its contents.
fn game(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("shuyi-4811-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    for (path, text) in files {
        write(&root, path, text);
    }
    root
}

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn rules() -> Web {
    Web {
        music: Some("music".to_owned()),
        voice: Some("voice".to_owned()),
        ..Web::default()
    }
}

/// What `items` give the music and voice of the project at `root`.
fn given(root: &Path, items: &[Beside]) -> (Option<String>, Option<String>) {
    let folders = Folders::of(root, &rules(), items).unwrap();
    let own = |part| folders.given(part).map(str::to_owned);
    (own(Part::Music), own(Part::Voice))
}

fn refusal(root: &Path, items: &[Beside]) -> String {
    let refused = Folders::of(root, &rules(), items).unwrap_err();
    assert_eq!(refused.code(), codes::PROJECT_FILE);
    refused.message()
}

#[test]
fn a_folder_that_ships_under_the_web_folders_name_is_where_it_comes_from() {
    let root = game(
        "names",
        &[
            ("private/files/music/a.ogg", "a"),
            ("recordings/voice/en/b.ogg", "b"),
            ("final/b.ogg", "b"),
        ],
    );
    // By a `name`, and by the folder's own without one, for each part.
    let named = beside("private/files/music", Some("music"), false);
    let own = beside("recordings/voice", None, false);
    assert_eq!(
        given(&root, &[named, own]),
        (
            Some("private/files/music".to_owned()),
            Some("recordings/voice".to_owned())
        )
    );
    assert_eq!(
        given(&root, &[beside("final", Some("voice"), false)]),
        (None, Some("final".to_owned()))
    );
    // None, another name, and the web folder itself give nothing.
    assert_eq!(given(&root, &[]), (None, None));
    let other = beside("private/files/music", None, false);
    let other = Beside {
        name: Some("tracks".to_owned()),
        ..other
    };
    let itself = beside("./music/", None, true);
    assert_eq!(given(&root, &[other, itself]), (None, None));
    // A web build with no such folder takes none.
    let folders = Folders::of(
        &root,
        &Web::default(),
        &[beside("final", Some("music"), false)],
    );
    assert_eq!(folders.unwrap(), Folders::default());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_folder_is_matched_however_it_is_written_and_wherever_it_is() {
    let root = game(
        "outside",
        &[("inner/keep", ""), ("shared/music/a.ogg", "a")],
    );
    let inner = root.join("inner");
    // Outside the game's own folder.
    let outside = beside("../shared/music", None, false);
    let mut web = rules();
    web.music = Some("./music\\".to_owned());
    let folders = Folders::of(&inner, &web, std::slice::from_ref(&outside)).unwrap();
    assert_eq!(folders.given(Part::Music), Some("../shared/music"));
    assert!(folders.feeds(&outside, &web));
    // The same folder under another name ships as any other item does.
    let again = beside("../shared/music", Some("extras"), false);
    assert!(!folders.feeds(&again, &web));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_missing_folder_is_refused_by_name_unless_it_is_optional() {
    let root = game("missing", &[]);
    let missing = beside("private/files/music", Some("music"), false);
    let why = refusal(&root, &[missing]);
    assert!(why.contains("`private/files/music`"), "{why}");
    assert!(why.contains("`web.music`"), "{why}");
    let optional = beside("private/files/music", Some("music"), true);
    assert_eq!(given(&root, &[optional]), (None, None));
    // A file is no folder of the web build's.
    write(&root, "notes", "n");
    assert_eq!(
        given(&root, &[beside("notes", Some("music"), false)]),
        (None, None)
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn two_folders_under_one_name_are_refused_naming_both() {
    let root = game("two", &[("one/a.ogg", "a"), ("two/a.ogg", "a")]);
    let why = refusal(
        &root,
        &[
            beside("one", Some("music"), false),
            beside("two", Some("music"), false),
        ],
    );
    assert!(why.contains("`one`") && why.contains("`two`"), "{why}");
    // Names alike but for case are one folder on some systems alone.
    let why = refusal(&root, &[beside("one", Some("Music"), false)]);
    assert!(why.contains("`Music`") && why.contains("`music`"), "{why}");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_track_of_the_projects_folder_is_never_left_out_without_a_word() {
    let root = game(
        "lost",
        &[
            ("kept/a.ogg", "a"),
            ("music/a.ogg", "a"),
            ("music/notes.txt", "not shipped"),
            ("clips/en/l.ron", "l"),
            ("voice/en/l.ron", "other"),
        ],
    );
    let music = beside("kept", Some("music"), false);
    let voice = beside("clips", Some("voice"), false);
    // The same track in both is one track.
    assert_eq!(
        given(&root, std::slice::from_ref(&music)).0.as_deref(),
        Some("kept")
    );
    let why = refusal(&root, &[voice]);
    assert!(
        why.contains("`voice/en/l.ron`") && why.contains("`clips/en/l.ron`"),
        "{why}"
    );
    write(&root, "music/b.ogg", "b");
    let why = refusal(&root, std::slice::from_ref(&music));
    assert!(
        why.contains("`music/b.ogg`") && why.contains("`kept`"),
        "{why}"
    );
    // A name alike but for case is another file.
    fs::remove_file(root.join("music/b.ogg")).unwrap();
    fs::rename(root.join("music/a.ogg"), root.join("music/A.ogg")).unwrap();
    let why = refusal(&root, &[music]);
    assert!(why.contains("`music/A.ogg`"), "{why}");
    fs::remove_dir_all(&root).unwrap();
}

/// The web export of a game holding `files` and shipping `items`, packaged
/// with a stand-in binary: its context and its zip's names.
fn exported(
    name: &str,
    files: &[(&str, &str)],
    items: &[Beside],
    edition: Option<&str>,
) -> (ExportCx, ExportReport, Vec<String>) {
    let mut cx = cx(name, "web");
    cx.root = cx.out.join("game");
    cx.out = cx.out.join("export");
    for (path, text) in files {
        write(&cx.root, path, text);
    }
    write(
        &cx.root,
        "target/wasm32-unknown-unknown/debug/hello-grid.wasm",
        "wasm",
    );
    let mut rules = cx.web.clone().unwrap();
    rules.music = Some("music".to_owned());
    rules.voice = Some("voice".to_owned());
    cx.web = Some(rules.clone());
    let mut part = crate::project::Config::parse("(export: ())")
        .unwrap()
        .export
        .unwrap();
    let mut demo = None;
    match edition {
        Some(beside) => {
            let text =
                format!("(editions: {{\"demo\": (default_features: true, beside: [{beside}])}})");
            let config = crate::project::Config::parse(&text).unwrap();
            demo = config.editions.get("demo").cloned();
        }
        None => part.beside = items.to_vec(),
    }
    let edition = demo.as_ref().map(|edition| ("demo", edition));
    let (beside, folders) = beside_of(&cx.root, &WEB, Some(&part), edition, Some(&rules)).unwrap();
    cx.beside = beside;
    cx.web_folders = folders;
    let options = crate::web::Options {
        folders: cx.web_folders.clone(),
        ..crate::web::Options::default()
    };
    crate::web::package(
        &crate::wasm_opt::RealWasmOpt,
        &rules,
        cx.app.as_ref(),
        &cx.root,
        &cx.root.join("target"),
        &options,
        &[],
    )
    .unwrap();
    let report = super::super::web::pack(&cx, &rules, &cx.root.join(&rules.dist)).unwrap();
    let zip = fs::read(cx.out.join(&report.package)).unwrap();
    let names = archive::zip_names(&zip).unwrap();
    (cx, report, names)
}

/// The music and voice files of `names`.
fn sounds(names: &[String]) -> Vec<&str> {
    names
        .iter()
        .map(String::as_str)
        .filter(|name| name.starts_with("music") || name.starts_with("voice"))
        .collect()
}

fn done(cx: &ExportCx) {
    fs::remove_dir_all(cx.out.parent().unwrap()).unwrap();
}

#[test]
fn a_web_package_holds_tracks_and_voices_kept_elsewhere_once() {
    let items = [
        beside("private/files/music", Some("music"), false),
        beside("recordings/final", Some("voice"), false),
    ];
    let (cx, report, names) = exported(
        "kept-elsewhere",
        &[
            ("private/files/music/a.ogg", "a"),
            ("private/files/music/draft.wav", "not a track"),
            ("recordings/final/en/l.ogg", "l"),
            ("recordings/final/en/l.ron", "l"),
        ],
        &items,
        None,
    );
    assert_eq!(
        sounds(&names),
        ["music/a.ogg", "voice/en/l.ogg", "voice/en/l.ron"]
    );
    assert!(report.beside.is_empty(), "{:?}", report.beside);
    let shipped = WEB.shipped(&cx, &report);
    for (file, source) in [
        ("music/a.ogg", "export.beside: private/files/music/a.ogg"),
        ("voice/en/l.ron", "export.beside: recordings/final/en/l.ron"),
    ] {
        assert_eq!(shipped.sources[file].1, source);
    }
    // A desktop package copies each under the same name.
    let folder = cx.out.join("desktop");
    fs::create_dir_all(&folder).unwrap();
    let desktop = ExportCx {
        beside: items.to_vec(),
        ..cx.clone()
    };
    desktop.copy_beside(&|_| folder.clone()).unwrap();
    assert!(folder.join("music/a.ogg").is_file());
    assert!(folder.join("voice/en/l.ogg").is_file());
    done(&cx);
}

#[test]
fn a_web_package_of_the_projects_own_folders_is_as_it_was() {
    let files = [("music/a.ogg", "a"), ("voice/l.ogg", "l")];
    for (name, items) in [
        ("own-listed", vec![beside("music", None, false)]),
        ("own-unlisted", Vec::new()),
    ] {
        let (cx, report, names) = exported(name, &files, &items, None);
        assert_eq!(sounds(&names), ["music/a.ogg", "voice/l.ogg"]);
        assert_eq!(report.beside, []);
        let shipped = WEB.shipped(&cx, &report);
        assert_eq!(shipped.sources["music/a.ogg"].1, "web.music: music/a.ogg");
        assert_eq!(shipped.sources["voice/l.ogg"].1, "web.voice: voice/l.ogg");
        done(&cx);
    }
}

#[test]
fn an_optional_folder_that_is_missing_ships_an_empty_one() {
    let items = [
        beside("private/music", Some("music"), true),
        beside("private/voice", Some("voice"), true),
    ];
    let (cx, _, names) = exported("optional", &[], &items, None);
    assert_eq!(sounds(&names), Vec::<&str>::new());
    assert!(cx.out.join(cx.base()).join("music").is_dir());
    done(&cx);
}

#[test]
fn an_editions_own_folders_are_the_ones_its_web_package_holds() {
    let (cx, _, names) = exported(
        "edition",
        &[("demo-tracks/d.ogg", "d")],
        &[],
        Some("(path: \"demo-tracks\", name: Some(\"music\"))"),
    );
    assert_eq!(sounds(&names), ["music/d.ogg"]);
    done(&cx);
}
