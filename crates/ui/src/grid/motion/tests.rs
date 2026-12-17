use proptest::prelude::*;
use shuyi_assets::anim::{AnimationClip, AnimationSet, ClipFrame, Direction};
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::format::Formats;
use shuyi_assets::image::{ImageId, ImageInfo, ImageRect, ImageTable};
use shuyi_core::Pos;

use super::*;

/// The 16 × 16 cell `i` across of a strip.
const fn cell(i: u32) -> ImageRect {
    ImageRect {
        x: 16 * i,
        y: 0,
        w: 16,
        h: 16,
    }
}

/// The clip of the cells `cells`, `ms` each, forward in a loop.
fn clip(cells: &[u32], ms: u32) -> AnimationClip {
    AnimationClip::new(
        cells
            .iter()
            .map(|&i| ClipFrame { show: cell(i), ms })
            .collect(),
    )
}

/// A table of the one picture `path`.
fn table(path: &'static str) -> ImageTable {
    ImageTable::new([(path, ImageInfo::new(64, 32))].into())
}

fn id(images: &ImageTable, path: &str) -> ImageId {
    images
        .id(path)
        .unwrap_or_else(|| panic!("no {path} in the table"))
}

#[test]
fn a_picture_with_no_clip_stays_still() {
    let empty = TileMotion::new();
    assert!(empty.is_empty());
    assert_eq!(empty, TileMotion::default());
    assert_eq!(empty.picture(cell(0), Pos::new(1, 2), 12_345), cell(0));
    let mut motion = TileMotion::new();
    motion.insert(cell(0), clip(&[0, 1], 200), TilePhase::Together);
    assert!(!motion.is_empty());
    assert_eq!(motion.picture(cell(5), Pos::new(1, 2), 200), cell(5));
    // A clip with no frame leaves its picture still.
    motion.insert(cell(2), clip(&[], 200), TilePhase::Together);
    assert_eq!(motion.picture(cell(2), Pos::new(1, 2), 200), cell(2));
}

#[test]
fn together_every_tile_shows_the_frame_of_the_clock() {
    let mut motion = TileMotion::new();
    motion.insert(cell(0), clip(&[0, 1], 200), TilePhase::Together);
    for at in [Pos::new(0, 0), Pos::new(7, -3), Pos::new(-40, 12)] {
        let shown: Vec<ImageRect> = [0, 199, 200, 399, 400]
            .map(|t| motion.picture(cell(0), at, t))
            .to_vec();
        assert_eq!(shown, [cell(0), cell(0), cell(1), cell(1), cell(0)]);
    }
    // A later insert for the same picture wins.
    motion.insert(cell(0), clip(&[3], 50), TilePhase::Together);
    assert_eq!(motion.picture(cell(0), Pos::new(0, 0), 0), cell(3));
}

#[test]
fn by_tile_each_tile_starts_its_clip_at_its_own_offset() {
    let mut motion = TileMotion::new();
    let waves = clip(&[0, 1, 2, 3], 100);
    motion.insert(cell(0), waves.clone(), TilePhase::ByTile);
    // The offsets are pinned: the positions' hashes modulo the 400 ms
    // cycle, the same on every run.
    let offsets: Vec<u64> = [Pos::new(0, 0), Pos::new(1, 0), Pos::new(0, 1)]
        .map(|at| offset(&waves, at))
        .to_vec();
    assert_eq!(offsets, OFFSETS);
    let shown: Vec<ImageRect> = [Pos::new(0, 0), Pos::new(1, 0), Pos::new(0, 1)]
        .map(|at| motion.picture(cell(0), at, 0))
        .to_vec();
    assert_eq!(
        shown,
        OFFSETS.map(|t| frame_at(&waves, t).copied().unwrap())
    );
    assert!(shown.iter().any(|&r| r != shown[0]), "{shown:?}");
    // A clip of 0 ms: no offset.
    let still = clip(&[1, 2], 0);
    assert_eq!(offset(&still, Pos::new(1, 0)), 0);
    // A clock at its end saturates, and still shows a frame.
    let end = motion.picture(cell(0), Pos::new(1, 0), u64::MAX);
    assert!((0..4).map(cell).any(|r| r == end));
}

/// The offsets into a 400 ms cycle of the tiles (0, 0), (1, 0) and (0, 1).
const OFFSETS: [u64; 3] = [46, 315, 353];

