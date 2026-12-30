//! The clips' order, against a reference laid out one entry a
//! millisecond, and the set file's format: its checks, its picture and
//! its writer.
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

use super::*;
use crate::bundle::Bundle;
use crate::format::builtin_tests::{ANIMATIONS, bundle};
use crate::format::{Format, Formats};
use crate::image::png_header;

/// A clip of `ms` (one frame each, showing its index) in `direction`,
/// played as `repeat`.
fn clip(ms: &[u32], direction: Direction, repeat: Repeat) -> AnimationClip<usize> {
    let frames = ms
        .iter()
        .enumerate()
        .map(|(show, &ms)| ClipFrame { show, ms })
        .collect();
    AnimationClip::new(frames)
        .with_direction(direction)
        .with_repeat(repeat)
}

/// What `clip` shows at each of `times`.
fn shown(clip: &AnimationClip<usize>, times: &[u64]) -> Vec<Option<usize>> {
    times.iter().map(|&t| frame_at(clip, t).copied()).collect()
}

const THREE: [u32; 3] = [100, 200, 300];

#[test]
fn forward_shows_first_to_last() {
    let c = clip(&THREE, Direction::Forward, Repeat::Loop);
    assert_eq!(c.cycle_ms(), 600);
    let times = [0, 99, 100, 299, 300, 599, 600, 700];
    let expected = [0, 0, 1, 1, 2, 2, 0, 1].map(Some);
    assert_eq!(shown(&c, &times), expected);
}

#[test]
fn reverse_shows_last_to_first() {
    let c = clip(&THREE, Direction::Reverse, Repeat::Loop);
    let times = [0, 299, 300, 499, 500, 599, 600];
    let expected = [2, 2, 1, 1, 0, 0, 2].map(Some);
    assert_eq!(shown(&c, &times), expected);
}

#[test]
fn ping_pong_goes_and_comes_back_showing_each_end_once() {
    let c = clip(&THREE, Direction::PingPong, Repeat::Loop);
    // 0 1 2 1: 100 + 200 + 300 + 200.
    assert_eq!(c.cycle_ms(), 800);
    let times = [0, 100, 300, 599, 600, 799, 800, 900];
    let expected = [0, 1, 2, 2, 1, 1, 0, 1].map(Some);
    assert_eq!(shown(&c, &times), expected);
}

#[test]
fn a_one_frame_ping_pong_shows_its_frame() {
    let c = clip(&[40], Direction::PingPong, Repeat::Loop);
    assert_eq!(c.cycle_ms(), 40);
    assert_eq!(shown(&c, &[0, 39, 40, 1000]), [Some(0); 4]);
}

#[test]
fn once_and_times_hold_their_end_frame() {
    let ends = [
        (Direction::Forward, 2),
        (Direction::Reverse, 0),
        (Direction::PingPong, 0),
    ];
    for (direction, end) in ends {
        let once = clip(&THREE, direction, Repeat::Once);
        let length = once.cycle_ms();
        assert_eq!(once.length_ms(), Some(length));
        assert!(!once.ended(length - 1));
        assert!(once.ended(length));
        assert_eq!(once.index_at(length), Some(end), "{direction:?}");
        assert_eq!(once.index_at(u64::MAX), Some(end), "{direction:?}");
        let twice = clip(&THREE, direction, Repeat::Times(2));
        assert_eq!(twice.length_ms(), Some(2 * length));
        // Its second cycle plays as the first.
        assert_eq!(twice.index_at(length), once.index_at(0));
        assert!(!twice.ended(2 * length - 1));
        assert_eq!(twice.index_at(2 * length), Some(end));
    }
}

#[test]
fn a_loop_never_ends() {
    let c = clip(&THREE, Direction::Forward, Repeat::Loop);
    assert_eq!(c.length_ms(), None);
    assert!(!c.ended(u64::MAX));
}

#[test]
fn a_clip_with_no_frame_shows_none() {
    let c = clip(&[], Direction::PingPong, Repeat::Once);
    assert_eq!(c.cycle_ms(), 0);
    assert_eq!(c.index_at(0), None);
    assert_eq!(frame_at(&c, 5), None);
}

#[test]
fn a_cycle_of_0_ms_shows_the_first_frame_of_its_order() {
    let forward = clip(&[0, 0], Direction::Forward, Repeat::Loop);
    assert_eq!(forward.index_at(7), Some(0));
    let reverse = clip(&[0, 0], Direction::Reverse, Repeat::Loop);
    assert_eq!(reverse.index_at(7), Some(1));
    // Played once, it has ended from the start, and still shows its first
    // frame, not the end frame a clip of some length holds.
    let once = clip(&[0, 0], Direction::Forward, Repeat::Once);
    assert!(once.ended(0));
    assert_eq!(once.index_at(0), Some(0));
    assert_eq!(once.index_at(u64::MAX), Some(0));
}

