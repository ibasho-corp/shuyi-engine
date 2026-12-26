//! Pictures of the arena as `cargo shuyi frame-png` paints them, with the
//! game's font and tile, checked as snapshots: a round's start, and the
//! end of a round over the arena. Review a change with `cargo insta
//! review`; the `.png` beside each `.snap` is the picture. And the look's
//! own rules: every cell a picture of 6 × 6 pixels painted solid, the
//! seats' colours told apart.

use shuyi::prelude::UiAction;
use shuyi::prelude::test::Harness;
use shuyi::ui::frame::glyph_buffer::Paint;
use shuyi_cli::prelude::{BasicTools, encode_png};
use trails::screens::{ARENA_PX, SEAT_COLORS, TILE_PX};
use trails::{Data, Own};

use crate::{at_title, playthrough};

/// The frame `h` shows, as a PNG.
fn png(h: &Harness<Data>) -> Vec<u8> {
    let image = BasicTools::<UiAction, Own>::picture(h, 1).unwrap_or_else(|e| panic!("{e}"));
    encode_png(image.width, image.height, &image.rgba).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_start_of_a_round() {
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    h.wait(1.0);
    insta::assert_binary_snapshot!("start.png", png(&h));
}

#[test]
fn the_end_of_a_round() {
    let (h, _) = playthrough();
    insta::assert_binary_snapshot!("round_over.png", png(&h));
}

#[test]
fn each_cell_is_a_picture_of_6_pixels_cut_from_the_tile_and_painted_solid() {
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    let tile = h.ctx().game.images.id(trails::TILE);
    assert!(tile.is_some(), "no tile picture");
    let sprites = h.game().buffer().sprites();
    // The walls round the arena, the eight heads and the line's eight.
    let walls = 2 * 64 + 2 * 34;
    assert_eq!(sprites.len(), walls + 8 + 8);
    for sprite in &sprites {
        assert_eq!(Some(sprite.image), tile);
        assert_eq!((sprite.dest.w, sprite.dest.h), (TILE_PX, TILE_PX));
        assert!(
            matches!(sprite.paint, Paint::Solid(_)),
            "{:?}",
            sprite.paint
        );
    }
    // The arena's top left wall is in the arena's corner.
    let corner = sprites.iter().filter(|s| s.dest.y >= ARENA_PX.y);
    let first = corner.min_by_key(|s| (s.dest.y, s.dest.x));
    assert_eq!(
        first.map(|s| (s.dest.x, s.dest.y)),
        Some((ARENA_PX.x, ARENA_PX.y))
    );
}

#[test]
fn the_seats_colours_are_told_apart_from_each_other_and_the_floor() {
    let h = at_title(1);
    let palette = &h.ctx().palette;
    let rgb = |name: &str| {
        palette
            .lookup(name)
            .unwrap_or_else(|| panic!("no colour {name}"))
    };
    let far = |a: &str, b: &str| {
        let (a, b) = (rgb(a), rgb(b));
        let d = |x: u8, y: u8| u32::from(x.abs_diff(y));
        d(a.r, b.r) + d(a.g, b.g) + d(a.b, b.b)
    };
    let mut names: Vec<&str> = SEAT_COLORS.iter().flat_map(|&(h, t)| [h, t]).collect();
    names.extend(["floor", "wall"]);
    for (i, a) in names.iter().enumerate() {
        for b in &names[i + 1..] {
            assert!(far(a, b) >= 48, "{a} and {b} are too alike");
        }
    }
    for &(head, trail) in &SEAT_COLORS {
        assert!(far(head, "floor") >= 150, "{head} on the floor");
        assert!(far(trail, "floor") >= 200, "{trail} on the floor");
    }
}
