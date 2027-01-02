//! `clip` and `compare` on a game on the short path whose block moves by
//! a step its `speed.ron` sets: the span, the stride and the caps, the
//! same bytes from the same replay, and a comparison's halves.

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::Serialize;
use shuyi_assets::ContentError;
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::keymap::UiAction;
use shuyi_platform::BasicGame;
use shuyi_ui::basic::BasicData;
use shuyi_ui::frame::EngineColor;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::{Ctx, FrameInput, Screen, Transition};

use super::*;
use crate::basic::BasicTools;

include!("../../../../ui/src/basic/template_files.rs");

/// The game's own part: the block's step, from `speed.ron`.
#[derive(Debug, serde::Deserialize)]
struct Speed {
    step: u32,
}

type Data = BasicData<UiAction, Speed>;

/// A block that moves `step` cells right each frame, wrapping at 30.
struct Mover {
    x: u32,
}

/// What the scene's data says of the block.
#[derive(Serialize, JsonSchema)]
struct At {
    x: u32,
    row: u32,
}

impl Screen<Data> for Mover {
    fn name(&self) -> &'static str {
        "mover"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, _: &FrameInput<UiAction>) -> Transition<Data> {
        self.x = (self.x + ctx.game.own.step) % 30;
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let ink = ctx.palette.engine(EngineColor::Text);
        let bg = ctx.palette.engine(EngineColor::Background);
        buf.print(i32::try_from(self.x).unwrap_or_default(), 0, "#", ink, bg);
    }
}

/// `speed.ron` read.
fn speed(bundle: &Bundle) -> Result<Speed, Vec<ContentError>> {
    let text = bundle.file("speed.ron").unwrap_or_default();
    ron::from_str(&text).map_err(|e| vec![ContentError::new("speed.ron", e.to_string())])
}

fn tools() -> BasicTools<UiAction, Speed> {
    let app = shuyi_platform::AppInfo::new("Mover", "com.example.mover", "0.1.0");
    // The template's files and the block's speed.
    let speed_ron = b"// How far the block moves a frame.\n(step: 1)\n";
    let files = GOOD
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()));
    let files = files
        .chain([("speed.ron".to_owned(), speed_ron.to_vec())])
        .collect();
    let files = Layer::owned("files".to_owned(), files).unwrap();
    let game = BasicGame::with_own(app, files, speed, |_| Box::new(Mover { x: 0 }));
    BasicTools::new(game).with_scene("block", |m: &Mover| {
        (format!("x {}", m.x), At { x: m.x, row: 0 })
    })
}

/// A folder of its own for a test's files.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-clip-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A clip of 20 idle frames.
fn twenty() -> ClipInput {
    ClipInput {
        frames: 20,
        ..ClipInput::default()
    }
}

/// Each frame of the GIF `bytes` as shown, as RGBA, with its width: each
/// written part over the frames before it.
fn decoded(bytes: &[u8]) -> (u16, Vec<Vec<u8>>) {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = options.read_info(bytes).unwrap();
    let width = decoder.width();
    let mut canvas = vec![0; usize::from(width) * usize::from(decoder.height()) * 4];
    let mut frames = Vec::new();
    while let Some(frame) = decoder.read_next_frame().unwrap() {
        let line = usize::from(frame.width) * 4;
        for (y, row) in (usize::from(frame.top)..).zip(frame.buffer.chunks(line)) {
            let at = (y * usize::from(width) + usize::from(frame.left)) * 4;
            canvas[at..at + line].copy_from_slice(row);
        }
        frames.push(canvas.clone());
    }
    (width, frames)
}

/// The frames `pick` wants of `0..n`, asked in order.
fn picked(mut pick: Pick, n: u32) -> Vec<u32> {
    (0..n).filter(|&f| pick.wants(f)).collect()
}

#[test]
fn the_span_and_stride_pick_frames_from_the_first_in_the_span() {
    let input = ClipInput {
        from: 5,
        to: Some(15),
        stride: 3,
        ..ClipInput::default()
    };
    assert_eq!(picked(Pick::of(&input), 30), [5, 8, 11, 14]);
    // A span from before the run's first frame starts at that frame.
    let mut pick = Pick::of(&ClipInput {
        stride: 2,
        ..ClipInput::default()
    });
    let from_two: Vec<u32> = (2..9).filter(|&f| pick.wants(f)).collect();
    assert_eq!(from_two, [2, 4, 6, 8]);
}

