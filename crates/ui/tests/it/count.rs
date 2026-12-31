//! A how-many question answered by clicks alone, through the Harness: the
//! arrows and Done, Cancel, a click outside the box, and a held press.

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::input::FrameInput;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{Count, CountEvent};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

/// A screen with the question over it, keeping what it answered.
struct Asking {
    count: Count,
    answers: Vec<CountEvent>,
}

impl Screen<Toy> for Asking {
    fn name(&self) -> &'static str {
        "asking"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let event = self.count.point(input.pointer(), &mut ctx.audio);
        self.answers.extend(event);
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let view = self.count.view(ctx);
        let rect = shuyi_ui::widgets::count::glyph::rect(&view, buf);
        shuyi_ui::widgets::count::glyph::paint_in(ctx, &view, rect, buf);
    }
}

/// How many of 5, on the toy's target, which has a pointer.
fn asking() -> Harness<Toy> {
    let screen = Asking {
        count: Count::new("options.question.keep", 5),
        answers: Vec::new(),
    };
    let hooks = GameHooks::default();
    Harness::new(Game::new(toy::ctx(), Box::new(screen), hooks))
}

/// The number asked and the answers so far.
fn state(h: &Harness<Toy>) -> (usize, Vec<CountEvent>) {
    let screen = h
        .screen::<Asking>()
        .unwrap_or_else(|| panic!("the question is the top screen"));
    (screen.count.value(), screen.answers.clone())
}

#[test]
fn clicks_set_3_of_5_and_done_takes_it() {
    let mut h = asking();
    h.click_text("▲").click_text("▲").click_text("▲");
    h.click_text("▼").click_text("Done");
    assert_eq!(state(&h), (3, vec![CountEvent::Chosen(3)]));
}

#[test]
fn cancel_backs_out() {
    let mut h = asking();
    h.click_text("▲").click_text("Cancel");
    assert_eq!(state(&h), (2, vec![CountEvent::Cancelled]));
}

#[test]
fn a_click_outside_the_box_backs_out() {
    let mut h = asking();
    h.click(1, 1);
    assert_eq!(state(&h), (1, vec![CountEvent::Cancelled]));
}

/// The centre pixel of the up arrow.
fn up(h: &Harness<Toy>) -> (i32, i32) {
    let hit = h
        .game()
        .buffer()
        .hits()
        .iter()
        .find(|hit| hit.item == 0)
        .unwrap_or_else(|| panic!("no up arrow"));
    (hit.rect.x + hit.rect.w / 2, hit.rect.y + hit.rect.h / 2)
}

/// A press is held its time less the frame it goes down in, and repeats
/// after 300 ms, then every 55.
#[test]
fn a_short_press_steps_once_and_a_held_one_at_the_repeat() {
    let mut h = asking();
    let (x, y) = up(&h);
    h.hold_at(x, y, 0.2);
    assert_eq!(state(&h).0, 2);
    let mut h = asking();
    h.hold_at(x, y, 0.38);
    assert_eq!(state(&h).0, 4, "the press, the delay and one interval");
}
