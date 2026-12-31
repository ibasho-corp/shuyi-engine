//! The toy game's tools, as its tool program (the `toy` example) runs
//! them on `toy/shuyi.ron`, and `run --perf` on its fake clock.

use std::fs;
use std::path::Path;

use shuyi_cli::codec::{decode_apng, decode_png, encode_apng, encode_png};
use shuyi_cli::contract::perf;
use shuyi_cli::contract::run::{self as run_op, RunInput, RunOutput};
use shuyi_cli::frame_png::{self, Capture, Image, kept, preview};
use shuyi_cli::project::{Preview, Shot};
use shuyi_cli::toy::ToyTools;
use shuyi_cli::{GameTools, Project, run};
use shuyi_ui::perf::PerfLine;

use crate::{args, scratch};

/// The toy's project, with its root moved to `root` (where pictures go).
fn toy_project(root: &Path) -> Project {
    let toy = Path::new(env!("CARGO_MANIFEST_DIR")).join("toy");
    let mut project = Project::load(&toy).unwrap_or_else(|e| panic!("{e}"));
    project.root = root.to_path_buf();
    project
}

#[test]
fn the_toys_project_names_its_tool_program() {
    let project = toy_project(Path::new("."));
    let game = project.config.game.unwrap();
    assert_eq!(
        game.cargo_args("frame-png", &[]).join(" "),
        "run --quiet -p shuyi-cli --example toy --features toy -- frame-png"
    );
}