#[test]
fn a_frame_asked_about_twice_is_picked_once() {
    let mut pick = Pick::of(&ClipInput::default());
    assert!(pick.wants(0));
    assert!(!pick.wants(0), "a wait of 0 asks again");
    assert!(pick.wants(1));
    // Through a clip: the start's frame, then a wait of 0.
    let root = scratch("twice");
    let mut input = ClipInput {
        max_frames: 4,
        ..twenty()
    };
    input.script.steps.push(crate::frame_png::Step::Wait(0.0));
    let answer = clip(&tools(), &root, &input);
    assert_eq!(answer.result.unwrap().gif.frames, [0, 1, 2, 3]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_frames_held_in_memory_are_capped() {
    let tenth = usize::try_from(MAX_HELD_BYTES / 10).unwrap();
    assert_eq!(frames_held(tenth, 1), 10);
    assert_eq!(frames_held(tenth, 4), 2);
    assert_eq!(frames_held(usize::MAX, 4), 1, "at least one");
    assert_eq!(frames_held(0, 1), u32::try_from(MAX_HELD_BYTES).unwrap());
    // A comparison of 100 frames at 768 by 768 isn't cut.
    assert_eq!(COMPARE_COPIES, 2);
    assert!(frames_held(768 * 768 * 4, COMPARE_COPIES) >= 100);
}

#[test]
fn the_frame_cap_cuts_the_clip_and_says_where() {
    let input = ClipInput {
        stride: 2,
        max_frames: 3,
        ..ClipInput::default()
    };
    let mut pick = Pick::of(&input);
    let wanted: Vec<u32> = (0..20).filter(|&f| pick.wants(f)).collect();
    assert_eq!(wanted, [0, 2, 4]);
    assert_eq!(pick.cut(), Some(6));
    assert_eq!(Pick::of(&input).cut(), None);
}

/// A change to a clip's input.
type Set = fn(&mut ClipInput);

#[test]
fn an_input_out_of_its_ranges_is_refused_naming_the_field() {
    let wrong: [(Set, &str); 7] = [
        (|i| i.stride = 0, "stride"),
        (|i| i.stride = MAX_STRIDE + 1, "stride"),
        (|i| i.max_frames = 0, "max_frames"),
        (|i| i.max_frames = MAX_CLIP_FRAMES + 1, "max_frames"),
        (|i| i.max_bytes = MAX_BYTES + 1, "max_bytes"),
        (|i| i.scale = Some(0), "scale"),
        (|i| (i.from, i.to) = (9, Some(8)), "to"),
    ];
    for (set, field) in wrong {
        let mut input = ClipInput::default();
        set(&mut input);
        let e = input.check().unwrap_err();
        assert!(e.starts_with(field), "{e}");
    }
    assert_eq!(ClipInput::default().check(), Ok(()));
}

#[test]
fn a_clip_of_one_replay_is_the_same_bytes_twice() {
    let root = scratch("same");
    let mut input = twenty();
    input.start = Vec::new();
    input.stride = 2;
    input.out = Some("a.gif".to_owned());
    let first = clip(&tools(), &root, &input);
    assert!(first.ok, "{:?}", first.error);
    input.out = Some("b.gif".to_owned());
    let second = clip(&tools(), &root, &input);
    let (a, b) = (
        fs::read(root.join("a.gif")).unwrap(),
        fs::read(root.join("b.gif")).unwrap(),
    );
    assert_eq!(a, b);
    let (one, two) = (first.result.unwrap(), second.result.unwrap());
    assert_eq!(one.gif.digest, two.gif.digest);
    assert_eq!(one.gif.digest, sha256::hex(&a));
    // The frame it starts on, then every other one of the 20 idle frames.
    assert_eq!(one.gif.frames, [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20]);
    assert_eq!(one.run_frames, 20);
    assert_eq!(one.top_screen, "mover");
    let (_, frames) = decoded(&a);
    assert_eq!(frames.len(), 11);
    assert_ne!(frames[0], frames[1], "the block moved");
    insta::assert_snapshot!("clip_digest", one.gif.digest);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_clip_over_its_byte_cap_is_refused_and_writes_nothing() {
    let root = scratch("bytes");
    let input = ClipInput {
        max_bytes: 10,
        ..twenty()
    };
    let answer = clip(&tools(), &root, &input);
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
    assert!(answer.error.unwrap().contains("more than max_bytes (10)"));
    assert!(!root.join("clip.gif").exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_clip_cut_at_its_frame_cap_says_so_in_its_limits() {
    let root = scratch("cut");
    let input = ClipInput {
        max_frames: 4,
        ..twenty()
    };
    let answer = clip(&tools(), &root, &input);
    let gif = &answer.result.as_ref().unwrap().gif;
    assert_eq!(gif.frames, [0, 1, 2, 3]);
    assert_eq!(gif.cut_at, Some(4));
    assert!(
        answer.limits[0].contains("frame 4 and later"),
        "{:?}",
        answer.limits
    );
    let _ = fs::remove_dir_all(root);
}

/// A comparison of `speed.ron`'s step, `a` against `b`, over 10 frames.
fn step(a: &str, b: &str) -> CompareInput {
    CompareInput {
        clip: ClipInput {
            frames: 10,
            ..ClipInput::default()
        },
        file: "speed.ron".to_owned(),
        field: "step".to_owned(),
        a: a.to_owned(),
        b: b.to_owned(),
    }
}

#[test]
fn a_value_against_itself_gives_two_identical_halves() {
    let root = scratch("itself");
    let answer = compare(&tools(), &root, &step("2", "2"));
    assert!(answer.ok, "{:?}", answer.error);
    let output = answer.result.unwrap();
    assert!(output.same_pictures);
    assert_eq!(output.differing, 0);
    let (width, frames) = decoded(&fs::read(root.join("compare.gif")).unwrap());
    let width = usize::from(width);
    let half = (width - GAP as usize) / 2;
    for frame in &frames {
        for row in frame.chunks(width * 4) {
            let (left, right) = (&row[..half * 4], &row[(half + GAP as usize) * 4..]);
            assert_eq!(left, right);
        }
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn two_values_differ_in_the_pictures_and_the_scenes_numbers() {
    let root = scratch("two");
    let answer = compare(&tools(), &root, &step("1", "2"));
    assert!(answer.ok, "{:?}", answer.error);
    let output = answer.result.unwrap();
    assert!(!output.same_pictures);
    assert_eq!(output.differing, 1, "{:?}", answer.limits);
    let x = &output.numbers[0];
    assert_eq!((x.path.as_str(), x.differs), ("/x", true));
    // From x 0, ten frames of a step each.
    assert_eq!(x.a, Some(10.into()));
    assert_eq!(x.b, Some(20.into()));
    assert!(!output.numbers[1].differs, "the row is the same");
    assert!(compare_text(&output).contains("/x: 10 | 20"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_setting_that_isnt_there_or_isnt_ron_is_refused() {
    let root = scratch("wrong");
    let mut input = step("1", "2");
    input.file = "nope.ron".to_owned();
    let answer = compare(&tools(), &root, &input);
    assert!(
        answer
            .error
            .unwrap()
            .contains("nope.ron: no such text file")
    );
    let answer = compare(&tools(), &root, &step("1", "(unclosed"));
    assert_eq!(answer.code.as_deref(), Some(codes::GAME_ERROR.0));
    let mut input = step("1", "2");
    input.field = "a..b".to_owned();
    let answer = compare(&tools(), &root, &input);
    assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_cli_reads_a_clip_and_a_comparison() {
    let args = |text: &str| -> Vec<String> { text.split(' ').map(str::to_owned).collect() };
    let input = parse_args(
        &args("out.gif --wait 1 --from 3 --stride 2 --max-frames 9"),
        &[],
    )
    .unwrap();
    assert_eq!(input.out.as_deref(), Some("out.gif"));
    assert_eq!((input.from, input.stride, input.max_frames), (3, 2, 9));
    assert_eq!(input.script.steps.len(), 1);
    assert!(
        parse_args(&args("--a 1"), &[]).is_err(),
        "compare's flags only"
    );
    let input = parse_compare_args(&args("--file s.ron --field step --a 1 --b 2"), &[]).unwrap();
    assert_eq!(
        (input.file.as_str(), input.a.as_str(), input.b.as_str()),
        ("s.ron", "1", "2")
    );
    assert!(parse_args(&args("--stride 0"), &[]).is_err());
}

/// The project's folder `name` with the file `levels/one.txt`.
fn with_level(name: &str) -> PathBuf {
    let root = scratch(name);
    fs::create_dir_all(root.join("levels")).unwrap();
    fs::write(root.join("levels/one.txt"), "a level").unwrap();
    root
}

/// A frame of waiting, then `levels/one.txt` dropped.
fn dropping() -> Script {
    Script::new(vec![
        crate::frame_png::Step::Wait(1.0 / 60.0),
        crate::frame_png::Step::Drop("levels/one.txt".to_owned()),
    ])
}

/// That `answer` failed with `SH0001` at the drop, step 2, after the frame
/// before it played: no panic, the step named, the frame in its limits.
fn stopped_at_the_drop<T: std::fmt::Debug>(answer: &Answer<T>) {
    assert!(!answer.ok, "{answer:?}");
    assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
    let error = answer.error.as_deref().unwrap_or_default();
    assert!(error.starts_with("step 2: drop: "), "{error}");
    assert!(error.contains("one.txt"), "{error}");
    assert_eq!(answer.limits, [run::stopped_on(1)], "{answer:?}");
}

#[test]
fn a_dropped_file_that_cant_be_read_is_each_operations_answer_not_a_panic() {
    let root = with_level("unreadable");
    let Some(_held) = crate::contract::fake::unreadable(&root.join("levels/one.txt")) else {
        // Only a superuser on Unix reads it anyway.
        #[cfg(not(unix))]
        panic!("the file couldn't be held unreadable");
        #[cfg(unix)]
        return;
    };
    let run_input = run::RunInput {
        script: dropping(),
        ..run::RunInput::default()
    };
    stopped_at_the_drop(&run::run_at(&tools(), &root, &run_input));
    stopped_at_the_drop(&run::scene_at(&tools(), &root, &run_input));
    let clip_input = ClipInput {
        script: dropping(),
        ..twenty()
    };
    stopped_at_the_drop(&clip(&tools(), &root, &clip_input));
    assert!(!root.join("clip.gif").exists());
    let mut compared = step("1", "2");
    compared.clip.script = dropping();
    fs::write(root.join("speed.ron"), "(step: 1)").unwrap();
    stopped_at_the_drop(&compare(&tools(), &root, &compared));

    // MCP's `step`: the session stands on the frame it stopped on.
    let project = crate::project::Project {
        root: root.clone(),
        config: crate::project::Config::default(),
    };
    let game = tools();
    let mut host = crate::mcp::host::Host::new(&game, project);
    let mut ask = |op, input| {
        let request = crate::mcp::host::Request { op, input };
        host.call(&request).answer.unwrap()
    };
    assert_eq!(ask(Op::Start, serde_json::json!({}))["ok"], true);
    let script = serde_json::json!({ "script": dropping() });
    let stepped = ask(Op::Step, script);
    assert_eq!(stepped["code"], codes::WRONG_ARGUMENTS.0, "{stepped}");
    assert!(
        stepped["error"]
            .as_str()
            .unwrap()
            .starts_with("step 2: drop: ")
    );
    assert_eq!(stepped["limits"][0], run::stopped_on(1));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_dropped_file_is_the_projects_wherever_the_tools_run() {
    let root = with_level("rooted");
    // The tests run in the crate's folder, which has no `levels/one.txt`.
    assert!(!std::path::Path::new("levels/one.txt").exists());
    let input = run::RunInput {
        script: dropping(),
        ..run::RunInput::default()
    };
    let answer = run::run_at(&tools(), &root, &input);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.unwrap().frames, 2);
    // The file it names must be the project's.
    let input = run::RunInput {
        script: Script::new(vec![crate::frame_png::Step::Drop("no/such.txt".to_owned())]),
        ..run::RunInput::default()
    };
    let answer = run::run_at(&tools(), &root, &input);
    assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
    assert!(
        answer
            .error
            .unwrap()
            .contains("is no file in the game's folder")
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_cli_leaves_a_dropped_file_to_the_projects_folder() {
    // From a folder below the project's, `levels/one.txt` isn't there: the
    // parsers read the step, and the operation looks for the file in the
    // project's folder.
    let args = |text: &str| -> Vec<String> { text.split(' ').map(str::to_owned).collect() };
    let clip = parse_args(&args("--drop levels/one.txt"), &[]).unwrap();
    assert_eq!(clip.script, dropping_only());
    let compared = parse_compare_args(
        &args("--file s.ron --field step --a 1 --b 2 --drop levels/one.txt"),
        &[],
    )
    .unwrap();
    assert_eq!(compared.clip.script, dropping_only());
    let run = run::RunInput {
        script: dropping_only(),
        ..run::RunInput::default()
    };
    assert_eq!(run.check(), Ok(()));
}

/// `levels/one.txt` dropped, alone.
fn dropping_only() -> Script {
    Script::new(vec![crate::frame_png::Step::Drop(
        "levels/one.txt".to_owned(),
    )])
}
