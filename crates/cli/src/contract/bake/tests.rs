//! `bake` and `check --baked` on a made-up game.

use std::path::{Path, PathBuf};

use super::*;
use crate::contract::check::{CheckInput, check};
use crate::contract::cli::{self, At};
use crate::contract::fake::{Fake, SOURCES, SPOKEN};
use crate::project::{Config, GameProgram};

/// The project of no game file at `root`, which has the engine's target
/// profiles.
fn project(root: &Path) -> Project {
    Project {
        root: root.to_path_buf(),
        config: Config::default(),
    }
}

/// A fresh folder for one test.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-bake-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Sources whose names table is broken and whose palette is missing.
static BROKEN: &[(&str, &[u8])] = &[("data/names.ron", b"[")];

#[test]
fn bake_writes_the_pack_and_says_what_went_in_and_how_long_it_took() {
    let dir = folder("writes");
    let input = BakeInput {
        target: Some("playdate".to_owned()),
        out: None,
        sheet: None,
        content: None,
        audio: None,
        check: false,
        lang: None,
    };
    let answer = bake(&Fake::default(), &project(&dir), &input);
    assert!(answer.ok, "{answer:?}");
    let pack = answer.result.as_ref().unwrap().pack.clone().unwrap();
    assert_eq!(pack.file, "target/shuyi/playdate.shuyipak");
    assert_eq!((pack.files, pack.baked), (3, 2));
    assert_eq!(pack.kinds, ["names table", "palette"]);
    let bytes = fs::read(dir.join(&pack.file)).unwrap();
    assert_eq!(pack.pack_bytes, bytes.len() as u64);
    let opened = Pack::open(&bytes, "fake for playdate").unwrap();
    assert_eq!(opened.info().target.as_deref(), Some("playdate"));
    let source: usize = SOURCES.iter().map(|f| f.1.len()).sum();
    assert_eq!(pack.source_bytes, source as u64);
    assert_eq!(answer.limits.len(), 1);
    let shown = text(answer.result.as_ref().unwrap());
    assert!(
        shown.starts_with(
            "bake: target/shuyi/playdate.shuyipak for playdate: 3 files, 2 baked (names table, \
             palette)\n"
        ),
        "{shown}"
    );
    assert!(shown.contains("\n  load: sources "), "{shown}");
    // The folder the game lays first, where it lies.
    let index = Index::read(&bytes, "fake for playdate").unwrap();
    let laid = index.file_range("images/a.png").unwrap();
    let length = laid.end - laid.start;
    assert_eq!(
        pack.spans,
        [PackSpan::new("images", laid.start).with_bytes(length)]
    );
    let others = index.paths().filter(|path| *path != "images/a.png");
    assert!(
        others
            .map(|path| index.file_range(path).unwrap())
            .all(|r| r.start >= laid.end)
    );
    let line = format!(
        "  laid first: images/ ({length} bytes from byte {})\n",
        laid.start
    );
    assert!(shown.ends_with(&line), "{shown}");
    // Somewhere else, for no target.
    let input = BakeInput {
        target: None,
        out: Some("out/p.shuyipak".to_owned()),
        sheet: None,
        content: None,
        audio: None,
        check: false,
        lang: None,
    };
    assert!(bake(&Fake::default(), &project(&dir), &input).ok);
    assert!(dir.join("out/p.shuyipak").is_file());
    assert_eq!(
        out_file(&BakeInput::default()),
        "target/shuyi/game.shuyipak"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bake_refuses_sources_with_errors_and_makes_no_pack() {
    let game = Fake {
        sources: Some(BROKEN),
        ..Fake::default()
    };
    let dir = folder("broken");
    let answer = bake(&game, &project(&dir), &BakeInput::default());
    assert!(!answer.ok);
    let output = answer.result.unwrap();
    assert_eq!(output.pack, None);
    let shown = text(&output);
    assert!(
        shown.starts_with("bake: 2 error(s) in the sources; no pack made\n"),
        "{shown}"
    );
    assert!(
        shown.contains("base/data/names.ron:1:1: error[SH2001]: "),
        "{shown}"
    );
    assert!(
        shown.contains("base/data/palette: error[SH2003]: file not found"),
        "{shown}"
    );
    assert!(shown.contains("\nhelp[SH2003]: "), "{shown}");
    assert!(shown.ends_with(&format!(
        "help[SH2001]: {}\n",
        codes::help_of("SH2001").unwrap()
    )));
    assert!(!dir.join(OUT_DIR).exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bake_refuses_a_target_with_no_profile() {
    let dir = folder("target");
    let input = BakeInput {
        target: Some("toaster".to_owned()),
        out: None,
        sheet: None,
        content: None,
        audio: None,
        check: false,
        lang: None,
    };
    let answer = bake(&Fake::default(), &project(&dir), &input);
    let error = answer.error.unwrap_or_default();
    assert!(
        error.starts_with("no target profile \"toaster\"; the profiles are android, desktop, "),
        "{error}"
    );
    assert!(!dir.join(OUT_DIR).exists());
    // A game's own profiles that don't load say so.
    let broken = Project {
        root: dir.clone(),
        config: Config {
            target_profiles: Some("nowhere".to_owned()),
            ..Config::default()
        },
    };
    let error = bake(&Fake::default(), &broken, &input)
        .error
        .unwrap_or_default();
    assert!(
        error.starts_with("the target profiles don't load: nowhere: "),
        "{error}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bake_says_why_it_could_not_run() {
    let dir = folder("cant");
    let none = Fake {
        sources: None,
        ..Fake::default()
    };
    assert_eq!(
        bake(&none, &project(&dir), &BakeInput::default())
            .error
            .as_deref(),
        Some("no bake")
    );
    // A file where the pack's folder should be.
    fs::write(dir.join("target"), "").unwrap();
    let answer = bake(&Fake::default(), &project(&dir), &BakeInput::default());
    let error = answer.error.unwrap_or_default();
    assert!(error.starts_with("target/shuyi/game.shuyipak: "), "{error}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_baked_proves_the_pack_equal_to_its_sources() {
    let baked = CheckInput {
        baked: true,
        ..CheckInput::default()
    };
    let answer = check(&Fake::default(), &baked);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(check_baked(&Fake::default()), Ok(Vec::new()));
    let broken = Fake {
        sources: Some(BROKEN),
        ..Fake::default()
    };
    // The plain check doesn't bake; the baked one finds the sources' errors.
    assert!(check(&broken, &CheckInput::default()).ok);
    let answer = check(&broken, &baked);
    assert_eq!(answer.result.unwrap().errors.len(), 2);
    let none = Fake {
        sources: None,
        ..Fake::default()
    };
    assert_eq!(check(&none, &baked).error.as_deref(), Some("no bake"));
}

#[test]
fn bakes_arguments_are_a_target_and_a_file() {
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        parse_args(&args(&[
            "--target",
            "playdate",
            "--out",
            "p.shuyipak",
            "--sheet",
            "s.png"
        ])),
        Ok(BakeInput {
            target: Some("playdate".to_owned()),
            out: Some("p.shuyipak".to_owned()),
            sheet: Some("s.png".to_owned()),
            content: None,
            audio: None,
            check: false,
            lang: None,
        })
    );
    assert_eq!(
        parse_args(&args(&["--content", "demo/files", "--audio", "out/audio"])),
        Ok(BakeInput {
            content: Some("demo/files".to_owned()),
            audio: Some("out/audio".to_owned()),
            ..BakeInput::default()
        })
    );
    assert_eq!(parse_args(&[]), Ok(BakeInput::default()));
    assert_eq!(
        parse_args(&args(&["--out", "g.pack", "--check"])),
        Ok(BakeInput {
            out: Some("g.pack".to_owned()),
            check: true,
            ..BakeInput::default()
        })
    );
    assert_eq!(
        parse_args(&args(&["--target"])),
        Err("--target needs a value".to_owned())
    );
    assert_eq!(
        parse_args(&args(&["x"])),
        Err("unknown argument: x".to_owned())
    );
    assert_eq!(
        usage("shuyi"),
        "usage: shuyi bake [--target <id>] [--out <file>] [--sheet <file>] [--content <folder>] \
         [--audio <folder>] [--check] [--lang <tag>] [--json]"
    );
    assert_eq!(
        parse_args(&args(&["--lang", "pt_br"])),
        Ok(BakeInput {
            lang: Some("pt_br".to_owned()),
            ..BakeInput::default()
        })
    );
    assert_eq!(bytes(1_234_567), "1,234,567");
    assert_eq!(bytes(123_456), "123,456");
    assert_eq!(bytes(12), "12");
    assert_eq!(ms(1_234), "1.2 ms");
}

#[test]
fn the_text_says_how_big_the_pack_is_beside_its_sources() {
    let output = BakeOutput {
        errors: Vec::new(),
        pack: Some(PackMade {
            lang: None,
            without: Vec::new(),
            file: "p.shuyipak".to_owned(),
            target: None,
            files: 4,
            baked: 1,
            kinds: vec!["palette".to_owned()],
            source_bytes: 200,
            pack_bytes: 50,
            bake_us: 1_500,
            load_sources_us: 900,
            load_pack_us: 300,
            dithered: Vec::new(),
            replaced: Vec::new(),
            sheet: None,
            audio_files: None,
            spans: Vec::new(),
        }),
    };
    assert_eq!(
        text(&output),
        "bake: p.shuyipak: 4 files, 1 baked (palette)\n  size: sources 200 bytes, pack 50 bytes \
         (25%)\n  baked in 1.5 ms\n  load: sources 0.9 ms, pack 0.3 ms\n"
    );
    // A one-bit bake names the pictures it dithered and those the
    // target's layer replaced, and the contact sheet.
    let mut one_bit = output;
    if let Some(pack) = &mut one_bit.pack {
        pack.dithered = vec!["assets/a.png".to_owned(), "assets/b.png".to_owned()];
        pack.replaced = vec!["assets@playdate/c.png".to_owned()];
        pack.sheet = Some("sheet.png".to_owned());
    }
    let shown = text(&one_bit);
    assert!(
        shown.ends_with(
            "  dithered 2 picture(s), to check: assets/a.png, assets/b.png\n  from the target's \
             layer: assets@playdate/c.png\n  contact sheet: sheet.png\n"
        ),
        "{shown}"
    );
    // A pack that lays folders first names each span.
    if let Some(pack) = &mut one_bit.pack {
        pack.spans = vec![
            PackSpan::new("title", 120).with_bytes(4_096),
            PackSpan::new("part1", 4_216).with_bytes(0),
        ];
    }
    let shown = text(&one_bit);
    assert!(
        shown.contains(
            "pack 0.3 ms\n  laid first: title/ (4,096 bytes from byte 120), part1/ (0 bytes from \
             byte 4,216)\n  dithered"
        ),
        "{shown}"
    );
}

#[test]
fn times_are_whole_microseconds_and_the_fastest_run_counts() {
    assert_eq!(micros(Duration::from_micros(1_234)), 1_234);
    assert_eq!(micros(Duration::from_nanos(999)), 0);
    // Measured runs of 20, 7, 3, 9 and 4 milliseconds, the slowest first.
    let measured = [20_000, 7_000, 3_000, 9_000, 4_000];
    let mut runs = 0;
    let slowest_first = fastest_of(|| {
        let took = Duration::from_micros(measured[runs]);
        runs += 1;
        took
    });
    assert_eq!(u32::try_from(runs), Ok(LOAD_RUNS));
    assert_eq!(slowest_first, 3_000);
    // A real run through the clock is measured as many times.
    let mut timed = 0;
    fastest(|| timed += 1);
    assert_eq!(timed, LOAD_RUNS);
}

#[test]
fn a_load_is_timed_from_the_sources_and_from_the_pack() {
    // A names table big enough that reading it takes milliseconds.
    let entries: Vec<String> = (0..20_000)
        .map(|i| format!("\"name{i}\": \"Name {i}\""))
        .collect();
    let table = format!("{{{}}}", entries.join(", "));
    let table: &'static [u8] = table.into_bytes().leak();
    let files: &'static [(&str, &[u8])] = vec![("data/names.ron", table)].leak();
    let game = Fake {
        sources: Some(files),
        ..Fake::default()
    };
    let GameBake {
        bake,
        bundle,
        formats,
        ..
    } = prepared(&game, None).unwrap();
    let bake = Bake::new(bake.stamp()).asset::<shuyi_assets::names::Names>("data/names");
    let baked = bake.bake(&formats, &bundle, None).unwrap();
    assert!(load_time(&bake, &formats, &bundle, None) > 100);
    assert!(load_time(&bake, &formats, &bundle, Some(&baked.bytes)) > 100);
}

#[test]
fn a_content_root_is_baked_by_the_tool_program_built_with_it() {
    let program = GameProgram {
        package: "moon-garden".to_owned(),
        bin: None,
        example: Some("tools".to_owned()),
        features: vec!["tools".to_owned()],
        args: Vec::new(),
        ..GameProgram::default()
    };
    let input = BakeInput {
        target: Some("playdate".to_owned()),
        sheet: Some("sheet.png".to_owned()),
        content: Some("demo/files".to_owned()),
        audio: Some("out/audio".to_owned()),
        ..BakeInput::default()
    };
    let out = out_file(&input);
    assert_eq!(out, "target/shuyi/playdate.shuyipak");
    // Its own `bake` takes all the input but the folder, which it is built
    // with, and answers in JSON; it is built in a profile of its own.
    assert_eq!(
        content_cargo_args(&program, &input, &out),
        [
            "run",
            "--profile",
            "shuyi-content",
            "--config",
            "profile.shuyi-content.inherits=\"dev\"",
            "--quiet",
            "-p",
            "moon-garden",
            "--example",
            "tools",
            "--features",
            "tools",
            "--",
            "bake",
            "--target",
            "playdate",
            "--out",
            "target/shuyi/playdate.shuyipak",
            "--sheet",
            "sheet.png",
            "--audio",
            "out/audio",
            "--json",
        ]
    );
    // The project's own profile gives way to it: cargo takes one.
    let named = GameProgram {
        profile: Some("bots".to_owned()),
        ..program.clone()
    };
    assert_eq!(
        content_cargo_args(&named, &input, &out),
        content_cargo_args(&program, &input, &out)
    );
    // A check of a pack through it is the same, with `--check`.
    let check = BakeInput {
        check: true,
        ..BakeInput::default()
    };
    assert_eq!(
        content_args(&check, "g.pack"),
        ["--out", "g.pack", "--check", "--json"]
    );
    // A content folder is baked for the language too.
    let japanese = BakeInput {
        lang: Some("ja".to_owned()),
        ..BakeInput::default()
    };
    assert_eq!(
        content_args(&japanese, "g.pack"),
        ["--out", "g.pack", "--lang", "ja", "--json"]
    );
}

#[test]
fn a_content_root_is_a_folder_of_the_project_and_needs_the_tool_program() {
    let dir = folder("content");
    fs::create_dir_all(dir.join("demo/files")).unwrap();
    let found = content_folder(&dir, "demo/files").unwrap();
    assert!(found.is_absolute() && found.ends_with("files"), "{found:?}");
    for wrong in [
        "/demo",
        "demo/../files",
        "demo\\files",
        "c:/demo",
        "demo//files",
        // Refused by `inside`, as an output path through MCP is.
        "",
        "..",
        "demo/./files",
        "demo:files",
        "\\\\host\\demo",
    ] {
        let refused = content_folder(&dir, wrong).unwrap_err();
        assert!(
            refused.contains("from the project's root"),
            "{wrong}: {refused}"
        );
    }
    let missing = content_folder(&dir, "demo/none").unwrap_err();
    assert!(missing.contains("isn't a folder"), "{missing}");
    let bake_of = |content: &str| {
        let input = BakeInput {
            content: Some(content.to_owned()),
            ..BakeInput::default()
        };
        bake(&Fake::default(), &project(&dir), &input)
    };
    let answer = bake_of("demo/none");
    assert_eq!(answer.code.as_deref(), Some(codes::FILE.0));
    // The tools running now embed their own files: a folder needs the tool
    // program the project names, built with it.
    let answer = bake_of("demo/files");
    assert_eq!(answer.code.as_deref(), Some(codes::PROJECT_FILE.0));
    assert!(
        answer.error.unwrap().contains("names no game tool program"),
        "a project with no `game` part"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// A WAV file of `samples` of silence, mono, 16-bit, at the audio bake's
/// rate.
fn silence(samples: usize) -> Vec<u8> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: shuyi_assets::audio::SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = std::io::Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for _ in 0..samples {
        writer.write_sample(0_i16).unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

/// The files under `dir`, by their paths from it with `/`, sorted.
fn files_under(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(at) = todo.pop() {
        for entry in fs::read_dir(&at).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else {
                let name = path.strip_prefix(dir).unwrap().to_string_lossy();
                found.push(name.replace(std::path::MAIN_SEPARATOR, "/"));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn the_audio_is_baked_for_the_target_into_its_folder_emptied_first() {
    let dir = folder("audio");
    let game = Fake {
        sounds: Some(vec![
            ("sfx/blip.wav".to_owned(), silence(100)),
            ("sfx/door.wav".to_owned(), silence(3000)),
        ]),
        ..Fake::default()
    };
    // What an earlier bake left there is gone.
    let stale = dir.join("out/audio/audio/sfx/old.wav");
    fs::create_dir_all(stale.parent().unwrap()).unwrap();
    fs::write(&stale, b"old").unwrap();
    fs::write(dir.join("out/audio").join(AUDIO_MARKER), b"").unwrap();
    let input = BakeInput {
        target: Some("playdate".to_owned()),
        audio: Some("out/audio".to_owned()),
        ..BakeInput::default()
    };
    let answer = bake(&game, &project(&dir), &input);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    assert_eq!(output.pack.as_ref().unwrap().audio_files, Some(2));
    assert_eq!(
        files_under(&dir.join("out/audio")),
        [AUDIO_MARKER, "audio/sfx/blip.wav", "audio/sfx/door.wav"]
    );
    assert!(
        text(&output).ends_with("  sounds and music: 2 file(s) baked\n"),
        "{}",
        text(&output)
    );
    // Each file made is kept, so the next bake doesn't decode it again.
    assert!(audio_cache(&project(&dir)).starts_with(dir.join("target/shuyi")));
    assert_eq!(files_under(&audio_cache(&project(&dir))).len(), 2);
    // A game with no audio: the folder isn't made, and the pack is.
    let answer = bake(&Fake::default(), &project(&dir), &input);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.unwrap().pack.unwrap().audio_files, None);
    assert!(!dir.join("out/audio").exists());
    // A sound file that isn't one, and audio with no target.
    let missing = Fake {
        sounds: Some(vec![("sfx/broken.wav".to_owned(), b"not a wav".to_vec())]),
        ..Fake::default()
    };
    let answer = bake(&missing, &project(&dir), &input);
    assert_eq!(answer.code.as_deref(), Some(codes::FILE.0));
    assert!(
        answer
            .error
            .unwrap()
            .starts_with("the game's audio: sounds/sfx/broken.wav"),
        "the file, by its name"
    );
    let untargeted = BakeInput {
        target: None,
        ..input
    };
    let answer = bake(&game, &project(&dir), &untargeted);
    assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_proves_the_pack_file_equal_to_the_sources_and_names_a_changed_one() {
    // The sources with the names table changed after the bake.
    static CHANGED: &[(&str, &[u8])] = &[
        ("data/names.ron", br#"{"hero": "Bea"}"#),
        ("data/palette.ron", br##"{"black": "#000000"}"##),
        ("images/a.png", b"not really a picture"),
    ];
    let dir = folder("check");
    let input = BakeInput {
        target: Some("desktop".to_owned()),
        out: Some("out/game.pack".to_owned()),
        ..BakeInput::default()
    };
    let checked = BakeInput {
        check: true,
        ..input.clone()
    };
    // Nothing baked yet: no file to check.
    let answer = bake(&Fake::default(), &project(&dir), &checked);
    assert_eq!(answer.code.as_deref(), Some(codes::FILE.0), "{answer:?}");
    assert!(answer.error.unwrap().starts_with("out/game.pack: "));
    let answer = bake(&Fake::default(), &project(&dir), &input);
    assert!(answer.ok, "{answer:?}");
    let answer = bake(&Fake::default(), &project(&dir), &checked);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    assert_eq!((output.errors.len(), output.pack.is_none()), (0, true));
    assert_eq!(
        text(&output),
        "bake --check: the pack reads as its sources\n"
    );
    // A source changed after the bake: the check names it.
    let changed = Fake {
        sources: Some(CHANGED),
        ..Fake::default()
    };
    let answer = bake(&changed, &project(&dir), &checked);
    assert!(!answer.ok, "{answer:?}");
    let files: Vec<String> = answer
        .result
        .unwrap()
        .errors
        .iter()
        .map(|problem| problem.file.clone())
        .collect();
    assert!(
        files.iter().any(|file| file.ends_with("data/names.ron")),
        "{files:?}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_spans_constructor_builds_what_a_literal_built() {
    let built = PackSpan::new("title", 120).with_bytes(4_096);
    let literal = PackSpan {
        folder: "title".into(),
        start: 120,
        bytes: 4_096,
    };
    assert_eq!(built, literal);
    assert_eq!(PackSpan::new("part1", 4_216).bytes, 0);
}

/// A game that ships the sounds `names`.
fn shipping(names: &[&str]) -> Fake {
    Fake {
        sounds: Some(
            names
                .iter()
                .map(|name| ((*name).to_owned(), silence(100)))
                .collect(),
        ),
        ..Fake::default()
    }
}

/// `bake` for the Playdate with `args` after it, as the command line reads
/// them, at the project in `dir`.
fn on_the_command_line(game: &Fake, dir: &Path, args: &[&str]) -> serde_json::Value {
    let project = Ok(project(dir));
    let at = At {
        cwd: dir,
        project: &project,
        game: Some(game),
    };
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    let Ok(said) = cli::answer(Op::Bake, true, &args, at) else {
        panic!("{args:?}: the command line answered with no JSON");
    };
    serde_json::from_str(&said.json).unwrap()
}

#[test]
fn audio_is_never_baked_over_a_folder_no_bake_made() {
    let dir = folder("audio-unfit");
    let elsewhere = folder("audio-elsewhere");
    let mine = [
        dir.join("shuyi.ron"),
        dir.join("files/data.ron"),
        dir.join("crates/game/files/audio.ron"),
        dir.join("out/keep.txt"),
        elsewhere.join("keep.txt"),
    ];
    for file in &mine {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, b"mine").unwrap();
    }
    let game = shipping(&["sfx/blip.wav"]);
    let whole = elsewhere.to_string_lossy().into_owned();
    for audio in [".", "", "crates/game/files", "files", &whole] {
        let said = on_the_command_line(&game, &dir, &["--target", "playdate", "--audio", audio]);
        assert_eq!(said["code"], codes::FILE.0, "`{audio}`: {said}");
        let error = said["error"].as_str().unwrap();
        assert!(error.contains(&format!("--audio `{audio}`")), "{error}");
        assert!(!dir.join("target").exists(), "`{audio}`: nothing written");
    }
    let said = on_the_command_line(&game, &dir, &["--audio", "out"]);
    assert_eq!(said["code"], codes::WRONG_ARGUMENTS.0, "no target: {said}");
    // Arguments that are wrong, and a check, remove nothing: not even from
    // a folder an earlier bake made.
    for marked in [false, true] {
        if marked {
            fs::write(dir.join("out").join(AUDIO_MARKER), b"").unwrap();
        }
        for more in [
            &["--target", "playdat"][..],
            &["--target", "playdate", "--check"][..],
        ] {
            let args = [&["--audio", "out"][..], more].concat();
            let said = on_the_command_line(&game, &dir, &args);
            assert_eq!(said["ok"], false, "{said}");
            assert!(dir.join("out/keep.txt").is_file(), "{args:?}");
        }
    }
    for file in &mine {
        assert_eq!(fs::read(file).unwrap(), b"mine", "{}", file.display());
    }
    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&elsewhere).unwrap();
}

#[test]
fn a_second_bake_empties_the_folder_the_first_made() {
    let dir = folder("audio-twice");
    let args = ["--target", "playdate", "--audio", "out/audio"];
    let first = shipping(&["sfx/blip.wav", "sfx/door.wav"]);
    let said = on_the_command_line(&first, &dir, &args);
    assert_eq!(said["ok"], true, "{said}");
    let said = on_the_command_line(&shipping(&["sfx/blip.wav"]), &dir, &args);
    assert_eq!(said["ok"], true, "{said}");
    assert_eq!(
        files_under(&dir.join("out/audio")),
        [AUDIO_MARKER, "audio/sfx/blip.wav"]
    );
    // A pack written into the folder is written after it is emptied.
    let inside = [&args[..], &["--out", "out/audio/game.pack"][..]].concat();
    let said = on_the_command_line(&first, &dir, &inside);
    assert_eq!(said["ok"], true, "{said}");
    assert!(dir.join("out/audio/game.pack").is_file());
    fs::remove_dir_all(&dir).unwrap();
}

/// The input of a bake in the language `tag`.
fn in_lang(tag: &str) -> BakeInput {
    BakeInput {
        lang: Some(tag.to_owned()),
        ..BakeInput::default()
    }
}

#[test]
fn a_bake_in_one_language_carries_its_chain_and_says_what_it_left_out() {
    let dir = folder("one-language");
    let game = Fake::spoken(SPOKEN);
    let answer = bake(&game, &project(&dir), &in_lang("ja"));
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    let pack = output.pack.as_ref().unwrap();
    assert_eq!(pack.file, "target/shuyi/game-ja.shuyipak");
    assert_eq!(pack.lang.as_deref(), Some("ja"));
    assert_eq!(pack.without, ["lang/fr", "lang/pt", "lang/pt-BR"]);
    let shown = text(&output);
    assert!(
        shown.starts_with("bake: target/shuyi/game-ja.shuyipak in ja: 7 files, 2 baked"),
        "{shown}"
    );
    assert!(
        shown.contains("\n  left out: lang/fr, lang/pt, lang/pt-BR\n"),
        "{shown}"
    );
    let bytes = fs::read(dir.join(&pack.file)).unwrap();
    let opened = Pack::open(&bytes, "fake for all").unwrap();
    assert_eq!(opened.info().lang.as_deref(), Some("ja"));
    let paths: Vec<&str> = opened.files().iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "data/names.ron",
            "data/palette.ron",
            "en.ron",
            "images/a.png",
            "lang/ja/files/images/a.png",
            "lang/ja/lang.ron",
            "lang/ja/ui.ron",
        ]
    );
    // Its content is what it carries, whatever the files left out hold.
    let whole = Bundle::new(vec![Layer::table("base", SPOKEN)]);
    let reduced = whole.clone().without(pack.without.clone());
    assert_eq!(opened.info().content, reduced.fingerprint());
    assert_ne!(opened.info().content, whole.fingerprint());
    let mut changed = SPOKEN.to_vec();
    for file in &mut changed {
        if file.0 == "lang/fr/ui.ron" {
            file.1 = b"[ ]";
        }
    }
    let changed = Fake::spoken(changed.leak());
    assert!(bake(&changed, &project(&dir), &in_lang("ja")).ok);
    assert_eq!(fs::read(dir.join(&pack.file)).unwrap(), bytes);
    // The tag is read in any case.
    let upper = bake(&game, &project(&dir), &in_lang("JA"));
    assert_eq!(upper.result.unwrap().pack.unwrap().file, pack.file);
    assert_eq!(fs::read(dir.join(&pack.file)).unwrap(), bytes);
    // A tag with parents carries their packs.
    let brazil = bake(&game, &project(&dir), &in_lang("pt_br"));
    let brazil = brazil.result.unwrap().pack.unwrap();
    assert_eq!(brazil.file, "target/shuyi/game-pt-BR.shuyipak");
    assert_eq!(brazil.without, ["lang/fr", "lang/ja"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bake_refuses_a_language_it_cant_make_a_build_in() {
    let dir = folder("no-language");
    let game = Fake::spoken(SPOKEN);
    let answer = on_the_command_line(&game, &dir, &["--lang", "7"]);
    assert_eq!(answer["code"], codes::WRONG_ARGUMENTS.0, "{answer}");
    assert!(
        answer["error"]
            .as_str()
            .unwrap()
            .starts_with("--lang `7`: "),
        "{answer}"
    );
    let answer = bake(&game, &project(&dir), &in_lang("de"));
    assert_eq!(
        answer.code.as_deref(),
        Some(codes::LANGUAGE.0),
        "{answer:?}"
    );
    assert_eq!(
        answer.error.as_deref(),
        Some("no pack for de or its parents; the game's languages are en, fr, ja, pt, pt-BR")
    );
    // The source needs no pack.
    assert!(bake(&game, &project(&dir), &in_lang("en")).ok);
    let unnamed = Fake {
        languages: None,
        ..Fake::spoken(SPOKEN)
    };
    let answer = bake(&unnamed, &project(&dir), &in_lang("ja"));
    assert_eq!(
        answer.code.as_deref(),
        Some(codes::NOT_OFFERED.0),
        "{answer:?}"
    );
    assert!(answer.error.unwrap().contains("GameBake::with_languages"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_check_in_one_language_proves_its_pack_and_refuses_anothers() {
    let dir = folder("check-language");
    let game = Fake::spoken(SPOKEN);
    let input = |tag: Option<&str>, check| BakeInput {
        out: Some("g.pack".to_owned()),
        lang: tag.map(str::to_owned),
        check,
        ..BakeInput::default()
    };
    assert!(bake(&game, &project(&dir), &input(Some("ja"), false)).ok);
    let answer = bake(&game, &project(&dir), &input(Some("ja"), true));
    assert!(answer.ok, "{answer:?}");
    let refused = |tag: Option<&str>| {
        let answer = bake(&game, &project(&dir), &input(tag, true));
        assert_eq!(
            answer.code.as_deref(),
            Some(codes::LANGUAGE.0),
            "{answer:?}"
        );
        answer.error.unwrap()
    };
    let said = refused(Some("fr"));
    assert!(
        said.starts_with("g.pack was baked for `ja`, not `fr`"),
        "{said}"
    );
    let said = refused(None);
    assert!(
        said.starts_with("g.pack was baked for `ja`, not every language"),
        "{said}"
    );
    assert!(bake(&game, &project(&dir), &input(Some("fr"), false)).ok);
    let said = refused(Some("ja"));
    assert!(
        said.starts_with("g.pack was baked for `fr`, not `ja`"),
        "{said}"
    );
    fs::remove_dir_all(&dir).unwrap();
}