#[test]
fn frame_png_renders_the_toy() {
    let dir = scratch("toy-frame");
    let project = toy_project(&dir);
    let picture = |extra: &[&str]| {
        let mut all = vec!["frame-png", "toy.png", "--scale", "1"];
        all.extend_from_slice(extra);
        assert_eq!(run(&project, &args(&all), Some(&ToyTools)), 0, "{extra:?}");
        decode_png(&fs::read(dir.join("toy.png")).unwrap()).unwrap()
    };
    let (width, height, home) = picture(&[]);
    assert!(width > 0 && height > 0);
    // Something is drawn on the clear colour: the toy's text, as boxes.
    let first = &home[..4];
    assert!(home.chunks(4).any(|p| p != first));
    // Its own option and a step change the picture.
    let (_, _, lobby) = picture(&["--lobby"]);
    assert_ne!(lobby, home);
    let (_, _, moved) = picture(&["--lobby", "--keys", "Down"]);
    assert_ne!(moved, lobby);
    // Help and bad arguments.
    assert_eq!(
        run(&project, &args(&["frame-png", "--help"]), Some(&ToyTools)),
        0
    );
    let bad = args(&["frame-png", "t.png", "--light", "dusk"]);
    assert_eq!(run(&project, &bad, Some(&ToyTools)), 2);
    // An unknown target exits as SH3003 does, as `check` and `bake` do.
    let moon = args(&["frame-png", "t.png", "--target", "moon"]);
    assert_eq!(
        run(&project, &moon, Some(&ToyTools)),
        shuyi_cli::contract::codes::exit_code(Some("SH3003"))
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The lobby's Talk opened, as 8 frames 50 ms apart: a sheet of labelled
/// cells in which the line types on, and a summary of each cell's time
/// and screen.
#[test]
fn frame_png_writes_a_sheet_of_the_talk_typing_on() {
    let dir = scratch("toy-sheet");
    let project = toy_project(&dir);
    let all = args(&[
        "frame-png",
        "toy.png",
        "--scale",
        "1",
        "--lobby",
        "--keys",
        "Down Down f",
        "--every",
        "0.05",
        "--count",
        "8",
    ]);
    assert_eq!(run(&project, &all, Some(&ToyTools)), 0);
    let options = frame_png::parse_args(&all[1..], ToyTools.frame_options()).unwrap();
    let said = frame_png::run(&dir, &options, &ToyTools, None).unwrap();
    let times = [0, 50, 100, 150, 200, 250, 300, 350];
    for ms in times {
        assert!(said.contains(&format!("\n  +{ms}ms talk")), "{said}");
    }
    let shots = ToyTools
        .frames(
            &options.game,
            &options.script,
            Some(1),
            Capture::new(8).and_then(|c| c.every(3)).unwrap(),
        )
        .unwrap();
    for pair in shots[..6].windows(2) {
        assert_ne!(pair[0].image, pair[1].image, "the line types on");
    }
    // 8 cells, 3 in a row: 3 rows, each cell under a 14-pixel strip.
    let (width, height, _) = decode_png(&fs::read(dir.join("toy.png")).unwrap()).unwrap();
    let (w, h) = (shots[0].image.width, shots[0].image.height);
    assert_eq!((width, height), (2 + 3 * (w + 2), 2 + 3 * (14 + h + 2)));
    fs::remove_dir_all(&dir).unwrap();
}

/// The same 8 frames as a GIF: it decodes to exactly the captured pixels,
/// loops forever, and shows each frame 5 hundredths of a second.
#[test]
fn frame_png_writes_a_gif_of_exactly_the_captured_frames() {
    let dir = scratch("toy-gif");
    let project = toy_project(&dir);
    let all = args(&[
        "frame-png",
        "out.gif",
        "--scale",
        "1",
        "--lobby",
        "--keys",
        "Down Down f",
        "--every",
        "0.05",
        "--count",
        "8",
        "--gif",
    ]);
    assert_eq!(run(&project, &all, Some(&ToyTools)), 0);
    let options = frame_png::parse_args(&all[1..], ToyTools.frame_options()).unwrap();
    let shots = ToyTools
        .frames(
            &options.game,
            &options.script,
            Some(1),
            Capture::new(8).and_then(|c| c.every(3)).unwrap(),
        )
        .unwrap();
    let mut decode = gif::DecodeOptions::new();
    decode.set_color_output(gif::ColorOutput::RGBA);
    let bytes = fs::read(dir.join("out.gif")).unwrap();
    let mut decoder = decode.read_info(&bytes[..]).unwrap();
    assert_eq!(decoder.repeat(), gif::Repeat::Infinite);
    let mut frames = 0;
    while let Some(frame) = decoder.read_next_frame().unwrap() {
        let shot = &shots[frames].image;
        assert_eq!(
            (u32::from(frame.width), u32::from(frame.height)),
            (shot.width, shot.height)
        );
        assert_eq!(frame.delay, 5);
        assert!(*frame.buffer == shot.rgba[..], "frame {frames}");
        frames += 1;
    }
    assert_eq!(frames, 8);
    fs::remove_dir_all(&dir).unwrap();
}

/// The toy's preview: `frame-png --preview` writes `preview.png` from the
/// project's `preview` part, which `check` passes, and `check` names what
/// differs in a file that is no longer what the part makes, ending with
/// the command that remakes it. The same frames written with another
/// compression pass.
#[test]
fn frame_png_writes_the_preview_and_check_names_what_differs() {
    let dir = scratch("toy-preview");
    let mut project = toy_project(&dir);
    let part = [
        "--scale",
        "1",
        "--lobby",
        "--keys",
        "Down Down f",
        "--every",
        "0.05",
        "--count",
        "4",
        "--apng",
    ];
    project.config.preview = Some(Preview::new(part.map(str::to_owned).to_vec()));
    let file = dir.join(preview::FILE);
    assert!(
        preview::check(&project, &ToyTools)
            .unwrap_err()
            .contains("preview.png")
    );
    assert_eq!(
        run(
            &project,
            &args(&["frame-png", "--preview"]),
            Some(&ToyTools)
        ),
        0
    );
    assert_eq!(preview::check(&project, &ToyTools), Ok(()));
    // `--preview` takes no other argument.
    let mixed = args(&["frame-png", "--preview", "--scale", "2"]);
    assert_eq!(run(&project, &mixed, Some(&ToyTools)), 2);

    let made = decode_apng(&fs::read(&file).unwrap()).unwrap();
    let remake = "\nremake it: shuyi frame-png --preview";
    let failed = |frames: &[&Image], every: u16| {
        fs::write(&file, encode_apng(frames, every).unwrap()).unwrap();
        let error = preview::check(&project, &ToyTools).unwrap_err();
        assert!(error.ends_with(remake), "{error}");
        error
    };
    let frames: Vec<&Image> = made.frames.iter().collect();
    // One pixel of one frame.
    let mut changed = made.frames[2].clone();
    changed.rgba[4 * 7] ^= 0xff;
    let mut with_change = frames.clone();
    with_change[2] = &changed;
    let error = failed(&with_change, 3);
    assert!(
        error.starts_with("preview.png is stale: frame 3's pixels differ from what shuyi.ron's `preview` makes, first at (7, 0)"),
        "{error}"
    );
    // One frame fewer.
    let error = failed(&frames[..3], 3);
    assert!(
        error.contains("it has 3 frames, and shuyi.ron's `preview` makes 4"),
        "{error}"
    );
    // Another delay.
    let error = failed(&frames, 4);
    assert!(error.contains("frame 1 is shown 4/60 s"), "{error}");

    // The same frames at another compression: other bytes, and they pass.
    let mut other = Vec::new();
    {
        let first = &made.frames[0];
        let mut encoder = png::Encoder::new(&mut other, first.width, first.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fastest);
        encoder.set_animated(4, 0).unwrap();
        encoder.set_frame_delay(3, 60).unwrap();
        let mut writer = encoder.write_header().unwrap();
        for frame in &made.frames {
            writer.write_image_data(&frame.rgba).unwrap();
        }
        writer.finish().unwrap();
    }
    assert_ne!(other, encode_apng(&frames, 3).unwrap());
    fs::write(&file, &other).unwrap();
    assert_eq!(preview::check(&project, &ToyTools), Ok(()));

    // No file.
    fs::remove_file(&file).unwrap();
    let error = preview::check(&project, &ToyTools).unwrap_err();
    assert!(error.ends_with(remake), "{error}");
    fs::remove_dir_all(&dir).unwrap();
}

/// The toy's shots: `frame-png --shots` writes `shots/<name>.png` for each
/// of the project's `shots`, which `check_shots` passes, and `check_shots`
/// names what differs in each file that is no longer what its shot makes,
/// each ending with the command that remakes it, and a file no shot names,
/// which no command removes. `--shot <name>` writes one.
#[test]
fn frame_png_writes_the_shots_and_check_shots_names_what_differs() {
    let dir = scratch("toy-shots");
    let mut project = toy_project(&dir);
    let shot = |list: &[&str]| Shot::new(list.iter().map(|a| (*a).to_owned()).collect());
    project.config.shots.insert(
        "lobby".to_owned(),
        shot(&["--lobby", "--keys", "Down", "--scale", "1"]),
    );
    project.config.shots.insert(
        "plasma".to_owned(),
        shot(&[
            "--plasma", "--wait", "0.2", "--scale", "1", "--target", "playdate",
        ]),
    );
    let remake = |name: &str| format!("\nremake it: shuyi frame-png --shot {name}");
    let error = kept::check_shots(&project, &ToyTools).unwrap_err();
    assert!(
        error.contains("shots/lobby.png") && error.contains(&remake("lobby")),
        "{error}"
    );
    assert!(error.contains(&remake("plasma")), "{error}");

    // A file no shot names: `--shots` writes the shots, fails on it and
    // leaves it, as it may be the game's own; and a project with no shots
    // writes nothing.
    fs::create_dir_all(dir.join("shots")).unwrap();
    fs::write(dir.join("shots/old.png"), b"old").unwrap();
    let shots = args(&["frame-png", "--shots"]);
    let none = toy_project(&dir);
    assert_eq!(run(&none, &shots, Some(&ToyTools)), 2);
    assert!(!dir.join("shots/lobby.png").exists());
    assert_eq!(run(&project, &shots, Some(&ToyTools)), 1);
    assert!(dir.join("shots/old.png").exists());
    assert_eq!(
        kept::check_shots(&project, &ToyTools).unwrap_err(),
        "shots/old.png: no shot of shuyi.ron's `shots` makes it: remove it, or name it in \
         `shots`; shots/ holds the shots alone"
    );
    fs::remove_file(dir.join("shots/old.png")).unwrap();
    assert_eq!(run(&project, &shots, Some(&ToyTools)), 0);
    assert_eq!(kept::check_shots(&project, &ToyTools), Ok(()));
    let lobby = dir.join("shots/lobby.png");
    let (width, height, made) = decode_png(&fs::read(&lobby).unwrap()).unwrap();
    // The Playdate's display, black and white.
    let (pw, ph, _) = decode_png(&fs::read(dir.join("shots/plasma.png")).unwrap()).unwrap();
    assert_eq!((pw, ph), (400, 240));

    // `--shot` and `--shots` take no other argument, and `--shot` a name
    // there is.
    for bad in [
        &["frame-png", "--shots", "--scale", "2"][..],
        &["frame-png", "--shot"],
        &["frame-png", "--shot", "lobby", "--scale", "2"],
        &["frame-png", "out.png", "--shots"],
        &["frame-png", "--shot", "nope"],
    ] {
        assert_eq!(run(&project, &args(bad), Some(&ToyTools)), 2, "{bad:?}");
    }

    let failed = |name: &str| {
        let error = kept::check_shot(&project, &ToyTools, name).unwrap_err();
        assert!(error.ends_with(&remake(name)), "{error}");
        assert!(kept::check_shots(&project, &ToyTools).is_err());
        error
    };
    // One pixel.
    let mut changed = made.clone();
    changed[4 * (width as usize * 2 + 5)] ^= 0xff;
    fs::write(&lobby, encode_png(width, height, &changed).unwrap()).unwrap();
    assert_eq!(
        failed("lobby"),
        format!(
            "shots/lobby.png is stale: its pixels differ from what shuyi.ron's `shots` makes of \
             `lobby`, first at (5, 2){}",
            remake("lobby")
        )
    );
    // Another size.
    let wider = vec![0; made.len() + 4 * height as usize];
    fs::write(&lobby, encode_png(width + 1, height, &wider).unwrap()).unwrap();
    assert!(failed("lobby").starts_with(&format!(
        "shots/lobby.png is stale: it is {}×{height}, and shuyi.ron's `shots` makes `lobby` \
             {width}×{height}",
        width + 1
    )));
    // `--shot` remakes it.
    let one = args(&["frame-png", "--shot", "lobby"]);
    assert_eq!(run(&project, &one, Some(&ToyTools)), 0);
    assert_eq!(kept::check_shots(&project, &ToyTools), Ok(()));
    // No file.
    fs::remove_file(&lobby).unwrap();
    assert!(failed("lobby").starts_with(&lobby.display().to_string()));
    fs::remove_dir_all(&dir).unwrap();
}

/// The toy's grid field with the debug view's `grid` channel on
/// (ADR-0085): the cell lines, the map's bounds, the cursor's cell and the
/// pieces' over it, a golden picture (the `.png` beside the `.snap`).
#[test]
fn frame_png_draws_the_grid_channel_over_the_field() {
    let dir = scratch("toy-debug");
    let project = toy_project(&dir);
    let png = |out: &str, extra: &[&str]| {
        let mut all = vec!["frame-png", out, "--field", "--scale", "1"];
        all.extend_from_slice(extra);
        assert_eq!(run(&project, &args(&all), Some(&ToyTools)), 0, "{extra:?}");
        fs::read(dir.join(out)).unwrap()
    };
    let plain = png("field.png", &[]);
    let grid = png("grid.png", &["--debug", "grid"]);
    assert_ne!(grid, plain);
    // A channel no screen offers draws nothing.
    assert_eq!(png("none.png", &["--debug", "collision"]), plain);
    // Every channel: the grid and the game's readout (ADR-0153).
    let readout = png("readout.png", &["--debug", "grid,readout"]);
    assert_ne!(readout, grid);
    assert_eq!(png("all.png", &["--debug", "all"]), readout);
    insta::assert_binary_snapshot!("field_debug_grid.png", grid.clone());
    // On every frame of a sheet: each cell of a two-frame sheet differs
    // from the plain one's, and the first is the one picture's.
    let frames = |extra: &[&str]| {
        let mut all = vec!["out.png", "--field", "--every", "0.05", "--count", "2"];
        all.extend_from_slice(extra);
        let options = frame_png::parse_args(&args(&all), ToyTools.frame_options()).unwrap();
        let (capture, _) = options.capture.unwrap();
        ToyTools
            .frames(&options.game, &options.script, Some(1), capture)
            .unwrap()
    };
    let (plain, debug) = (frames(&[]), frames(&["--debug", "grid"]));
    assert_eq!(debug.len(), 2);
    for (plain, debug) in plain.iter().zip(&debug) {
        assert_ne!(plain.image, debug.image);
    }
    let first = encode_png(
        debug[0].image.width,
        debug[0].image.height,
        &debug[0].image.rgba,
    );
    assert_eq!(first.unwrap(), grid);
    let sheet = png(
        "sheet.png",
        &["--debug", "grid", "--every", "0.05", "--count", "2"],
    );
    assert_ne!(
        sheet,
        png("plain-sheet.png", &["--every", "0.05", "--count", "2"])
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// The plasma stage's pictures a skin paints at run time (ADR-0078), as
/// `frame-png` paints them for the desktop and for the Playdate, black and
/// white: golden pictures (the `.png` beside each `.snap`).
#[test]
fn frame_png_paints_the_plasma_on_the_desktop_and_the_playdate() {
    let dir = scratch("toy-plasma");
    let project = toy_project(&dir);
    let png = |out: &str, extra: &[&str]| {
        let mut all = vec![
            "frame-png",
            out,
            "--plasma",
            "--wait",
            "0.2",
            "--scale",
            "1",
        ];
        all.extend_from_slice(extra);
        assert_eq!(run(&project, &args(&all), Some(&ToyTools)), 0, "{extra:?}");
        fs::read(dir.join(out)).unwrap()
    };
    let desktop = png("plasma.png", &[]);
    let playdate = png("plasma-playdate.png", &["--target", "playdate"]);
    let (width, height, _) = decode_png(&playdate).unwrap();
    assert_eq!((width, height), (400, 240));
    insta::assert_binary_snapshot!("plasma.png", desktop);
    insta::assert_binary_snapshot!("plasma_playdate.png", playdate);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn lang_status_reports_the_toys_debug_pack() {
    let project = toy_project(Path::new("."));
    assert_eq!(
        run(&project, &args(&["lang-status", "dbg"]), Some(&ToyTools)),
        0
    );
    assert_eq!(
        run(&project, &args(&["lang-status", "zz"]), Some(&ToyTools)),
        2
    );
    assert_eq!(run(&project, &args(&["lang-status"]), Some(&ToyTools)), 2);
    let report = shuyi_cli::lang_status::report(
        &shuyi_cli::GameTools::lang(&ToyTools).unwrap().lang,
        &[] as &[&str],
        &shuyi_assets::font::CellWidths::NARROW,
        "dbg",
        &shuyi_cli::lang_status::Options::default(),
    )
    .unwrap();
    assert!(
        report.starts_with("lang-status dbg (Debug, machine-made): "),
        "{report}"
    );
}

/// `run` on the toy with `perf` on, `frames` idle frames, the trace
/// written to `perf_out` (from `dir`) if given.
fn run_with_perf(
    dir: &Path,
    frames: u32,
    perf_out: Option<&str>,
) -> shuyi_cli::contract::Answer<RunOutput> {
    let mut input = RunInput::default();
    input.frames = frames;
    input.perf = true;
    input.perf_out = perf_out.map(str::to_owned);
    run_op::run_at(&ToyTools, dir, &input)
}

#[test]
fn run_with_perf_on_the_toys_fake_clock_answers_the_same_summary_and_trace() {
    let dir = scratch("toy-perf");
    let answer = run_with_perf(&dir, 5, Some("traces/perf.jsonl"));
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.clone().unwrap();
    let mut summary = output.perf.clone().unwrap();
    let file = summary.file.take().unwrap();
    let written = std::path::absolute(dir.join("traces/perf.jsonl")).unwrap();
    assert_eq!(Path::new(&file), written);
    insta::assert_snapshot!(
        "toy_perf_summary",
        serde_json::to_string_pretty(&summary).unwrap()
    );
    // The fake memory's snapshots: before the script (frame 0) and after
    // the last frame, `update` grown by 16 KB a frame.
    let growth = summary.heap_growth.as_ref().unwrap();
    assert_eq!((growth.from, growth.to, growth.live_bytes), (0, 5, 81_920));
    assert_eq!(summary.heap_tags.len(), 4);
    let trace = fs::read_to_string(&file).unwrap();
    let kinds: Vec<String> = trace
        .lines()
        .map(|line| match serde_json::from_str(line).unwrap() {
            PerfLine::Frame(record) => format!("frame {}", record.frame),
            PerfLine::Snapshot(snapshot) => format!("snapshot {}", snapshot.frame),
            PerfLine::Diff(diff) => format!("diff {} {}", diff.from, diff.to),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "frame 1",
            "frame 2",
            "frame 3",
            "frame 4",
            "frame 5",
            "snapshot 0",
            "snapshot 5",
            "diff 0 5"
        ]
    );
    insta::assert_snapshot!("toy_perf_trace", trace);
    let text = run_op::text(&output);
    assert!(
        text.contains("heap grew 80.0 KB from frame 0 to 5: update +80.0 KB\n"),
        "{text}"
    );
    assert!(answer.limits.contains(&perf::TIMES.to_owned()));
    fs::remove_dir_all(&dir).unwrap();
}

/// A script's keys give the run's summary an input latency: each on the
/// record of the frame after the one that read it, on the fake clock.
#[test]
fn run_with_perf_and_a_script_answers_the_input_latency() {
    let dir = scratch("toy-perf-input");
    let mut input = RunInput::default();
    input.script = run_op::keys("f");
    input.frames = 5;
    input.perf = true;
    let answer = run_op::run_at(&ToyTools, &dir, &input);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    let latency = output.perf.as_ref().and_then(|perf| perf.input);
    let latency = latency.unwrap_or_else(|| panic!("no input latency: {output:?}"));
    assert!(latency.p50 > 0 && latency.worst < 10_000, "{latency:?}");
    let text = run_op::text(&output);
    assert!(text.contains(" ms; input p50 2."), "{text}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_plain_run_answers_no_perf_and_no_limit_of_it() {
    let dir = scratch("toy-plain");
    let mut input = RunInput::default();
    input.frames = 1;
    let plain = run_op::run_at(&ToyTools, &dir, &input);
    assert!(plain.ok, "{plain:?}");
    assert_eq!(plain.result.as_ref().unwrap().perf, None);
    let json = serde_json::to_value(&plain).unwrap();
    assert!(json["result"]["perf"].is_null(), "{json}");
    let measured = run_with_perf(&dir, 1, None);
    let mut limits = measured.limits.clone();
    limits.retain(|limit| limit != perf::TIMES);
    assert_eq!(limits, plain.limits);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_run_of_700_frames_keeps_600_and_says_100_were_dropped() {
    let dir = scratch("toy-perf-700");
    let answer = run_with_perf(&dir, 700, None);
    let summary = answer.result.unwrap().perf.unwrap();
    assert_eq!((summary.frames, summary.dropped), (600, 100));
    assert!(
        answer.limits.contains(&perf::dropped_limit(100)),
        "{:?}",
        answer.limits
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_trace_file_that_cant_be_written_fails_with_the_file_code() {
    let dir = scratch("toy-perf-unwritable");
    fs::write(dir.join("taken"), "a file, not a folder").unwrap();
    let answer = run_with_perf(&dir, 1, Some("taken/perf.jsonl"));
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert!(
        answer
            .error
            .unwrap()
            .starts_with("--perf-out taken/perf.jsonl: "),
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn verify_plays_the_toys_scenarios_and_names_what_failed() {
    use shuyi_cli::contract::verify::{self, VerifyInput};
    let dir = scratch("toy-verify");
    let plain = run_op::run_at(&ToyTools, &dir, &RunInput::default());
    let top = plain.result.unwrap().top_screen;
    let play = format!(
        r#"(about: "The toy.", scenarios: [
            (name: "opens", expect: [Is("/top_screen", "{top}"), Has("/frame")]),
            (name: "waits", steps: [wait(0.1)], expect: [Is("/top_screen", "nowhere")]),
        ])"#
    );
    fs::write(dir.join(verify::FILE), play).unwrap();
    let answer = verify::verify(&ToyTools, &dir, &VerifyInput::default());
    assert!(!answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    assert!(output.scenarios[0].passed, "{output:?}");
    let failure = output.scenarios[1].failure.clone().unwrap();
    assert_eq!(failure.found, Some(serde_json::json!(top)));
    assert!(!failure.frame.unwrap().contains("--- colours ---"));
    fs::remove_dir_all(&dir).unwrap();
}

/// The lobby's fade into the options (ticket 2339, ADR-0230): `frame-png`
/// turns idle motion on, as a platform does, so the look plays, and its
/// summary names it while it does. Half way, a golden picture (the `.png`
/// beside the `.snap`).
#[test]
fn frame_png_shows_the_lobbys_fade_half_way_and_names_it() {
    let shot = |extra: &[&str]| {
        let mut all = vec!["out.png", "--lobby", "--keys", "f"];
        all.extend_from_slice(extra);
        let options = frame_png::parse_args(&args(&all), ToyTools.frame_options()).unwrap();
        ToyTools
            .frame(&options.game, &options.script, Some(1))
            .unwrap()
    };
    let playing = shot(&[]);
    let (screen, look) = playing.shows.split_once(", ").unwrap();
    assert_eq!(screen, "options");
    assert!(
        look.starts_with("fade ") && look.ends_with("/1000"),
        "{}",
        playing.shows
    );
    assert_eq!(shot(&["--wait", "0.5"]).shows, "options");
    let half = shot(&["--wait", "0.2"]);
    assert!(half.shows.starts_with("options, fade "), "{}", half.shows);
    let png = encode_png(half.image.width, half.image.height, &half.image.rgba).unwrap();
    insta::assert_binary_snapshot!("lobby_fade_half_way.png", png);
}

/// The lobby's dissolve into Key bindings (ticket 4105): half way, half
/// the cells are the lobby's and half the Key bindings', in the 4 × 4
/// Bayer order. A golden picture (the `.png` beside the `.snap`).
#[test]
fn frame_png_shows_the_lobbys_dissolve_half_way() {
    let all = args(&["out.png", "--lobby", "--keys", "Down f", "--wait", "0.2"]);
    let options = frame_png::parse_args(&all, ToyTools.frame_options()).unwrap();
    let half = ToyTools
        .frame(&options.game, &options.script, Some(1))
        .unwrap();
    let (screen, look) = half.shows.split_once(", ").unwrap();
    assert_eq!(screen, "key_bindings");
    assert!(look.starts_with("dissolve "), "{}", half.shows);
    let png = encode_png(half.image.width, half.image.height, &half.image.rgba).unwrap();
    insta::assert_binary_snapshot!("lobby_dissolve_half_way.png", png);
}

/// The dot stopped (ticket 4153): its stop asks for a shake and a flash
/// (`Ctx::shake`, `Ctx::flash`), and `frame-png`, which turns idle motion
/// on as a platform does, paints the frame moved and veiled. The shake
/// outlasts the flash, and a second later the frame is still. A golden
/// sheet of 8 frames 2 frames apart from the stop (`--every 0.033
/// --count 8 --columns 4`): the flash fading, the `@`'s box shaking (the
/// `.png` beside the `.snap`).
#[test]
fn frame_png_shows_the_dots_stop_shaken_and_flashing() {
    let options = |extra: &[&str]| {
        let mut all = vec!["out.png", "--dot", "--keys", "Right"];
        all.extend_from_slice(extra);
        frame_png::parse_args(&args(&all), ToyTools.frame_options()).unwrap()
    };
    let shot = |extra: &[&str]| {
        let options = options(extra);
        ToyTools
            .frame(&options.game, &options.script, Some(1))
            .unwrap()
    };
    let stopped = shot(&[]);
    assert_eq!(stopped.shows, "dot");
    let still = shot(&["--wait", "1"]);
    // Under the flash every pixel is whiter (the toy's `@`, one shade off
    // its paper, is lost in it).
    let red = |image: &Image| image.rgba.chunks(4).map(|p| p[1]).min();
    assert!(red(&stopped.image) > red(&still.image));
    // Once the flash has faded, the `@`'s box is still moved by the shake.
    let (moved, at) = (
        dot_box(&shot(&["--wait", "0.15"]).image),
        dot_box(&still.image),
    );
    assert_ne!(moved, at);
    assert_eq!(
        (moved.2 - moved.0, moved.3 - moved.1),
        (at.2 - at.0, at.3 - at.1),
        "the same box, moved"
    );
    let options = options(&[]);
    let capture = Capture::new(8).and_then(|c| c.every(2)).unwrap();
    let shots = ToyTools
        .frames(&options.game, &options.script, Some(1), capture)
        .unwrap();
    assert_eq!(shots[0].image, stopped.image);
    let sheet = frame_png::sheet::build(&shots, capture.every, Some(4)).unwrap();
    let png = encode_png(sheet.width, sheet.height, &sheet.rgba).unwrap();
    insta::assert_binary_snapshot!("dot_stop_shaken_and_flashing.png", png);
}

/// The box of the pixels of `image` not of its most common colour: the
/// dot's `@`, `(left, top, right, bottom)`.
fn dot_box(image: &Image) -> (usize, usize, usize, usize) {
    let mut counts = std::collections::BTreeMap::<&[u8], usize>::new();
    for pixel in image.rgba.chunks(4) {
        *counts.entry(pixel).or_default() += 1;
    }
    let ground = counts.iter().max_by_key(|(_, n)| **n).map(|(p, _)| *p);
    let width = usize::try_from(image.width).unwrap_or_else(|e| panic!("{e}"));
    let mut found = (usize::MAX, usize::MAX, 0, 0);
    for (i, pixel) in image.rgba.chunks(4).enumerate() {
        if Some(pixel) != ground {
            let (x, y) = (i % width, i / width);
            found = (
                found.0.min(x),
                found.1.min(y),
                found.2.max(x),
                found.3.max(y),
            );
        }
    }
    found
}
