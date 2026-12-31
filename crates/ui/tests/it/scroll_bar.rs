//! A long list of the screen's own beside a scroll bar, through the
//! Harness (ticket 4135): the bar's clicks, held presses, drags and wheel
//! move the list, and the list's keys and focus go on as without it.

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::{EngineColor, GlyphBuffer};
use shuyi_ui::input::FrameInput;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{ListCursor, ScrollBar, scroll_bar};
use shuyi_ui::{Game, GameHooks, RawInputEvent, Screen, Transition};

const ROWS: usize = 100;
const SHOWN: usize = 10;
/// The bar's column: a track of 8 cells between its arrows.
const COLUMN: Rect = Rect::new(20, 1, 1, 10);

struct Shop {
    list: ListCursor,
    bar: Option<ScrollBar>,
}

impl Screen<Toy> for Shop {
    fn name(&self) -> &'static str {
        "long_list"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        for &action in &input.actions {
            if matches!(action, Action::CursorDown | Action::CursorUp) {
                self.list
                    .step(action == Action::CursorDown, false, |_| true);
            }
        }
        self.list.window(SHOWN);
        if let Some(bar) = &mut self.bar {
            bar.set_rows(ROWS, SHOWN);
            bar.set_first(self.list.first_shown());
            if let Some(first) = bar.point(input.pointer()) {
                let by = i64::try_from(first).unwrap_or(0)
                    - i64::try_from(self.list.first_shown()).unwrap_or(0);
                let by = i32::try_from(by).unwrap_or(0);
                self.list.scroll_by(by, SHOWN, |_| true);
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let color = |role| ctx.palette.engine(role);
        let first = self.list.first_shown();
        for (y, row) in (COLUMN.y..).zip(first..first + SHOWN) {
            let text = format!("row {row}");
            buf.print(
                1,
                y,
                &text,
                color(EngineColor::Text),
                color(EngineColor::Panel),
            );
        }
        if let Some(bar) = &self.bar {
            let mut bar = bar.clone();
            bar.set_first(first);
            scroll_bar::glyph::paint(ctx, &bar.view(COLUMN.h), buf, COLUMN);
        }
    }
}

fn shop(bar: Option<ScrollBar>) -> Harness<Toy> {
    let screen = Shop {
        list: ListCursor::new(ROWS),
        bar,
    };
    let game = Game::new(toy::ctx(), Box::new(screen), GameHooks::default());
    let mut h = Harness::new(game);
    h.frame(&[], 0.02);
    h
}

fn with_bar() -> Harness<Toy> {
    shop(Some(ScrollBar::new(ROWS).with_shown(SHOWN)))
}

/// The list's focus and first row shown.
fn list(h: &Harness<Toy>) -> (usize, usize) {
    let screen = h
        .screen::<Shop>()
        .unwrap_or_else(|| panic!("not the list's screen"));
    (screen.list.focus(), screen.list.first_shown())
}

/// The middle pixel of the bar's row `row`, from its top.
fn at(h: &Harness<Toy>, row: i32) -> (i32, i32) {
    let (cw, ch) = h.game().buffer().spec().cell_px();
    (COLUMN.x * cw + cw / 2, (COLUMN.y + row) * ch + ch / 2)
}

fn click(h: &mut Harness<Toy>, row: i32) {
    let (x, y) = at(h, row);
    h.click(x, y);
}

/// Presses the bar's row `from`, moves to the row `to` and lets go.
fn drag(h: &mut Harness<Toy>, from: i32, to: i32) {
    let (x, y) = at(h, from);
    h.point(x, y);
    h.frame(&[RawInputEvent::PointerDown], 0.02);
    let (x, y) = at(h, to);
    h.point(x, y);
    h.frame(&[RawInputEvent::PointerUp], 0.02);
}

#[test]
fn the_down_arrow_steps_the_track_pages_and_the_thumb_drags_to_the_end() {
    let mut h = with_bar();
    click(&mut h, 9);
    assert_eq!(list(&h).1, 1);
    click(&mut h, 0);
    assert_eq!(list(&h).1, 0);
    click(&mut h, 8);
    assert_eq!(list(&h).1, 10);
    click(&mut h, 1);
    assert_eq!(list(&h).1, 0);
    drag(&mut h, 1, 8);
    assert_eq!(list(&h).1, 90);
    drag(&mut h, 8, -1);
    assert_eq!(list(&h).1, 0);
}

#[test]
fn a_press_held_on_an_arrow_steps_again_and_again() {
    let mut h = with_bar();
    let (x, y) = at(&h, 9);
    h.hold_at(x, y, 0.6);
    let first = list(&h).1;
    assert!((4..9).contains(&first), "{first}");
}

#[test]
fn a_press_held_on_the_track_stops_at_the_thumb_under_the_pointer() {
    let mut h = with_bar();
    let (x, y) = at(&h, 5);
    h.hold_at(x, y, 3.0);
    let thumb = h.screen::<Shop>().and_then(|s| s.bar.as_ref()).map(|bar| {
        let mut bar = bar.clone();
        bar.set_first(list(&h).1);
        bar.view(COLUMN.h).thumb
    });
    assert_eq!(thumb, Some(4));
}

#[test]
fn the_wheel_over_the_bar_scrolls_the_list() {
    let mut h = with_bar();
    let (x, y) = at(&h, 4);
    h.point(x, y);
    h.wheel(-3);
    assert_eq!(list(&h).1, 3);
}

#[test]
fn the_lists_keys_and_focus_are_the_same_beside_a_bar() {
    let keys = |h: &mut Harness<Toy>| {
        let mut seen = vec![];
        for key in ["Down"; 14].into_iter().chain(["Up"; 12]) {
            h.keys(key);
            seen.push(list(h));
        }
        seen
    };
    let alone = keys(&mut shop(None));
    let beside = keys(&mut with_bar());
    assert_eq!(alone, beside);
    assert_eq!(alone.last(), Some(&(2, 2)));
}