#[test]
fn the_largest_numbers_neither_panic_nor_overflow() {
    // 0 1 2 1: the middle frame of 0 ms counts twice.
    let huge = clip(
        &[u32::MAX, 0, u32::MAX],
        Direction::PingPong,
        Repeat::Times(u16::MAX),
    );
    let cycle = 2 * u64::from(u32::MAX);
    assert_eq!(huge.cycle_ms(), cycle);
    assert_eq!(huge.length_ms(), Some(cycle * u64::from(u16::MAX)));
    for t in [0, u64::from(u32::MAX), cycle, u64::MAX - 1, u64::MAX] {
        assert!(huge.index_at(t).is_some());
    }
    let many = clip(
        &[u32::MAX; 64],
        Direction::PingPong,
        Repeat::Times(u16::MAX),
    );
    let cycle = 126 * u64::from(u32::MAX);
    assert_eq!(many.length_ms(), Some(cycle * u64::from(u16::MAX)));
    assert_eq!(many.index_at(u64::MAX), Some(0));
}

#[test]
fn a_clip_built_in_code_loops_forward() {
    let c = AnimationClip::new(vec![ClipFrame { show: 'a', ms: 1 }]);
    assert_eq!((c.direction, c.repeat), (Direction::Forward, Repeat::Loop));
    assert_eq!(Direction::default(), Direction::Forward);
    assert_eq!(Repeat::default(), Repeat::Loop);
}

/// The indices of `clip`'s cycle, written out from the module's docs.
fn cycle_order(n: usize, direction: Direction) -> Vec<usize> {
    match direction {
        Direction::Forward => (0..n).collect(),
        Direction::Reverse => (0..n).rev().collect(),
        Direction::PingPong => (0..n).chain((1..n.saturating_sub(1)).rev()).collect(),
    }
}

/// What `c` shows at `t`, from its cycle laid out one entry a
/// millisecond.
fn reference(c: &AnimationClip<usize>, t: u64) -> usize {
    let n = c.frames.len();
    let order = cycle_order(n, c.direction);
    let laid: Vec<usize> = order
        .iter()
        .flat_map(|&i| core::iter::repeat_n(i, c.frames[i].ms as usize))
        .collect();
    let cycles = match c.repeat {
        Repeat::Loop => None,
        Repeat::Once => Some(1),
        Repeat::Times(k) => Some(u64::from(k)),
    };
    let len = laid.len() as u64;
    match cycles {
        Some(k) if t >= len * k => match c.direction {
            Direction::Forward => n - 1,
            Direction::Reverse | Direction::PingPong => 0,
        },
        _ => laid[usize::try_from(t % len).unwrap_or_default()],
    }
}

fn direction() -> impl Strategy<Value = Direction> {
    prop_oneof![
        Just(Direction::Forward),
        Just(Direction::Reverse),
        Just(Direction::PingPong),
    ]
}

fn repeat() -> impl Strategy<Value = Repeat> {
    prop_oneof![
        Just(Repeat::Loop),
        Just(Repeat::Once),
        (1..4_u16).prop_map(Repeat::Times),
    ]
}

/// Clips of 1 to 6 frames of 1 to 20 ms, in every direction and repeat.
fn small_clip() -> impl Strategy<Value = AnimationClip<usize>> {
    (
        prop::collection::vec(1..=20_u32, 1..=6),
        direction(),
        repeat(),
    )
        .prop_map(|(ms, direction, repeat)| clip(&ms, direction, repeat))
}

/// A rectangle inside a 32 × 32 picture.
fn rect() -> impl Strategy<Value = ImageRect> {
    (0..32_u32, 0..32_u32).prop_flat_map(|(x, y)| {
        (1..=32 - x, 1..=32 - y).prop_map(move |(w, h)| ImageRect { x, y, w, h })
    })
}

