//! The exporters' arguments and packages, on Hello, Grid's package with a
//! stand-in program (no build: `cargo metadata` alone, for the notices).

use std::io::Read as _;

use super::desktop::{self, MACOS_NOTE, NOTE, System, WINDOWS_NOTE};
use super::*;

/// A context on Hello, Grid with its export's folder under the temporary
/// folder, for test `name`.
pub(super) fn cx(name: &str, target: &str) -> ExportCx {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello-grid");
    let out = std::env::temp_dir().join(format!("shuyi-export-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    ExportCx {
        target: target.to_owned(),
        profile: "desktop".to_owned(),
        workspace: root.join("../.."),
        target_dir: root.join("../../target"),
        root,
        shown: out.display().to_string(),
        out,
        release: false,
        package: "hello-grid".to_owned(),
        bin: "hello-grid".to_owned(),
        version: "0.1.0".to_owned(),
        title: "Hello, Grid".to_owned(),
        game: Vec::new(),
        web: Some(Web {
            package: "hello-grid".to_owned(),
            bin: "hello-grid".to_owned(),
            title: "Hello, Grid".to_owned(),
            features: vec!["link".to_owned(), "capture".to_owned()],
            music: None,
            voice: None,
            dist: "dist/web".to_owned(),
        }),
        web_folders: crate::export::web_folders::Folders::default(),
        app: None,
        features: Vec::new(),
        turned_on: Vec::new(),
        beside: Vec::new(),
        wasm_opt: WasmOptRule::Required,
        gpu: crate::project::GpuChoice::default(),
        edition: None,
        lang: None,
        left_out: std::sync::OnceLock::new(),
    }
}

#[test]
fn every_exporters_builds_turn_on_no_feature_and_never_the_live_link() {
    let mut cx = cx("args", "windows");
    for release in [false, true] {
        cx.release = release;
        for exporter in exporters() {
            let builds = exporter.cargo_args(&cx);
            assert_eq!(builds.len(), exporter.triples().len(), "{}", exporter.id());
            for (args, triple) in builds.iter().zip(exporter.triples()) {
                assert!(
                    args.windows(2)
                        .any(|w| w[0] == "--target" && w[1] == *triple)
                );
                // The Playdate's build turns on what makes the library the
                // game there, and nothing else.
                let features: Vec<&String> = args
                    .windows(2)
                    .filter(|w| w[0] == "--features")
                    .map(|w| &w[1])
                    .collect();
                if exporter.id() == "playdate" {
                    assert_eq!(features, [playdate::FEATURE], "{args:?}");
                } else {
                    assert!(
                        !args.iter().any(|a| a.contains("feature") || a == "-F"),
                        "{args:?}"
                    );
                }
                assert_eq!(args.iter().any(|a| a == "--release"), release, "{args:?}");
                assert_eq!(no_debug_features(args), Ok(()));
            }
        }
    }
    fs::remove_dir_all(&cx.out).unwrap();
}

/// The arguments `items`, owned.
fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn each_debug_feature_is_refused_by_name_however_it_is_turned_on() {
    for (feature, what) in DEBUG_FEATURES {
        let dependency = format!("game/{feature}");
        let equals = format!("--features={feature}");
        let listed = format!("a,{feature}");
        for (asked, named) in [
            (args(&["build", "--features", feature]), feature),
            (args(&["build", "--features", &listed]), feature),
            (args(&["build", "-F", &dependency]), dependency.as_str()),
            (args(&["build", &equals]), feature),
        ] {
            let refused = no_debug_features(&asked).unwrap_err();
            assert_eq!(refused.code(), codes::PROJECT_FILE, "{asked:?}");
            assert_eq!(
                refused.message(),
                format!("an export never turns on `{named}`, {what}")
            );
        }
    }
}

#[test]
fn the_ticket_s_cases_and_a_clean_list() {
    for (asked, named) in [
        (&["build", "--features", "a,debug-tools"][..], "debug-tools"),
        (&["build", "-F", "game/capture"], "game/capture"),
        (&["build", "--features=sound-probe"], "sound-probe"),
    ] {
        let refused = no_debug_features(&args(asked)).unwrap_err();
        assert!(
            refused
                .message()
                .contains(&format!("never turns on `{named}`")),
            "{refused:?}"
        );
    }
    for clean in [
        &["build", "--features", "linked,art,debug-toolsy"][..],
        &["build", "-F", "game/captured"],
        &["build"],
    ] {
        assert_eq!(no_debug_features(&args(clean)), Ok(()), "{clean:?}");
    }
}

/// What ships beside the program, as `shuyi.ron` writes it.
fn beside(path: &str, name: Option<&str>, optional: bool) -> Beside {
    let text = format!(
        "(export: (beside: [(path: {path:?}, name: {name}, optional: {optional})]))",
        name = name.map_or("None".to_owned(), |n| format!("Some({n:?})"))
    );
    crate::project::Config::parse(&text)
        .unwrap()
        .export
        .unwrap()
        .beside
        .remove(0)
}

#[test]
fn a_build_turns_on_the_export_parts_features_but_those_left_off() {
    let mut cx = cx("features", "windows");
    let part: ExportPart = crate::project::Config::parse(r#"(export: (features: ["a", "b"]))"#)
        .unwrap()
        .export
        .unwrap();
    let choice = Choice::of(Some(&part), &desktop::WINDOWS).unwrap();
    let on = |without: &[&str], with: &[&str]| {
        let owned = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
        let package = owned(&["a", "b", "bench"]);
        choice.turned_on(&owned(without), &owned(with), "game", &package)
    };
    cx.turned_on = on(&[], &[]).unwrap();
    for exporter in [
        &desktop::WINDOWS as &dyn Exporter,
        &desktop::MACOS,
        &web::WEB,
    ] {
        for args in exporter.cargo_args(&cx) {
            let on: Vec<&str> = args
                .windows(2)
                .filter(|w| w[0] == "--features")
                .flat_map(|w| w[1].split(','))
                .collect();
            assert_eq!(on, ["a", "b"], "{args:?}");
        }
    }
    assert_eq!(on(&["a"], &[]).unwrap(), ["b"]);
    assert_eq!(on(&["a"], &["bench", "b"]).unwrap(), ["b", "bench"]);
    let none = Choice::of(None, &desktop::WINDOWS).unwrap();
    assert_eq!(
        none.turned_on(&[], &[], "game", &[]).unwrap(),
        Vec::<String>::new()
    );
    let unknown = on(&["c"], &[]).unwrap_err();
    assert_eq!(
        unknown.message(),
        "--without c: `export.features` in shuyi.ron doesn't list it"
    );
    let unknown = on(&[], &["c"]).unwrap_err();
    assert_eq!(
        unknown.message(),
        "--with c: the package `game` has no such feature"
    );
    assert_eq!(unknown.code(), codes::PROJECT_FILE);
    assert!(!playdate::PLAYDATE.takes_export_part());
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn a_targets_own_entry_names_its_package_and_features() {
    let part = |text: &str| crate::project::Config::parse(text).unwrap().export.unwrap();
    let owned = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
    // No entry: the Playdate takes nothing of the part, a desktop its
    // features.
    let plain = part(r#"(export: (package: "jumper-app", features: ["art"]))"#);
    let playdate = Choice::of(Some(&plain), &playdate::PLAYDATE).unwrap();
    assert_eq!(playdate.package, None);
    assert_eq!(playdate.features, Vec::<String>::new());
    let windows = Choice::of(Some(&plain), &desktop::WINDOWS).unwrap();
    assert_eq!(
        (windows.package, windows.features),
        (None, &owned(&["art"])[..])
    );
    // An entry replaces the package and the features.
    let split = part(
        r#"(export: (package: "jumper-app", features: ["art"], targets: {
            "playdate": (package: "jumper-playdate", features: ["demo", "art"]),
            "linux": (package: "jumper-linux"),
        }))"#,
    );
    let playdate = Choice::of(Some(&split), &playdate::PLAYDATE).unwrap();
    assert_eq!(playdate.package.as_deref(), Some("jumper-playdate"));
    assert_eq!(playdate.features, owned(&["demo", "art"]));
    let package = owned(&["playdate", "demo", "art", "bench"]);
    let on = playdate
        .turned_on(
            &owned(&["art"]),
            &owned(&["bench"]),
            "jumper-playdate",
            &package,
        )
        .unwrap();
    assert_eq!(on, ["demo", "bench"]);
    let refused = playdate
        .turned_on(&owned(&["sound"]), &[], "jumper-playdate", &package)
        .unwrap_err();
    assert_eq!(
        refused.message(),
        "--without sound: `export.targets.playdate.features` in shuyi.ron doesn't list it"
    );
    // An entry with no features keeps the part's.
    let linux = Choice::of(Some(&split), &desktop::LINUX).unwrap();
    assert_eq!(linux.package.as_deref(), Some("jumper-linux"));
    assert_eq!(linux.features, owned(&["art"]));
    let windows = Choice::of(Some(&split), &desktop::WINDOWS).unwrap();
    assert_eq!(windows.package, None);
    // A target with no exporter is refused by name.
    let typo = part(r#"(export: (targets: {"playdat": ()}))"#);
    let refused = Choice::of(Some(&typo), &desktop::WINDOWS).unwrap_err();
    assert!(refused.message().contains("names `playdat`"), "{refused:?}");
}

#[test]
fn a_debug_feature_in_the_export_parts_features_is_refused() {
    let mut cx = cx("link-part", "windows");
    cx.turned_on = vec!["art".to_owned(), "link".to_owned()];
    for args in desktop::WINDOWS.cargo_args(&cx) {
        let refused = no_debug_features(&args).unwrap_err();
        assert_eq!(refused.code(), codes::PROJECT_FILE);
    }
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn the_package_is_the_export_parts_then_the_games_then_the_web_builds() {
    let game = GameProgram {
        package: "tools".to_owned(),
        ..GameProgram::default()
    };
    let web = Web {
        package: "page".to_owned(),
        ..Web::default()
    };
    let of = |id, named, game, web| package_of(id, named, game, web);
    assert_eq!(
        of("windows", Some("app"), Some(&game), Some(&web)).as_deref(),
        Some("app")
    );
    assert_eq!(
        of("windows", None, Some(&game), Some(&web)).as_deref(),
        Some("tools")
    );
    assert_eq!(of("linux", None, None, Some(&web)).as_deref(), Some("page"));
    assert_eq!(
        of("web", Some("app"), Some(&game), Some(&web)).as_deref(),
        Some("page")
    );
    assert_eq!(of("macos", None, None, None), None);
}

#[test]
fn the_web_builds_own_folders_are_not_shipped_twice() {
    let web = Web {
        music: Some("music".to_owned()),
        voice: Some("voice".to_owned()),
        ..Web::default()
    };
    let none = super::web_folders::Folders::default();
    assert!(none.feeds(&beside("music", None, false), &web));
    assert!(none.feeds(&beside("./voice/", Some("clips"), true), &web));
    assert!(!none.feeds(&beside("LICENSE", None, false), &web));
    assert!(!none.feeds(&beside("private/music", None, false), &web));
}

#[test]
fn a_missing_beside_path_refuses_the_export_by_name_unless_it_is_optional() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello-grid");
    let part = |item: Beside| {
        let mut part = crate::project::Config::parse("(export: ())")
            .unwrap()
            .export
            .unwrap();
        part.beside.push(item);
        part
    };
    let missing = part(beside("no-such-folder", None, false));
    let refused = present(&root, &missing.beside, "export.beside").unwrap_err();
    assert_eq!(refused.code(), codes::PROJECT_FILE);
    assert!(refused.message().contains("no-such-folder"), "{refused:?}");
    let optional = part(beside("no-such-folder", None, true));
    assert_eq!(
        present(&root, &optional.beside, "export.beside").unwrap(),
        []
    );
    let there = part(beside("capture", None, false));
    assert_eq!(
        present(&root, &there.beside, "export.beside")
            .unwrap()
            .len(),
        1
    );
    let path_name = part(beside("capture", Some("../up"), false));
    assert!(
        present(&root, &path_name.beside, "export.beside")
            .unwrap_err()
            .message()
            .contains("plain name")
    );
}

#[test]
fn the_exporters_are_the_targets_with_their_profiles() {
    assert_eq!(ids(), ["windows", "linux", "macos", "web", "playdate"]);
    let profiles: Vec<&str> = exporters().iter().map(|e| e.profile()).collect();
    assert_eq!(
        profiles,
        ["desktop", "desktop", "desktop", "web", "playdate"]
    );
    assert_eq!(find("macos").unwrap().triples(), ["aarch64-apple-darwin"]);
    assert!(find("steam-deck").is_none());
}

#[test]
fn a_target_with_no_run_step_gives_the_default_answer() {
    let report = ExportReport::default();
    let out = Path::new(".");
    let refused = find("web")
        .unwrap()
        .run(&RunCx {
            out,
            report: &report,
        })
        .unwrap_err();
    assert_eq!(
        refused,
        ExportError::NoRunStep("no run step for web yet".to_owned())
    );
    assert_eq!(refused.code(), codes::NO_EXPORTER);
    assert_eq!(codes::exit_code(Some(refused.code().0)), 1);
    // Another system's desktop target has none on this one.
    let other = if cfg!(windows) { "linux" } else { "windows" };
    let refused = find(other)
        .unwrap()
        .run(&RunCx {
            out,
            report: &report,
        })
        .unwrap_err();
    assert_eq!(refused.code(), codes::NO_EXPORTER);
}

#[test]
fn the_program_is_the_one_named_as_the_package_or_the_only_one() {
    let bins = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(program("g", &bins(&["tool", "g"])), Ok("g".to_owned()));
    assert_eq!(program("g", &bins(&["play"])), Ok("play".to_owned()));
    assert!(program("g", &bins(&[])).is_err());
    assert!(program("g", &bins(&["a", "b"])).is_err());
}

#[test]
fn the_version_is_the_app_parts_else_the_packages() {
    let package = || "0.1.0".to_owned();
    assert_eq!(version(None, package()), "0.1.0");
    let mut app = crate::project::AppPart::new("A game", "com.example.a-game");
    assert_eq!(version(Some(&app), package()), "0.1.0");
    app.version = Some("1.4.0".to_owned());
    assert_eq!(version(Some(&app), package()), "1.4.0");
}

#[test]
fn the_macos_package_is_apple_silicons_alone_from_its_floor() {
    assert_eq!(desktop::MACOS.triples(), ["aarch64-apple-darwin"]);
    assert_eq!(desktop::MACOS_FLOOR, "14.2");
    assert_eq!(deployment_target("aarch64-apple-darwin"), Some("14.2"));
    assert_eq!(deployment_target("x86_64-unknown-linux-gnu"), None);
    let plist = super::identity::info_plist("hello-grid", None, false);
    assert!(
        plist.contains("<key>LSMinimumSystemVersion</key>\n\t<string>14.2</string>"),
        "{plist}"
    );
}

#[test]
fn the_macos_program_is_the_one_slice_copied_into_the_app() {
    let cx = cx("macos-program", "macos");
    let built = cx.out.join("built");
    fs::write(&built, b"one arm64 slice").unwrap();
    let macos = cx.out.join("Game.app/Contents/MacOS");
    let program = desktop::place_program(&built, &macos, "game").unwrap();
    assert_eq!(program, macos.join("game"));
    assert_eq!(fs::read(&program).unwrap(), b"one arm64 slice");
    let missing = desktop::place_program(&cx.out.join("gone"), &macos, "game").unwrap_err();
    assert!(
        missing.message().starts_with("copy "),
        "{}",
        missing.message()
    );
    let _ = fs::remove_dir_all(&cx.out);
}

#[test]
fn a_missing_target_says_how_to_add_it() {
    assert_eq!(
        missing_target("aarch64-apple-darwin").message(),
        "the Rust target aarch64-apple-darwin isn't installed: run `rustup target add \
         aarch64-apple-darwin`"
    );
    assert_eq!(missing_target("x").code(), codes::TOOLCHAIN);
}

#[test]
fn a_desktop_target_refuses_another_system_and_says_where_it_builds() {
    let cx = cx("system", "macos");
    let other = if cfg!(target_os = "macos") {
        "windows"
    } else {
        "macos"
    };
    let refused = find(other).unwrap().export(&cx).unwrap_err();
    assert_eq!(refused.code(), codes::TOOLCHAIN);
    assert!(refused.message().contains("let CI build it"), "{refused:?}");
    fs::remove_dir_all(&cx.out).unwrap();
}

/// A stand-in program in the export's folder.
fn program_file(cx: &ExportCx, name: &str) -> PathBuf {
    let path = cx.out.join("built").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"MZ a program").unwrap();
    path
}

#[test]
fn the_windows_package_is_a_zip_of_the_program_the_notices_and_the_players_note() {
    let cx = cx("windows", "windows");
    let program = program_file(&cx, "hello-grid.exe");
    let report = desktop::pack(&cx, System::Windows, "x86_64-pc-windows-gnu", &program).unwrap();
    assert_eq!(report.package, "hello-grid-0.1.0-windows.zip");
    assert_eq!(report.folder, "hello-grid-0.1.0-windows");
    assert_eq!(report.signing, Signing::None);
    assert_eq!(report.debug, None);
    let sizes: Vec<&str> = report.sizes.iter().map(|s| s.file.as_str()).collect();
    assert_eq!(
        sizes,
        [
            "hello-grid-0.1.0-windows.zip",
            "hello-grid-0.1.0-windows/hello-grid.exe"
        ]
    );
    let zip = fs::read(cx.out.join(&report.package)).unwrap();
    assert_eq!(report.sizes[0].bytes, zip.len() as u64);
    assert_eq!(
        archive::zip_names(&zip).unwrap(),
        [
            "hello-grid-0.1.0-windows/HOW-TO-OPEN.txt",
            "hello-grid-0.1.0-windows/NOTICES.txt",
            "hello-grid-0.1.0-windows/hello-grid.exe",
        ]
    );
    let folder = cx.out.join(&report.folder);
    assert_eq!(fs::read_to_string(folder.join(NOTE)).unwrap(), WINDOWS_NOTE);
    let notices = fs::read_to_string(folder.join(notices::FILE)).unwrap();
    for needle in [
        "Notices for Hello, Grid\n",
        "- macroquad ",
        "- gamecontrollerdb.txt, from SDL_GameControllerDB, compiled in by gilrs, Zlib",
        "This software is provided 'as-is'",
    ] {
        assert!(notices.contains(needle), "{needle} in {notices}");
    }
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn what_ships_beside_goes_in_the_package_under_its_name_and_in_the_report() {
    let mut cx = cx("beside", "windows");
    cx.beside = vec![
        beside("capture", Some("plans"), false),
        beside("Cargo.toml", None, false),
    ];
    let program = program_file(&cx, "hello-grid.exe");
    let report = desktop::pack(&cx, System::Windows, "x86_64-pc-windows-gnu", &program).unwrap();
    let zip = fs::read(cx.out.join(&report.package)).unwrap();
    let names = archive::zip_names(&zip).unwrap();
    for name in ["Cargo.toml", "plans/frames.ron"] {
        let name = format!("hello-grid-0.1.0-windows/{name}");
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    let shipped: Vec<&str> = report.beside.iter().map(|s| s.file.as_str()).collect();
    assert_eq!(
        shipped,
        [
            "hello-grid-0.1.0-windows/plans",
            "hello-grid-0.1.0-windows/Cargo.toml"
        ]
    );
    assert!(report.beside.iter().all(|size| size.bytes > 0));
    // The report's sizes stay the package, then its program.
    assert_eq!(report.sizes.len(), 2);
    let taken = ExportCx {
        beside: vec![beside("Cargo.toml", Some("NOTICES.txt"), false)],
        ..cx.clone()
    };
    let refused =
        desktop::pack(&taken, System::Windows, "x86_64-pc-windows-gnu", &program).unwrap_err();
    assert!(refused.message().contains("already holds"), "{refused:?}");
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn what_ships_beside_is_the_games_own_in_the_exposure_report() {
    let mut cx = cx("beside-marked", "windows");
    cx.beside = vec![
        beside("capture", None, false),
        beside("Cargo.toml", None, false),
    ];
    let program = program_file(&cx, "hello-grid.exe");
    let report = desktop::pack(&cx, System::Windows, "x86_64-pc-windows-gnu", &program).unwrap();
    let shipped = desktop::WINDOWS.shipped(&cx, &report);
    for (file, source) in [
        ("capture/frames.ron", "export.beside: capture"),
        ("Cargo.toml", "export.beside: Cargo.toml"),
    ] {
        let (kind, from) = &shipped.sources[file];
        assert_eq!(*kind, disclosure::FileKind::LooseAsset);
        assert_eq!(from, source);
    }
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn the_linux_package_is_a_tar_gz_with_the_launcher_and_the_program_runnable_and_no_players_note() {
    let cx = cx("linux", "linux");
    let program = program_file(&cx, "hello-grid");
    let loader = "/lib64/ld-linux-x86-64.so.2";
    // A build's program as the umask left it: the launcher takes its mode.
    crate::test_exe::write_executable(&program, &launcher::tests::elf(&[1, 3], loader), 0o750);
    let report = desktop::pack(&cx, System::Linux, "x86_64-unknown-linux-gnu", &program).unwrap();
    assert_eq!(report.package, "hello-grid-0.1.0-linux.tar.gz");
    // The report's program is the one beside the launcher.
    assert_eq!(
        report.sizes[1].file,
        "hello-grid-0.1.0-linux/hello-grid.bin"
    );
    let folder = cx.out.join(&report.folder);
    assert_eq!(
        fs::read(folder.join("hello-grid.bin")).unwrap(),
        fs::read(&program).unwrap()
    );
    assert_eq!(
        fs::read_to_string(folder.join("hello-grid")).unwrap(),
        launcher::text("hello-grid", "hello-grid.bin", Some(loader))
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = |file: &str| {
            fs::metadata(folder.join(file))
                .unwrap()
                .permissions()
                .mode()
        };
        assert_eq!(mode("hello-grid") & 0o777, 0o750);
        assert_eq!(mode("hello-grid.bin") & 0o777, 0o750);
    }
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(fs::File::open(cx.out.join(&report.package)).unwrap())
        .read_to_end(&mut tar)
        .unwrap();
    // Each header's name and mode, in order.
    let mut listed = Vec::new();
    let mut at = 0;
    while tar[at] != 0 {
        let name = String::from_utf8_lossy(&tar[at..at + 100])
            .trim_end_matches('\0')
            .to_owned();
        let mode = String::from_utf8_lossy(&tar[at + 100..at + 107]).into_owned();
        let size = usize::from_str_radix(
            String::from_utf8_lossy(&tar[at + 124..at + 135]).as_ref(),
            8,
        )
        .unwrap();
        listed.push(format!("{mode} {name}"));
        at += 512 + size.div_ceil(512) * 512;
    }
    assert_eq!(
        listed,
        [
            "0000644 hello-grid-0.1.0-linux/NOTICES.txt",
            "0000755 hello-grid-0.1.0-linux/hello-grid",
            "0000755 hello-grid-0.1.0-linux/hello-grid.bin",
        ]
    );
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn the_linux_launcher_names_the_game_and_the_exposure_report_lists_both_files() {
    let mut cx = cx("linux-shipped", "linux");
    cx.app = Some(crate::project::AppPart::new(
        "Hello, Grid",
        "io.github.zafnok.shuyi-engine.hello-grid",
    ));
    let program = program_file(&cx, "hello-grid");
    let report = desktop::pack(&cx, System::Linux, "x86_64-unknown-linux-gnu", &program).unwrap();
    let text = fs::read_to_string(cx.out.join(&report.folder).join("hello-grid")).unwrap();
    // A stand-in that isn't ELF names no loader: started unchecked.
    assert_eq!(text, launcher::text("Hello, Grid", "hello-grid.bin", None));
    let shipped = find("linux").unwrap().shipped(&cx, &report);
    let (kind, from) = &shipped.sources["hello-grid"];
    assert_eq!(*kind, disclosure::FileKind::Written);
    assert_eq!(from, "the launcher, written by the export");
    let (kind, _) = &shipped.sources["hello-grid.bin"];
    assert_eq!(*kind, disclosure::FileKind::Program);
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn the_web_package_is_a_folder_and_its_zip_with_index_html_at_the_root() {
    let (cx, rules, dist) = web_build("web");
    let report = web::pack(&cx, &rules, &dist).unwrap();
    assert_eq!(report.package, "hello-grid-0.1.0-web.zip");
    let zip = fs::read(cx.out.join(&report.package)).unwrap();
    assert_eq!(report.sizes[0].bytes, zip.len() as u64);
    assert_eq!(report.sizes[1].file, "hello-grid-0.1.0-web/hello-grid.wasm");
    assert_eq!(archive::zip_names(&zip).unwrap(), WEB_FILES);
    assert!(cx.out.join("hello-grid-0.1.0-web/index.html").is_file());
    fs::remove_dir_all(&cx.out).unwrap();
}

/// What a web build of [`web_build`]'s game makes.
const WEB_FILES: [&str; 17] = [
    "NOTICES.txt",
    "gamepad.js",
    "hello-grid.wasm",
    "index.html",
    "languages.js",
    "lifecycle.js",
    "mouse.js",
    "mq_js_bundle.js",
    "music/a.ogg",
    "net.js",
    "pack-file.js",
    "page-files.js",
    "player-files.js",
    "sapp_jsutils.js",
    "shell.js",
    "sound.js",
    "storage.js",
];

/// A context on a game in the export's folder with a stand-in binary and
/// a track, built once with the web packager: the context, the web rules
/// and the build's folder.
fn web_build(name: &str) -> (ExportCx, Web, PathBuf) {
    let mut cx = cx(name, "web");
    cx.root = cx.out.join("game");
    cx.out = cx.out.join("export");
    let mut rules = cx.web.clone().unwrap();
    rules.music = Some("music".to_owned());
    fs::create_dir_all(cx.root.join("music")).unwrap();
    fs::write(cx.root.join("music/a.ogg"), "a").unwrap();
    let wasm = cx.root.join("target/wasm32-unknown-unknown/debug");
    fs::create_dir_all(&wasm).unwrap();
    fs::write(wasm.join("hello-grid.wasm"), "wasm").unwrap();
    build_web(&cx, &rules);
    let dist = cx.root.join(&rules.dist);
    (cx, rules, dist)
}

/// The web packager on `cx`'s game, in debug, with no works.
fn build_web(cx: &ExportCx, rules: &Web) {
    let target = cx.root.join("target");
    let options = crate::web::Options::default();
    crate::web::package(
        &crate::wasm_opt::RealWasmOpt,
        rules,
        &cx.root,
        &target,
        &options,
        &[],
    )
    .unwrap();
}

/// A stale file in the build's folder, nested and not, is gone from the
/// second build, its zip and the published folder.
#[test]
fn a_second_web_export_holds_no_stale_file() {
    let (cx, rules, dist) = web_build("web-stale");
    web::pack(&cx, &rules, &dist).unwrap();
    fs::create_dir_all(dist.join("old")).unwrap();
    fs::write(dist.join("canary.txt"), "stale").unwrap();
    fs::write(dist.join("old/canary.txt"), "stale").unwrap();
    build_web(&cx, &rules);
    let report = web::pack(&cx, &rules, &dist).unwrap();
    let zip = fs::read(cx.out.join(&report.package)).unwrap();
    assert_eq!(archive::zip_names(&zip).unwrap(), WEB_FILES);
    assert!(!dist.join("canary.txt").exists());
    assert!(!cx.out.join(&report.folder).join("canary.txt").exists());
    assert!(!cx.out.join(&report.folder).join("old").exists());
    fs::remove_dir_all(cx.root.parent().unwrap()).unwrap();
}

/// A file that reached the build's folder after the build is refused by
/// its path, and neither the folder nor an older zip stays to be released.
#[test]
fn an_unexpected_file_in_the_web_export_is_refused_by_its_path() {
    let (cx, rules, dist) = web_build("web-unexpected");
    let report = web::pack(&cx, &rules, &dist).unwrap();
    fs::create_dir_all(dist.join("old")).unwrap();
    fs::write(dist.join("old/canary.txt"), "stale").unwrap();
    let refused = web::pack(&cx, &rules, &dist).unwrap_err();
    assert_eq!(refused.code(), codes::PACKAGE);
    assert!(refused.message().contains("old/canary.txt"), "{refused:?}");
    assert!(!cx.out.join(&report.package).exists());
    assert!(!cx.out.join(&report.folder).exists());
    fs::remove_dir_all(cx.root.parent().unwrap()).unwrap();
}

/// `web.dist` holding the export's folder would delete it each build.
#[test]
fn an_export_folder_inside_the_web_build_is_refused() {
    let mut cx = cx("web-nested", "web");
    let rules = cx.web.as_mut().unwrap();
    rules.dist = "dist".to_owned();
    cx.root = cx.out.clone();
    cx.out = cx.root.join("dist/export/web");
    let refused = web::WEB.export(&cx);
    // Where wasm32 isn't installed the export stops sooner, at the toolchain.
    if crate::export::installed(crate::web::TARGET).is_ok() {
        let refused = refused.unwrap_err();
        assert_eq!(refused.code(), codes::PROJECT_FILE, "{refused:?}");
        assert!(refused.message().contains("`web.dist`"), "{refused:?}");
    }
    fs::remove_dir_all(&cx.root).unwrap();
}

#[test]
fn the_players_notes_say_how_to_open_an_unsigned_program() {
    assert!(WINDOWS_NOTE.contains("More info, then Run\nanyway"));
    assert!(MACOS_NOTE.contains("Privacy & Security"));
    assert!(MACOS_NOTE.contains("Open Anyway"));
}

#[test]
fn a_release_package_with_a_build_path_is_refused_by_name() {
    let mut cx = cx("search", "linux");
    let file = cx.out.join("program");
    fs::write(&file, format!("at {}/src/main.rs", cx.root.display())).unwrap();
    assert_eq!(cx.search(&file), Ok(()), "a debug build isn't searched");
    cx.release = true;
    let refused = cx.search(&file).unwrap_err();
    assert_eq!(refused.code(), codes::BUILD_PATH);
    fs::write(&file, "at hello-grid/src/main.rs and /cargo/registry").unwrap();
    assert_eq!(cx.search(&file), Ok(()));
    fs::remove_dir_all(&cx.out).unwrap();
}

mod editions;
mod identity;
mod web_folders;

#[test]
fn a_release_desktop_or_web_build_of_a_packed_package_turns_packed_on() {
    let mut cx = cx("packed-args", "windows");
    let features = |cx: &ExportCx| {
        let args = cx.cargo_args("x86_64-pc-windows-gnu");
        args.windows(2)
            .find(|w| w[0] == "--features")
            .map(|w| w[1].clone())
    };
    // A package without the feature embeds its files in every build.
    cx.release = true;
    assert_eq!((cx.packs(), features(&cx)), (false, None));
    cx.features = vec!["packed".to_owned(), "packaged".to_owned()];
    cx.turned_on = vec!["packaged".to_owned()];
    assert!(cx.packs());
    assert_eq!(features(&cx).as_deref(), Some("packaged,packed"));
    assert_eq!(cx.pack_name(), "hello-grid.pack");
    assert_eq!(cx.baked_pack(), cx.out.join("hello-grid.pack"));
    // A development build embeds them; so does a target that isn't a
    // desktop or the web, whose exporter bakes its own pack.
    cx.release = false;
    assert_eq!(
        (cx.packs(), features(&cx).as_deref()),
        (false, Some("packaged"))
    );
    cx.release = true;
    cx.profile = "playdate".to_owned();
    assert!(!cx.packs());
    // Listed for every build, it is on in every build.
    cx.release = false;
    cx.turned_on = vec!["packed".to_owned()];
    assert!(cx.packs());
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn a_packed_build_without_the_games_tools_is_refused_before_it_bakes() {
    let mut cx = cx("packed-no-tools", "linux");
    cx.features = vec!["packed".to_owned()];
    cx.turned_on = vec!["packed".to_owned()];
    let project = crate::project::Project {
        root: cx.root.clone(),
        config: crate::project::Config::default(),
    };
    let refused = cx.bake_pack(&project, None).unwrap_err();
    assert!(
        matches!(&refused, ExportError::Setup(m) if m.contains("baked by the game's tools")),
        "{refused:?}"
    );
    // A build that embeds its files bakes nothing.
    cx.turned_on.clear();
    cx.features.clear();
    assert_eq!(cx.bake_pack(&project, None), Ok(()));
    fs::remove_dir_all(&cx.out).unwrap();
}

#[test]
fn a_packed_build_bakes_the_pack_and_proves_it_against_its_sources() {
    use crate::contract::fake::Fake;
    let mut cx = cx("packed-bake", "linux");
    cx.features = vec!["packed".to_owned()];
    cx.turned_on = vec!["packed".to_owned()];
    let project = crate::project::Project {
        root: cx.out.clone(),
        config: crate::project::Config::default(),
    };
    cx.shown = ".".to_owned();
    cx.bake_pack(&project, Some(&Fake::default()))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let bytes = fs::read(cx.baked_pack()).unwrap();
    let info = shuyi_assets::pack::info(&bytes).unwrap();
    assert_eq!(
        info.target.as_deref(),
        Some("desktop"),
        "baked for the profile"
    );
    // A game whose tools can't bake has no pack to ship.
    let none = Fake {
        sources: None,
        ..Fake::default()
    };
    let refused = cx.bake_pack(&project, Some(&none)).unwrap_err();
    assert!(
        matches!(&refused, ExportError::Build(m) if m.starts_with("the pack: no bake")),
        "{refused:?}"
    );
    fs::remove_dir_all(&cx.out).unwrap();
}

/// A release web export tries `wasm-opt` before the game is baked and
/// compiled, and a broken or missing one ends it there.
#[test]
fn a_release_web_export_knows_a_broken_wasm_opt_before_it_builds() {
    use crate::wasm_opt::tests::{Machine, ended};
    let broken = || Machine::ending(ended(1, "its last line\n"));
    let mut cx = cx("wasm-opt-first", "web");
    cx.release = true;
    let machine = broken();
    let refused = web::needs_wasm_opt(&cx, &machine).unwrap_err();
    assert_eq!(refused.code(), crate::contract::codes::TOOLCHAIN);
    let message = refused.message();
    for says in [
        "`wasm-opt -Oz",
        "ended with exit code: 1",
        "its last line",
        "the game wasn't built",
    ] {
        assert!(message.contains(says), "{message}");
    }
    assert_eq!(machine.ran().len(), 1);
    let works = Machine::with_a_wrong_library_on_path();
    assert_eq!(web::needs_wasm_opt(&cx, &works), Ok(()));
    // One that isn't needed isn't tried.
    let machine = broken();
    cx.wasm_opt = WasmOptRule::Optional;
    assert_eq!(web::needs_wasm_opt(&cx, &machine), Ok(()));
    cx.wasm_opt = WasmOptRule::Required;
    cx.release = false;
    assert_eq!(web::needs_wasm_opt(&cx, &machine), Ok(()));
    assert_eq!(machine.ran().len(), 0);
}

#[test]
fn a_release_bakes_the_one_language_pack_and_says_what_it_left_out() {
    use crate::contract::fake::{Fake, SPOKEN};
    let mut cx = cx("packed-language", "linux");
    cx.features = vec!["packed".to_owned()];
    cx.release = true;
    cx.lang = Some("ja".to_owned());
    cx.shown = ".".to_owned();
    let project = crate::project::Project {
        root: cx.out.clone(),
        config: crate::project::Config::default(),
    };
    assert_eq!(cx.base(), "hello-grid-0.1.0-linux-ja");
    let game = Fake::spoken(SPOKEN);
    cx.bake_pack(&project, Some(&game))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let bytes = fs::read(cx.baked_pack()).unwrap();
    let info = shuyi_assets::pack::info(&bytes).unwrap();
    assert_eq!(info.lang.as_deref(), Some("ja"));
    let report = cx.report("p", Vec::new(), Signing::None, None);
    assert_eq!(report.lang.as_deref(), Some("ja"));
    assert_eq!(report.without, ["lang/fr", "lang/pt", "lang/pt-BR"]);
    // A language the game has no pack for keeps its code.
    cx.lang = Some("de".to_owned());
    let refused = cx.bake_pack(&project, Some(&game)).unwrap_err();
    assert_eq!(refused.code(), crate::contract::codes::LANGUAGE);
    assert!(refused.message().contains("no pack for de"), "{refused:?}");
    fs::remove_dir_all(&cx.out).unwrap();
}
