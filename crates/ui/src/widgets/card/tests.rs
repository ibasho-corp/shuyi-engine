//! The card: its view's states, what presses it, and its glyph look
//! (ticket 4130).

use shuyi_assets::keymap::UiAction;
use shuyi_assets::keymap::sample::Action;

use super::*;
use crate::audio::AudioConfig;
use crate::frame::EngineColor;
use crate::frame::color::tests::engine_palette;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::input::pointer::ActionBits;
use crate::toy;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
use crate::widgets::look::WidgetLook;

fn click(hit: Hit) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    (p.over, p.clicked, p.released) = (Some(hit), Some(hit), true);
    p
}

#[test]
fn its_hit_is_the_rectangle_the_screen_lays_out() {
    let card = Card::new(()).keyed(WidgetKey(9));
    let rect = Rect::new(3, 4, 50, 60);
    assert_eq!(card.hit(rect), Hit::new(rect, WidgetKey(9), 0));
    assert_eq!(card.widget(), WidgetKey(9));
    assert_eq!(Card::<()>::ACTIONS, &[UiAction::Confirm]);
}

#[test]
fn a_click_presses_it_once_with_what_was_held() {
    let mut card = Card::new('a');
    let hit = card.hit(Rect::new(0, 0, 8, 8));
    let mut p = click(hit);
    p.held = ActionBits::of(&[Action::Info]);
    let press = card.point(Some(&p)).unwrap();
    assert_eq!(press.value, 'a');
    assert!(press.held.contains(Action::Info));
    let still = PointerInput::at(1, 1);
    assert_eq!(card.point(Some(&still)), None);
    assert_eq!(CardView::default(), Card::new('a').view());
}

#[test]
fn the_focus_and_enabled_decide_a_confirm() {
    let mut audio = AudioQueue::<()>::new(AudioConfig {
        move_cue: "tick",
        select_cue: "ding",
        cancel_cue: "dong",
        denied_cue: "buzz",
        cursor_cue: "step",
    });
    let mut card = Card::new('a');
    assert_eq!(card.handle(Action::Confirm), None);
    card.set_focus(true);
    assert_eq!(card.handle(Action::Confirm), Some(Press::new('a')));
    assert!(
        card.handle_with_sound(Action::Confirm, &mut audio)
            .is_some()
    );
    card.set_enabled(false);
    assert!(card.view().disabled);
    assert_eq!(card.handle_with_sound(Action::Confirm, &mut audio), None);
    let hit = card.hit(Rect::new(0, 0, 8, 8));
    assert_eq!(card.point_with_sound(Some(&click(hit)), &mut audio), None);
    let cues: Vec<_> = (audio.take().iter())
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect();
    assert_eq!(cues, ["ding", "buzz", "buzz"]);
    assert!(!Card::new(()).with_enabled(true).view().disabled);
}

#[test]
fn it_keeps_the_widget_contract() {
    let mut ctx = toy::ctx();
    let mut card = Card::new(()).keyed(WidgetKey(1)).with_focus(true);
    let w: &mut dyn Widget<toy::Toy> = &mut card;
    assert_eq!((w.kind(), w.key()), ("card", WidgetKey(1)));
    assert_eq!(w.measure(&ctx, Size { w: 9, h: 9 }), Size { w: 2, h: 2 });
    let confirm = WidgetInput::new(Some(Action::Confirm), None);
    let chosen = Handled::Event(WidgetEvent::Chosen(0));
    assert_eq!(w.handle(&mut ctx, &confirm), chosen);
}

/// A card in each state, side by side: plain, hovered, focused, held,
/// disabled, disabled with the focus.
fn states(look: &WidgetLook) -> String {
    let mut ctx = toy::ctx();
    ctx.palette = engine_palette();
    let mut views = [CardView::new(); 6];
    views[1].hover = true;
    views[2].focused = true;
    views[3].pressed = true;
    views[4].disabled = true;
    (views[5].disabled, views[5].focused) = (true, true);
    let color = |e| ctx.palette.engine(e);
    let blank = Cell::new(
        ' ',
        color(EngineColor::Text),
        color(EngineColor::Background),
    );
    let mut buf = GlyphBuffer::new(24, 3, blank);
    for (x, view) in (0..).step_by(4).zip(&views) {
        glyph::paint_in(&ctx, view, &mut buf, Rect::new(x, 0, 4, 3), look);
    }
    assert_eq!(buf.hits().len(), 6);
    buf.to_snapshot(&ctx.palette)
}

#[test]
fn a_card_in_each_state_snapshot() {
    insta::assert_snapshot!(states(&WidgetLook::GLYPH));
}

#[test]
fn a_card_in_each_state_on_a_black_and_white_screen_snapshot() {
    insta::assert_snapshot!(states(&WidgetLook::ONE_BIT));
}

#[test]
fn the_contract_paints_its_box_in_the_rectangle() {
    let ctx = toy::ctx();
    let blank = Cell::new(
        ' ',
        ctx.palette.engine(EngineColor::Text),
        ctx.palette.engine(EngineColor::Background),
    );
    let mut buf = GlyphBuffer::new(6, 4, blank);
    Widget::paint(
        &Card::new(()),
        &PaintCtx::new(&ctx, Rect::new(1, 1, 4, 3)),
        &mut buf,
    );
    assert_eq!(buf.hits().len(), 1);
}
