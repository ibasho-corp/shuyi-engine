//! The button and the card through the Harness (ticket 4130): clicks,
//! a modifier-click, the keyboard alone, and a disabled one.

use std::cell::RefCell;
use std::rc::Rc;

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::WidgetKey;
use shuyi_ui::input::{Chord, FrameInput};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{Button, Card, Press, button, card};
use shuyi_ui::{Game, GameHooks, RawInputEvent, Screen, Transition};

/// What the screen heard, in order.
type Log = Rc<RefCell<Vec<String>>>;

/// A button, a disabled button and a card, the focus moved over them by
/// Down.
struct Shop {
    buy: Button<&'static str>,
    sold: Button<&'static str>,
    ore: Card<&'static str>,
    focus: usize,
    log: Log,
}

impl Shop {
    fn focus(&mut self, to: usize) {
        self.focus = to;
        self.buy.set_focus(to == 0);
        self.sold.set_focus(to == 1);
        self.ore.set_focus(to == 2);
    }

    fn told(&self, press: Option<Press<&'static str>>) {
        if let Some(press) = press {
            let shift = press.held.contains(Action::Info);
            let shift = if shift { " shifted" } else { "" };
            self.log
                .borrow_mut()
                .push(format!("{}{shift}", press.value));
        }
    }
}

impl Screen<Toy> for Shop {
    fn name(&self) -> &'static str {
        "shop"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let pointer = input.pointer();
        let presses = [
            self.buy.point_with_sound(pointer, &mut ctx.audio),
            self.sold.point_with_sound(pointer, &mut ctx.audio),
            self.ore.point_with_sound(pointer, &mut ctx.audio),
        ];
        for press in presses {
            self.told(press);
        }
        for &action in &input.actions {
            if action == Action::CursorDown {
                self.focus((self.focus + 1) % 3);
            }
            let presses = [
                self.buy.handle_with_sound(action, &mut ctx.audio),
                self.sold.handle_with_sound(action, &mut ctx.audio),
                self.ore.handle_with_sound(action, &mut ctx.audio),
            ];
            for press in presses {
                self.told(press);
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        button::glyph::paint(ctx, &self.buy.view(), buf, 1, 1);
        button::glyph::paint(ctx, &self.sold.view(), buf, 1, 3);
        card::glyph::paint(ctx, &self.ore.view(), buf, Rect::new(1, 5, 10, 4));
    }
}

/// The shop, the focus on its first button.
fn shop() -> (Harness<Toy>, Log) {
    let log = Log::default();
    let mut screen = Shop {
        buy: Button::new("Buy").with_value("buy").keyed(WidgetKey(1)),
        sold: Button::new("Sold")
            .with_value("sold")
            .with_enabled(false)
            .keyed(WidgetKey(2)),
        ore: Card::new("ore").keyed(WidgetKey(3)),
        focus: 0,
        log: Rc::clone(&log),
    };
    screen.focus(0);
    let game = Game::new(toy::ctx(), Box::new(screen), GameHooks::default());
    let mut h = Harness::new(game);
    h.frame(&[], 0.02);
    (h, log)
}

/// The middle of the hit area of the widget keyed `key`.
fn centre(h: &Harness<Toy>, key: u16) -> (i32, i32) {
    let hits = h.game().buffer().hits();
    let hit = hits.iter().find(|hit| hit.widget == WidgetKey(key));
    let r = hit.unwrap_or_else(|| panic!("no hit {key}: {hits:?}")).rect;
    (r.x + r.w / 2, r.y + r.h / 2)
}

#[test]
fn a_click_on_a_card_yields_its_value_once_and_one_outside_nothing() {
    let (mut h, log) = shop();
    let (x, y) = centre(&h, 3);
    h.click(x, y);
    h.frame(&[], 0.02);
    assert_eq!(*log.borrow(), ["ore"]);
    let frame = h.game().buffer().pixel_bounds();
    h.click(frame.w - 2, frame.h - 2);
    assert_eq!(*log.borrow(), ["ore"]);
}

#[test]
fn a_shift_click_on_a_card_is_reported_with_its_modifier() {
    let (mut h, log) = shop();
    let (x, y) = centre(&h, 3);
    let key = Chord::parse("e").unwrap_or_else(|e| panic!("{e}"));
    h.frame(&[RawInputEvent::Down(key)], 0.02);
    h.click(x, y);
    h.frame(&[RawInputEvent::Up(key.key)], 0.02);
    assert_eq!(*log.borrow(), ["ore shifted"]);
}

#[test]
fn a_disabled_button_yields_nothing() {
    let (mut h, log) = shop();
    let (x, y) = centre(&h, 2);
    h.click(x, y);
    h.keys("Down").keys("f");
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
}

#[test]
fn each_is_focused_and_pressed_by_the_keyboard_alone() {
    let (mut h, log) = shop();
    h.keys("f");
    h.keys("Down").keys("Down").keys("f");
    assert_eq!(*log.borrow(), ["buy", "ore"]);
}