/// A set over `water.png` that the format accepts.
fn valid_set() -> impl Strategy<Value = AnimationSet> {
    let frame = (rect(), 1..=u32::MAX).prop_map(|(show, ms)| ClipFrame { show, ms });
    let repeat = prop_oneof![
        Just(Repeat::Loop),
        Just(Repeat::Once),
        (1..=u16::MAX).prop_map(Repeat::Times),
    ];
    let one = (prop::collection::vec(frame, 1..4), direction(), repeat).prop_map(
        |(frames, direction, repeat)| {
            AnimationClip::new(frames)
                .with_direction(direction)
                .with_repeat(repeat)
        },
    );
    prop::collection::btree_map("[a-z \"\\\\é]{1,8}", one, 1..4)
        .prop_map(|clips| AnimationSet::new("water.png", clips))
}

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: RngSeed::Fixed(2231),
        ..ProptestConfig::default()
    })]

    #[test]
    fn frame_at_is_the_cycle_laid_out_one_entry_a_millisecond(c in small_clip()) {
        let end = c.cycle_ms() * 3 + c.length_ms().unwrap_or(0) + 5;
        for t in 0..end {
            prop_assert_eq!(frame_at(&c, t).copied(), Some(reference(&c, t)), "at {}", t);
        }
    }

    #[test]
    fn a_loop_is_periodic(c in small_clip(), t in 0..10_000_u64) {
        let c = c.with_repeat(Repeat::Loop);
        prop_assert_eq!(c.index_at(t), c.index_at(t + c.cycle_ms()));
    }

    #[test]
    fn a_ping_pong_loop_never_shows_a_frame_twice_running(
        ms in prop::collection::vec(1..=20_u32, 2..=6),
    ) {
        let c = clip(&ms, Direction::PingPong, Repeat::Loop);
        // One entry a frame shown, over three cycles.
        let mut seen = Vec::new();
        let mut t = 0;
        while t < 3 * c.cycle_ms() {
            let i = c.index_at(t).unwrap_or(usize::MAX);
            seen.push(i);
            t += u64::from(c.frames[i].ms);
        }
        prop_assert!(seen.windows(2).all(|w| w[0] != w[1]), "{:?}", seen);
    }

    #[test]
    fn no_clip_and_no_time_panic(
        ms in prop::collection::vec(prop_oneof![Just(0), Just(u32::MAX), any::<u32>()], 0..8),
        direction in direction(),
        times in prop_oneof![Just(0), Just(u16::MAX), any::<u16>()],
        t in prop_oneof![Just(u64::MAX), any::<u64>()],
    ) {
        for repeat in [Repeat::Loop, Repeat::Once, Repeat::Times(times)] {
            let c = clip(&ms, direction, repeat);
            let shown = c.index_at(t);
            prop_assert_eq!(shown.is_none(), ms.is_empty());
            prop_assert!(shown.is_none_or(|i| i < ms.len()));
            let _ = (c.length_ms(), c.ended(t));
        }
    }

    #[test]
    fn what_encode_writes_decodes_to_the_set_encoded(set in valid_set()) {
        prop_assert_eq!(round_trip(&set), Ok(set));
    }
}

/// The fixtures' bundle: the set and its 32 × 32 picture.
fn water() -> &'static Bundle {
    with_set(ANIMATIONS)
}

/// `set` at `anim/water.ron`, beside a 32 × 32 `anim/water.png`.
fn with_set(set: &str) -> &'static Bundle {
    bundle(vec![
        ("anim/water.ron", set.into()),
        ("anim/water.png", png_header(32, 32)),
    ])
}

/// What the format reads at `anim/water.ron` of `files`.
fn read(files: &Bundle) -> Result<AnimationSet, Vec<ContentError>> {
    let path = AssetPath::in_bundle(files, "anim/water.ron");
    let bytes = files.bytes("anim/water.ron").unwrap_or_default();
    AnimationSetRon.decode(&path, &bytes, &DecodeCx::in_bundle(files))
}

