//! A game's own wrapper of the `Harness`: the scripts chain on it, and the
//! frame's readers answer for it.

use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::{ImageInfo, ImageTable};
use shuyi_core::Dir;
use shuyi_platform::harness::{Harness, Scripts};
use shuyi_ui::focus::{Focus, FocusMap, FocusNode};
use shuyi_ui::frame::color::Rgb;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::frame::{Item, Layer, PxRect, Rect, Sprite};
use shuyi_ui::input::ActionSet;
use shuyi_ui::layout::{Node, NodeKey, Style, layout};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::Size;
use shuyi_ui::{Game, GameHooks};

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

/// A screen that draws one picture, at the console pixel `(8, 8)`.
struct Coin;

impl Screen<Toy> for Coin {
    fn name(&self) -> &'static str {
        "coin"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let table = ImageTable::new([("coin.png", ImageInfo::new(8, 8))].into());
        let coin = table.id("coin.png").unwrap_or_else(|| panic!("no coin"));
        let src = Rect::new(0, 0, 8, 8);
        buf.add_sprite(Sprite::new(coin, src, Rect::new(8, 8, 8, 8), Layer::Over));
        buf.print_fg(0, 0, "coin", Rgb::new(255, 255, 255));
    }
}

#[test]
fn the_harness_finds_the_pictures_its_frame_draws() {
    let game = Game::new(toy::ctx(), Box::new(Coin), GameHooks::default());
    let mut h = Harness::new(game);
    h.wait(0.1);
    assert!(h.shows("coin"));
    assert!(!h.shows("gem"));
    assert_eq!(h.items_at(9, 9).len(), 1);
    assert_eq!(h.items_in(Rect::new(0, 0, 9, 9)).len(), 1);
    assert_eq!(h.sprites_of("coin.png").len(), 1);
    assert!(!h.nothing_drawn_in(Rect::new(9, 9, 1, 1)));
}

const AMOUNT: NodeKey = NodeKey(4);
const PRICE: NodeKey = NodeKey(5);
const SELL: NodeKey = NodeKey(6);

/// An amount, a price under it and a button under both, where the widgets
/// keep the directions `keeps` gives them.
struct Stall(Focus);

impl Stall {
    fn harness(keeps: impl Fn(NodeKey) -> &'static [Dir]) -> Harness<Toy> {
        let keys = [AMOUNT, PRICE, SELL];
        let row = |key| Node::leaf(Size { w: 8, h: 1 }).keyed(key);
        let tree = Node::new(Style::column(), keys.map(row).to_vec());
        let places = layout(&tree, Size { w: 20, h: 9 });
        let nodes = keys.map(|key| FocusNode::new(key).keeps(keeps(key)));
        let map = FocusMap::new(&places, nodes.to_vec()).unwrap_or_else(|e| panic!("{e}"));
        let screen = Box::new(Self(Focus::new(map)));
        Harness::new(Game::new(toy::ctx(), screen, GameHooks::default()))
    }
}

impl Screen<Toy> for Stall {
    fn name(&self) -> &'static str {
        "stall"
    }

    fn widget_focus(&self) -> Option<&Focus> {
        Some(&self.0)
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        for dir in input.actions.iter().filter_map(|a| a.ui()?.dir()) {
            self.0.pass(dir);
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

#[test]
fn a_test_reads_which_widget_has_the_focus() {
    let mut h = Stall::harness(|_| &[]);
    assert_eq!(h.widget_focus(), Some(AMOUNT));
    assert_eq!(h.keys("Down").widget_focus(), Some(PRICE));
    assert_eq!(h.keys("Down").widget_focus(), Some(SELL));
    assert_eq!(h.keys("Up").widget_focus(), Some(PRICE));
    let plain = Harness::new(toy::game());
    assert_eq!(plain.widget_focus(), None, "a screen with no `Focus`");
}

#[test]
fn a_test_is_told_the_widgets_the_keys_cannot_reach() {
    let open = Stall::harness(|_| &[]);
    assert_eq!(open.unreachable_widgets(), []);
    // The price takes Up and Down to change it, so nothing leads past it.
    let keeps = |key| match key {
        PRICE => &[Dir::Up, Dir::Down][..],
        _ => &[],
    };
    let mut stuck = Stall::harness(keeps);
    assert_eq!(stuck.unreachable_widgets(), [SELL]);
    stuck.keys("Down").keys("Down").keys("Down");
    assert_eq!(stuck.widget_focus(), Some(PRICE));
    let plain = Harness::new(toy::game());
    assert_eq!(plain.unreachable_widgets(), [], "a screen with no `Focus`");
}
