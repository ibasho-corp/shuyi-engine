use shuyi::core::prelude::Dir;

use super::*;
use crate::rules::tests::{lay, place, round};

/// A room of 8 × 4 cells inside its walls, two riders.
const ROOM: &str = "\
##########
#........#
#0......1#
#........#
#........#
##########";

#[test]
fn the_scene_as_text_names_each_seat_by_its_letter_and_its_digit() {
    let mut round = round(ROOM);
    lay(&mut round, Pos::new(4, 3), Spot::Trail(1));
    place(&mut round, 1, Pos::new(5, 3), Dir::Left);
    let text = scene(&round).to_text();
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows[0], "##########");
    assert_eq!(rows[2], "#A.......#");
    assert_eq!(rows[3], "#...1B...#");
}

#[test]
fn an_arena_smaller_than_the_screen_is_centred_in_it() {
    // 10 × 6 cells: 60 × 36 pixels, centred in the 384 × 216 of the arena.
    let left = ARENA_PX.x + (384 - 60) / 2;
    let top = ARENA_PX.y + (216 - 36) / 2;
    assert_eq!(
        cell_px((10, 6), Pos::new(0, 0)),
        PxRect::new(left, top, 6, 6)
    );
    assert_eq!(
        cell_px((10, 6), Pos::new(3, 2)),
        PxRect::new(left + 18, top + 12, 6, 6)
    );
    // The whole screen's arena starts at its corner.
    assert_eq!(
        cell_px((64, 36), Pos::new(0, 0)),
        PxRect::new(ARENA_PX.x, ARENA_PX.y, 6, 6)
    );
}

#[test]
fn the_end_of_a_round_names_a_players_win_a_bots_seat_or_nobody() {
    assert_eq!(won(Some(0), 1), Won::You);
    assert_eq!(won(Some(1), 1), Won::Seat(1));
    assert_eq!(won(Some(7), 1), Won::Seat(7));
    assert_eq!(won(Some(1), 2), Won::You);
    assert_eq!(won(Some(0), 0), Won::Seat(0));
    assert_eq!(won(None, 1), Won::Nobody);
}

#[test]
fn each_seat_has_its_own_colours_and_they_go_round_past_seat_7() {
    for (seat, &colors) in SEAT_COLORS.iter().enumerate() {
        assert_eq!(colors_of(seat), colors);
    }
    assert_eq!(colors_of(9), SEAT_COLORS[1]);
}