/// The errors of reading `set` beside the picture.
fn errors(set: &str) -> Vec<String> {
    read(with_set(set))
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// `set` written by the format, then read beside the picture.
fn round_trip(set: &AnimationSet) -> Result<AnimationSet, Vec<String>> {
    let text = String::from_utf8(AnimationSetRon.encode(set)).unwrap_or_default();
    read(with_set(Box::leak(text.into_boxed_str())))
        .map_err(|e| e.iter().map(ToString::to_string).collect())
}

#[test]
fn the_fixture_loads_and_names_its_picture_in_the_bundle() {
    let set = Formats::standard().load::<AnimationSet>(water(), "anim/water");
    let set = set.unwrap_or_default();
    assert_eq!(set.image, "water.png");
    assert_eq!(set.image_path("anim"), "anim/water.png");
    let names: Vec<&str> = set.clips.keys().map(String::as_str).collect();
    assert_eq!(names, ["splash", "waves", "wind"]);
    let wind = set
        .clip("wind")
        .cloned()
        .unwrap_or_else(|| AnimationClip::new(vec![]));
    assert_eq!(
        (wind.direction, wind.repeat),
        (Direction::PingPong, Repeat::Times(3))
    );
    let waves = set
        .clip("waves")
        .cloned()
        .unwrap_or_else(|| AnimationClip::new(vec![]));
    assert_eq!(
        (waves.direction, waves.repeat),
        (Direction::Forward, Repeat::Loop)
    );
    assert_eq!(
        frame_at(&waves, 260),
        Some(&ImageRect {
            x: 16,
            y: 0,
            w: 16,
            h: 16
        })
    );
    assert!(set.clip("rain").is_none());
}

#[test]
fn a_picture_below_the_set_is_named_from_its_folder() {
    let set = AnimationSet::new("sheets/water.png", BTreeMap::new());
    assert_eq!(set.image_path("anim"), "anim/sheets/water.png");
    assert_eq!(set.image_path(""), "sheets/water.png");
}

#[test]
fn the_fixture_written_reads_back_equal() {
    let set = read(water()).unwrap_or_default();
    let text = String::from_utf8(AnimationSetRon.encode(&set)).unwrap_or_default();
    assert!(!text.contains('\r'), "{text}");
    assert_eq!(round_trip(&set), Ok(set));
}

const FILE: &str = "base/anim/water.ron";

#[test]
fn each_clip_problem_names_the_set_file_and_the_clip() {
    let one = |clip: &str| format!("(image: \"water.png\", clips: {{{clip}}})");
    let cases = [
        (
            "(image: \"water.png\", clips: {})".to_owned(),
            "no clip: a set has at least one",
        ),
        (
            one("\"\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 1)])"),
            "a clip is named \"\": name it",
        ),
        (one("\"waves\": (frames: [])"), "clip \"waves\": no frame"),
        (
            one("\"waves\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 0)])"),
            "clip \"waves\": frame 0 lasts 0 milliseconds; a frame lasts at least 1",
        ),
        (
            one("\"waves\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 5)], repeat: Times(0))"),
            "clip \"waves\": Times(0) never plays; repeat at least once",
        ),
        (
            one(
                "\"waves\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 5), (show: (x: 20, y: 0, w: 16, h: 16), ms: 5)])",
            ),
            "clip \"waves\": frame 1 (16 × 16 pixels at 20, 0) lies outside the picture's 32 × 32",
        ),
        (
            one("\"waves\": (frames: [(show: (x: 0, y: 0, w: 0, h: 4), ms: 5)])"),
            "clip \"waves\": frame 0 is empty (0 × 4 pixels)",
        ),
        (
            one("\"waves\": (frames: [(show: (x: 4294967295, y: 0, w: 4294967295, h: 1), ms: 5)])"),
            "clip \"waves\": frame 0 (4294967295 × 1 pixels at 4294967295, 0) lies outside the \
             picture's 32 × 32",
        ),
    ];
    for (set, message) in cases {
        assert_eq!(errors(&set), [format!("{FILE}: {message}")], "{set}");
    }
}

#[test]
fn every_problem_is_reported_at_once() {
    let set = "(image: \"water.png\", clips: {\"a\": (frames: []), \"b\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 0)], repeat: Times(0))})";
    assert_eq!(errors(set).len(), 3, "{:?}", errors(set));
}

#[test]
fn an_image_outside_the_sets_folder_names_the_set_file() {
    let frames = "clips: {\"a\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 1)])}";
    let cases = [
        (
            "",
            "image is empty: name the picture, from the set's folder",
        ),
        (
            "/water.png",
            "image \"/water.png\" starts with /: name it from the set's folder",
        ),
        (
            "../water.png",
            "image \"../water.png\" leaves the set's folder: name a picture inside it",
        ),
        (
            "a/../../water.png",
            "image \"a/../../water.png\" leaves the set's folder: name a picture inside it",
        ),
    ];
    for (image, message) in cases {
        let set = format!("(image: {image:?}, {frames})");
        assert_eq!(errors(&set), [format!("{FILE}: {message}")], "{image}");
    }
}

#[test]
fn a_missing_or_bad_picture_names_the_picture() {
    let alone = bundle(vec![("anim/water.ron", ANIMATIONS.into())]);
    let missing: Vec<String> = read(alone)
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        missing,
        ["base/anim/water.png: file not found in asset bundle"]
    );
    let bad = bundle(vec![
        ("anim/water.ron", ANIMATIONS.into()),
        ("anim/water.png", b"not a picture".to_vec()),
    ]);
    let bad: Vec<String> = read(bad)
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].starts_with("base/anim/water.png: "), "{bad:?}");
}

#[test]
fn a_syntax_error_and_a_misspelt_field_give_a_line_and_column() {
    let syntax = errors("(\n    image: \"water.png\",\n    clips: {\"a\" (frames: [])},\n)");
    assert_eq!(syntax.len(), 1);
    assert!(syntax[0].starts_with(&format!("{FILE}:3:")), "{syntax:?}");
    let field = errors(
        "(\n    image: \"water.png\",\n    clips: {\"a\": (frames: [(show: (x: 0, y: 0, w: 1, h: 1), ms: 1)], repaet: Once)},\n)",
    );
    assert_eq!(field.len(), 1);
    assert!(field[0].starts_with(&format!("{FILE}:3:")), "{field:?}");
    assert!(field[0].contains("repaet"), "{field:?}");
}
