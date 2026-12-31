//! The button: its view's states, what presses it, and its glyph look
//! (ticket 4130).

use shuyi_assets::image::{ImageRect, Picture};
use shuyi_assets::keymap::UiAction;
use shuyi_assets::keymap::sample::Action;

use super::*;
use crate::audio::AudioConfig;
use crate::frame::EngineColor;
use crate::frame::color::tests::engine_palette;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::Hit;
use crate::input::pointer::ActionBits;
use crate::toy::{self, ToyCtx};
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use crate::widgets::look::WidgetLook;

const CUES: AudioConfig = AudioConfig {
    move_cue: "tick",
    select_cue: "ding",
    cancel_cue: "dong",
    denied_cue: "buzz",
    cursor_cue: "step",
};

/// A hit of the button keyed 2.
fn mine() -> Hit {
    Hit::new(Rect::new(0, 0, 8, 16), WidgetKey(2), 0)
}

fn over(hit: Hit) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.over = Some(hit);
    p
}

fn press_on(hit: Hit) -> PointerInput {
    let mut p = over(hit);
    (p.pressed, p.down_at) = (true, Some((1, 1)));
    p
}

fn click(hit: Hit) -> PointerInput {
    let mut p = over(hit);
    (p.released, p.down_at, p.clicked) = (true, Some((1, 1)), Some(hit));
    p
}

fn button() -> Button<u8> {
    Button::new("Buy").with_value(7).keyed(WidgetKey(2))
}

