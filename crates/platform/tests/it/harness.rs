//! A game's own wrapper of the `Harness`: the scripts chain on it, and the
//! frame's readers answer for it.

use shuyi_assets::font::FontAtlasDef;
use shuyi_platform::harness::{Harness, Scripts};
use shuyi_ui::frame::{Item, PxRect, Rect, Sprite};
use shuyi_ui::toy::{self, Toy};

struct Wrapper(Harness<Toy>);

impl Scripts for Wrapper {
    type Game = Toy;
    fn harness(&mut self) -> &mut Harness<Toy> {
        &mut self.0
    }
}

impl Wrapper {
    fn own_method(&mut self) -> Vec<&'static str> {
        self.0.screens()
    }
}

#[test]
fn the_scripts_chain_on_the_wrapper() {
    let mut w = Wrapper(Harness::new(toy::game()));
    assert_eq!(w.keys("f").own_method(), ["home", "menu"]);
    assert_eq!(w.keys("Escape").own_method(), ["home"]);
    let row = w.0.rows().iter().position(|row| !row.trim().is_empty());
    let text =
        w.0.row(i32::try_from(row.expect("the frame has text")).unwrap());
    let word = text.split_whitespace().next().unwrap().to_owned();
    assert_ne!(w.click_text(&word).own_method(), Vec::<&str>::new());
}

#[test]
fn every_script_runs_on_the_wrapper() {
    let mut w = Wrapper(Harness::new(toy::game()));
    let frames = w.0.frame_count();
    w.wait(0.1)
        .steps(1)
        .frame(&[], 1.0 / 60.0)
        .type_text("a")
        .hold("f", 0.1)
        .point(1, 1)
        .click(1, 1)
        .right_click(1, 1)
        .click_holding(1, 1, "Shift")
        .wheel(1)
        .wheel_x(1)
        .double_click(1, 1)
        .hold_at(1, 1, 0.1)
        .leave_pointer()
        .music_load_delay(0.1)
        .voice_length(0.1)
        .set_voice_manifest(None)
        .without_music()
        .watch_files(true)
        .show_debug("")
        .clear_audio();
    assert!(w.0.frame_count() > frames);
}

#[test]
fn the_harness_reads_its_frame() {
    let h = Harness::new(toy::game());
    let rows = h.rows();
    let (y, row) = rows
        .iter()
        .enumerate()
        .find(|(_, row)| !row.trim().is_empty())
        .expect("the frame has text");
    let y = i32::try_from(y).unwrap();
    assert_eq!(&h.row(y), row);
    assert!(h.shows(row.trim()));
    assert_eq!(h.text_at(0, y, 4), row.chars().take(4).collect::<String>());
    let all: PxRect = h.game().buffer().pixel_bounds();
    assert!(!h.nothing_drawn_in(all));
    assert_eq!(h.items_in(all).len(), h.game().buffer().items().len());
    assert_eq!(h.items_at(-1, -1), Vec::<&Item>::new());
    assert_eq!(h.sprites_of("images/none.png"), Vec::<&Sprite>::new());
    assert!(h.nothing_drawn_in(Rect::new(-8, -8, 4, 4)));
}

#[test]
fn a_font_that_lacks_one_drawn_glyph_is_told_which() {
    let h = Harness::new(toy::game());
    let drawn: std::collections::BTreeSet<char> = h
        .game()
        .buffer()
        .glyphs()
        .map(|(_, _, cell, _)| cell.glyph)
        .collect();
    let lacked = *drawn.iter().find(|c| c.is_alphabetic()).expect("a letter");
    let glyphs = drawn.iter().copied().filter(|&c| c != lacked).zip(0..);
    let font = FontAtlasDef::new(8, 16, glyphs.collect(), 16);
    assert_eq!(h.glyphs_missing(&font), [lacked]);
}