/// `set` at `anim/water.ron` beside a 64 × 32 `anim/water.png`, read by the
/// standard formats.
fn read_set(set: &'static str) -> AnimationSet {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(64_u32.to_be_bytes());
    png.extend(32_u32.to_be_bytes());
    png.extend([8, 6, 0, 0, 0]);
    let png: &'static [u8] = Box::leak(png.into_boxed_slice());
    let files: &'static [(&'static str, &'static [u8])] = Box::leak(Box::new([
        ("anim/water.png", png),
        ("anim/water.ron", set.as_bytes()),
    ]));
    let bundle = Bundle::new(vec![Layer::table("base", files)]);
    Formats::standard()
        .load::<AnimationSet>(&bundle, "anim/water")
        .unwrap_or_else(|e| panic!("{e:?}"))
}

const WATER: &str = r#"(
    image: "water.png",
    clips: {
        "waves": (frames: [
            (show: (x: 0, y: 0, w: 16, h: 16), ms: 250),
            (show: (x: 16, y: 0, w: 16, h: 16), ms: 250),
        ]),
        "torch": (frames: [
            (show: (x: 32, y: 0, w: 16, h: 16), ms: 100),
            (show: (x: 48, y: 0, w: 16, h: 16), ms: 100),
        ], direction: PingPong),
    },
)"#;

#[test]
fn a_set_moves_each_clips_first_frame() {
    let set = read_set(WATER);
    let images = table("anim/water.png");
    let water = id(&images, "anim/water.png");
    let motion = TileMotion::from_set(&set, "anim", water, TilePhase::Together)
        .unwrap_or_else(|e| panic!("{e}"));
    let at = Pos::new(2, 2);
    assert_eq!(motion.picture(cell(0), at, 250), cell(1));
    assert_eq!(motion.picture(cell(2), at, 100), cell(3));
    // The second frames are no clip's first: still.
    assert_eq!(motion.picture(cell(1), at, 250), cell(1));
    let mut by_hand = TileMotion::new();
    for c in set.clips.values() {
        by_hand.insert(c.frames[0].show, c.clone(), TilePhase::Together);
    }
    assert_eq!(motion, by_hand);
}

#[test]
fn a_set_of_another_picture_an_empty_clip_or_two_clips_on_one_frame_is_refused() {
    let set = read_set(WATER);
    // Another picture: the tiles are in `tiles.png`.
    let images = table("tiles.png");
    let tiles = id(&images, "tiles.png");
    let err = TileMotion::from_set(&set, "anim", tiles, TilePhase::Together).unwrap_err();
    assert_eq!(
        err,
        "the set's picture is \"anim/water.png\", not the tiles' \"tiles.png\""
    );
    // The same picture named from the wrong folder.
    let images = table("anim/water.png");
    let water = id(&images, "anim/water.png");
    assert!(TileMotion::from_set(&set, "", water, TilePhase::Together).is_err());
    // A clip with no frame, and two clips on one frame, built in code.
    let mut clips = set.clips.clone();
    clips.insert("calm".to_owned(), clip(&[], 100));
    clips.insert(
        "ripples".to_owned(),
        clip(&[0, 2], 100).with_direction(Direction::Reverse),
    );
    let bad = AnimationSet::new("water.png", clips);
    let err = TileMotion::from_set(&bad, "anim", water, TilePhase::ByTile).unwrap_err();
    assert_eq!(
        err.lines().collect::<Vec<_>>(),
        [
            "clip \"calm\": no frame",
            "clips \"ripples\" and \"waves\" start on the same frame (16 × 16 pixels at 0, 0): \
             which moves it?",
        ]
    );
}

proptest! {
    /// For any tile, clock and phase, the picture is the same twice, and
    /// is one of the clip's frames, or the still picture when it has no
    /// clip.
    #[test]
    fn a_picture_is_the_same_twice_and_one_of_the_clips_frames(
        x in any::<i32>(),
        y in any::<i32>(),
        clock in any::<u64>(),
        cells in prop::collection::vec(0u32..8, 1..6),
        ms in 0u32..500,
        by_tile in any::<bool>(),
        still in 0u32..10,
    ) {
        let phase = if by_tile { TilePhase::ByTile } else { TilePhase::Together };
        let mut motion = TileMotion::new();
        motion.insert(cell(cells[0]), clip(&cells, ms), phase);
        let at = Pos::new(x, y);
        let shown = motion.picture(cell(still), at, clock);
        prop_assert_eq!(shown, motion.picture(cell(still), at, clock));
        if still == cells[0] {
            prop_assert!(cells.iter().any(|&i| cell(i) == shown), "{:?}", shown);
        } else {
            prop_assert_eq!(shown, cell(still));
        }
    }
}