fn cues(audio: &mut AudioQueue<()>) -> Vec<String> {
    (audio.take().iter())
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

#[test]
fn a_new_button_is_in_no_state() {
    let view = Button::new("Buy").view();
    assert_eq!(view, ButtonView::new(Label::Text("Buy".to_owned())));
    assert_eq!(
        Button::text_key("shop.buy").view().label,
        Label::key("shop.buy")
    );
    let named = Button::text_key("shop.buy").with_arg("n", 2).view().label;
    assert_eq!(named, Label::key("shop.buy").with_arg("n", 2));
}

#[test]
fn the_view_follows_the_pointer_and_the_focus() {
    let mut b = button();
    assert_eq!(b.widget(), WidgetKey(2));
    assert_eq!(b.point(Some(&over(mine()))), None);
    assert!(b.view().hover && !b.view().pressed);
    assert_eq!(b.point(Some(&press_on(mine()))), None);
    assert!(b.view().pressed);
    // Held and moved off: no longer shown pressed; back on: shown again.
    let mut off = PointerInput::at(99, 99);
    off.down_at = Some((1, 1));
    b.point(Some(&off));
    assert!(!b.view().hover && !b.view().pressed);
    let mut back = over(mine());
    back.down_at = Some((1, 1));
    b.point(Some(&back));
    assert!(b.view().pressed);
    assert_eq!(b.point(Some(&click(mine()))), Some(Press::new(7)));
    assert!(!b.view().pressed);
    b.point(None);
    assert!(!b.view().hover);
    b.set_focus(true);
    assert!(b.view().focused);
}

#[test]
fn a_press_that_began_elsewhere_is_not_shown_on_it() {
    let mut b = button();
    let mut dragged = over(mine());
    dragged.down_at = Some((90, 90));
    b.point(Some(&dragged));
    assert!(b.view().hover && !b.view().pressed);
}

#[test]
fn another_widgets_click_and_hover_are_not_its() {
    let mut b = button();
    let other = Hit::new(Rect::new(0, 0, 8, 16), WidgetKey(3), 0);
    assert_eq!(b.point(Some(&click(other))), None);
    assert!(!b.view().hover);
}

#[test]
fn a_click_carries_the_actions_held() {
    let mut p = click(mine());
    p.held = ActionBits::of(&[Action::Info]);
    let press = button().point(Some(&p)).unwrap();
    assert!(press.held.contains(Action::Info));
    assert!(!press.held.contains(Action::Cancel));
}

#[test]
fn only_confirm_with_the_focus_presses_it() {
    let mut b = button();
    assert_eq!(b.handle(Action::Confirm), None);
    b.set_focus(true);
    assert_eq!(b.handle(Action::Cancel), None);
    assert_eq!(b.handle(Action::Confirm), Some(Press::new(7)));
    assert_eq!(Button::<()>::ACTIONS, &[UiAction::Confirm]);
}

#[test]
fn a_disabled_button_is_denied() {
    let mut audio = AudioQueue::<()>::new(CUES);
    let mut b = button().with_enabled(false).with_focus(true);
    assert!(b.view().disabled);
    assert_eq!(b.handle_with_sound(Action::Confirm, &mut audio), None);
    assert_eq!(b.point_with_sound(Some(&click(mine())), &mut audio), None);
    assert_eq!(cues(&mut audio), ["buzz", "buzz"]);
    b.set_enabled(true);
    assert!(b.handle_with_sound(Action::Confirm, &mut audio).is_some());
    assert!(
        b.point_with_sound(Some(&click(mine())), &mut audio)
            .is_some()
    );
    assert_eq!(b.handle_with_sound(Action::Cancel, &mut audio), None);
    assert_eq!(cues(&mut audio), ["ding", "ding"]);
}

#[test]
fn it_keeps_the_widget_contract() {
    let mut ctx: ToyCtx = toy::ctx();
    let mut b = button().with_focus(true);
    let w: &mut dyn Widget<toy::Toy> = &mut b;
    assert_eq!((w.kind(), w.key()), ("button", WidgetKey(2)));
    assert_eq!(w.keeps(), []);
    let room = Size { w: 40, h: 40 };
    assert_eq!(w.measure(&ctx, room), Size { w: 7, h: 1 });
    let chosen = Handled::Event(WidgetEvent::Chosen(0));
    let confirm = WidgetInput::new(Some(Action::Confirm), None);
    assert_eq!(w.handle(&mut ctx, &confirm), chosen);
    let down = WidgetInput::new(Some(Action::CursorDown), None);
    assert_eq!(w.handle(&mut ctx, &down), Handled::Unused);
    let pointer = click(mine());
    let clicked = WidgetInput::new(None, Some(&pointer));
    assert_eq!(w.handle(&mut ctx, &clicked), chosen);
    // An action alone leaves the hover; no pointer and no action clears it.
    w.handle(&mut ctx, &down);
    assert!(b.view().hover);
    let w: &mut dyn Widget<toy::Toy> = &mut b;
    w.handle(&mut ctx, &WidgetInput::new(None, None));
    assert!(!b.view().hover);
    b.set_enabled(false);
    let w: &mut dyn Widget<toy::Toy> = &mut b;
    assert_eq!(w.handle(&mut ctx, &confirm), Handled::Used);
}

fn frame(ctx: &ToyCtx, cols: u16, rows: u16) -> GlyphBuffer {
    let color = |e| ctx.palette.engine(e);
    let blank = Cell::new(
        ' ',
        color(EngineColor::Text),
        color(EngineColor::Background),
    );
    GlyphBuffer::new(cols, rows, blank)
}

/// One button in each state, a row each: plain, hovered, focused, held,
/// disabled, disabled with the focus.
fn states(look: &WidgetLook) -> String {
    let mut ctx = toy::ctx();
    ctx.palette = engine_palette();
    let plain = ButtonView::new("Buy".into());
    let mut views = vec![plain.clone(); 6];
    views[1].hover = true;
    views[2].focused = true;
    (views[3].pressed, views[3].hover) = (true, true);
    views[4].disabled = true;
    (views[5].disabled, views[5].focused) = (true, true);
    let mut buf = frame(&ctx, 9, 6);
    for (y, view) in (0..).zip(&views) {
        glyph::paint_in(&ctx, view, &mut buf, (1, y), look);
    }
    assert_eq!(buf.hits().len(), 6);
    buf.to_snapshot(&ctx.palette)
}

#[test]
fn a_button_in_each_state_snapshot() {
    insta::assert_snapshot!(states(&WidgetLook::GLYPH));
}

#[test]
fn a_button_in_each_state_on_a_black_and_white_screen_snapshot() {
    insta::assert_snapshot!(states(&WidgetLook::ONE_BIT));
}

/// A picture `w` pixels wide and `h` high of the toy's tiles.
fn part(ctx: &ToyCtx, w: u32, h: u32) -> Picture {
    let image = ctx.game.images.id(toy::grid::TILES).unwrap();
    let rect = ImageRect { x: 0, y: 0, w, h };
    Picture { image, rect }
}

fn picture(ctx: &ToyCtx, h: u32) -> Picture {
    part(ctx, 16, h)
}

/// Where `ch` is first in `buf`, as (column, row).
fn place(buf: &GlyphBuffer, ch: char) -> (i32, i32) {
    let (cols, rows) = (i32::from(buf.spec().cols), i32::from(buf.spec().rows));
    (0..rows)
        .flat_map(|y| (0..cols).map(move |x| (x, y)))
        .find(|&(x, y)| buf.get(x, y).is_some_and(|c| c.glyph == ch))
        .unwrap_or_else(|| panic!("no {ch}"))
}
#[test]
fn a_picture_makes_it_wider_and_as_tall_as_it_needs() {
    let ctx = toy::ctx();
    let b = button().with_picture(picture(&ctx, 17));
    // 16 by 17 pixels on cells of 8 by 16: 2 columns and 2 rows.
    assert_eq!(glyph::size(&ctx, &b.view()), (10, 2));
    let mut buf = frame(&ctx, 12, 4);
    let paint = PaintCtx::new(&ctx, Rect::new(1, 1, 10, 2));
    Widget::paint(&b, &paint, &mut buf);
    let sprites = buf.sprites();
    assert_eq!(sprites.len(), 1);
    // Centred in the two rows of 16 pixels.
    assert_eq!(sprites[0].dest, Rect::new(24, 23, 16, 17));
    assert_eq!(sprites[0].opacity, u8::MAX);
    let dim = button().with_picture(picture(&ctx, 16)).with_enabled(false);
    glyph::paint(&ctx, &dim.view(), &mut buf, 0, 0);
    assert!(buf.sprites().iter().any(|s| s.opacity < u8::MAX));
}

#[test]
fn the_label_is_on_the_middle_row_of_an_odd_or_even_height() {
    let ctx = toy::ctx();
    // 1 to 4 rows of 16 pixels, painted from row 5: the upper middle one.
    for (rows, label_row) in [(1, 5), (2, 5), (3, 6), (4, 6)] {
        let b = button().with_picture(picture(&ctx, rows * 16));
        let mut buf = frame(&ctx, 20, 12);
        glyph::paint(&ctx, &b.view(), &mut buf, 3, 5);
        assert_eq!(place(&buf, 'B'), (8, label_row), "{rows} rows");
        assert_eq!(place(&buf, '['), (3, label_row), "{rows} rows");
    }
}

#[test]
fn the_label_starts_a_cell_after_its_picture_however_wide() {
    let ctx = toy::ctx();
    // No picture, then 1, 2 and 4 cells of 8 pixels.
    let mut buf = frame(&ctx, 20, 2);
    glyph::paint(&ctx, &button().view(), &mut buf, 3, 0);
    assert_eq!(place(&buf, 'B'), (5, 0));
    for (width, column) in [(8, 7), (16, 8), (32, 10)] {
        let b = button().with_picture(part(&ctx, width, 16));
        let mut buf = frame(&ctx, 20, 2);
        glyph::paint(&ctx, &b.view(), &mut buf, 3, 0);
        assert_eq!(place(&buf, 'B'), (column, 0), "{width} pixels");
        assert_eq!(buf.sprites()[0].dest.x, 40, "{width} pixels");
    }
}

/// A focus-row hook that writes `+` in the frame's first cell for a row
/// that can be chosen and `-` for one that can't.
fn told(_: &ToyCtx, buf: &mut GlyphBuffer, row: &crate::frame::draw::FocusRow) {
    let mark = if row.enabled { "+" } else { "-" };
    let ink = crate::frame::Rgb::new(1, 2, 3);
    buf.print(0, 0, mark, ink, ink);
}

#[test]
fn the_game_hears_whether_the_focused_button_is_enabled() {
    let mut ctx = toy::ctx();
    ctx.game = core::mem::take(&mut ctx.game).with_focus_row(told);
    for (enabled, mark) in [(true, '+'), (false, '-')] {
        let b = button().with_focus(true).with_enabled(enabled);
        let mut buf = frame(&ctx, 12, 3);
        glyph::paint(&ctx, &b.view(), &mut buf, 1, 1);
        assert_eq!(buf.get(0, 0).map(|c| c.glyph), Some(mark));
    }
}

#[test]
fn a_pointer_with_no_press_held_lets_go_of_one_it_never_saw_released() {
    let mut b = button();
    b.point(Some(&press_on(mine())));
    assert!(b.view().pressed);
    // Neither a press nor a release, and nothing held.
    b.point(Some(&over(mine())));
    assert!(!b.view().pressed);
}
