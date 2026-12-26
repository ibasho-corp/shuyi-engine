//! Hello, Grid's stage played with the pointer (ticket 2418): the cursor
//! follows it over the map, a click does what Confirm does, and a turn or
//! a whole stage played with it sends the same commands as by keys, in
//! the glyph look and in the tile look.

use hello_grid::{Hello, MapLook};
use shuyi::core::prelude::Pos;
use shuyi::prelude::test::Harness;
use shuyi::ui::RawInputEvent;

use hello_grid::screens::End;

use crate::{click_tile, stage, title, to_the_goal, walk_by_pointer, walk_to};

/// The stage seeded `seed` in `look`, its scene seen.
fn on_stage(seed: u64, look: MapLook) -> Harness<Hello> {
    let mut h = title(seed);
    h.ctx_mut().preview_settings(|s| s.game.look = look);
    h.keys("Enter Backspace");
    assert_eq!(h.top_screen(), "stage");
    h
}

/// The centre pixel of `tile` on the stage `h` shows.
fn centre(h: &Harness<Hello>, tile: Pos) -> (i32, i32) {
    let px = stage(h).tile_px(h.ctx(), tile);
    let px = px.unwrap_or_else(|| panic!("{tile:?} isn't shown"));
    (px.x + px.w / 2, px.y + px.h / 2)
}

#[test]
fn a_turn_played_with_the_pointer_sends_what_the_keys_send() {
    for look in [MapLook::Glyphs, MapLook::Tiles] {
        let (mut keys, mut pointer) = (on_stage(7, look), on_stage(7, look));
        let to = to_the_goal(&stage(&keys).stage);
        walk_to(&mut keys, to);
        walk_by_pointer(&mut pointer, to);
        assert_eq!(stage(&pointer).commands, stage(&keys).commands, "{look:?}");
        assert_eq!(stage(&pointer).stage, stage(&keys).stage, "{look:?}");
        // Yours, then the foe's.
        assert_eq!(stage(&keys).commands.len(), 2, "{look:?}");
    }
}

/// Each turn by keys on one stage and with the pointer on another: the
/// same commands after each, and the same end.
#[test]
fn a_stage_played_out_with_the_pointer_sends_what_the_keys_send() {
    for look in [MapLook::Glyphs, MapLook::Tiles] {
        let (mut keys, mut pointer) = (on_stage(7, look), on_stage(7, look));
        for _ in 0..30 {
            if keys.top_screen() != "stage" {
                break;
            }
            let to = to_the_goal(&stage(&keys).stage);
            walk_to(&mut keys, to);
            walk_by_pointer(&mut pointer, to);
            assert_eq!(pointer.screens(), keys.screens(), "{look:?}");
            if keys.top_screen() == "stage" {
                assert_eq!(stage(&pointer).commands, stage(&keys).commands, "{look:?}");
            }
        }
        assert_eq!(keys.top_screen(), "end", "{look:?}");
        let outcome = |h: &Harness<Hello>| h.screen::<End>().map(|e| e.outcome);
        assert_eq!(outcome(&pointer), outcome(&keys), "{look:?}");
    }
}

#[test]
fn the_cursor_follows_the_pointer_and_a_still_pointer_never_takes_it_back() {
    let mut h = on_stage(7, MapLook::Glyphs);
    let hero = stage(&h).stage.hero();
    let tile = Pos::new(hero.x + 1, hero.y);
    let (x, y) = centre(&h, tile);
    h.clear_audio();
    h.point(x, y);
    assert_eq!(stage(&h).cursor.pos, tile);
    assert_eq!(h.sounds().len(), 1, "the cursor's tick: {:?}", h.sounds());
    // The keys move the cursor on, and the still pointer leaves it there.
    h.keys("Up");
    h.wait(0.2);
    assert_eq!(stage(&h).cursor.pos, Pos::new(tile.x, tile.y - 1));
    // Nothing is sent by moving: only Confirm's command reaches the rules.
    let sent = &stage(&h).commands;
    assert!(sent.is_empty(), "{sent:?}");
}

#[test]
fn a_press_on_one_tile_and_a_release_on_another_is_no_click() {
    let mut h = on_stage(7, MapLook::Glyphs);
    let hero = stage(&h).stage.hero();
    let (x, y) = centre(&h, hero);
    let (to_x, to_y) = centre(&h, Pos::new(hero.x + 1, hero.y));
    h.point(x, y);
    h.frame(&[RawInputEvent::PointerDown], 0.016);
    h.point(to_x, to_y);
    h.frame(&[RawInputEvent::PointerUp], 0.016);
    assert!(stage(&h).selected.is_none(), "nothing picked up");
    // A click on your piece picks it up, as Confirm does.
    click_tile(&mut h, hero);
    assert!(stage(&h).selected.is_some());
}

#[test]
fn while_a_walk_is_shown_the_pointer_does_nothing() {
    let mut h = on_stage(7, MapLook::Glyphs);
    let to = to_the_goal(&stage(&h).stage);
    let hero = stage(&h).stage.hero();
    click_tile(&mut h, hero);
    click_tile(&mut h, to);
    assert!(stage(&h).walk.is_some());
    let cursor = stage(&h).cursor.pos;
    let (x, y) = centre(&h, hero);
    h.point(x, y);
    assert_eq!(stage(&h).cursor.pos, cursor);
    assert_eq!(stage(&h).commands.len(), 1);
}
