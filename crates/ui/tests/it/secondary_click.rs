//! The right button as the pointer's secondary click, through the Harness
//! (ticket 2436): a screen that declares no action opens a pop-up menu on
//! the entry right-clicked, and a game that binds `Cancel` to `MouseRight`
//! still cancels.

use std::cell::RefCell;
use std::rc::Rc;

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::WidgetKey;
use shuyi_ui::input::{Chord, FrameInput, Key};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::popup::glyph;
use shuyi_ui::widgets::{MenuItem, PopupMenu};
use shuyi_ui::{Game, GameHooks, RawInputEvent, Screen, Transition};

/// Two entries, each a hit area of its own.
const ENTRIES: [Rect; 2] = [Rect::new(8, 16, 64, 16), Rect::new(8, 48, 64, 16)];

/// What the screen saw, in order.
type Log = Rc<RefCell<Vec<String>>>;

/// Two entries and a pop-up opened at the one right-clicked, declaring
/// `declares` alone.
struct Items {
    popup: PopupMenu<&'static str>,
    declares: Vec<Action>,
    log: Log,
}

impl Screen<Toy> for Items {
    fn name(&self) -> &'static str {
        "items"
    }

    fn actions(&self) -> Option<Vec<Action>> {
        Some(self.declares.clone())
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let mut log = self.log.borrow_mut();
        for action in &input.actions {
            log.push(format!("{action:?}"));
        }
        if self.popup.is_open() {
            if let Some(answer) = self.popup.point(input.pointer()) {
                log.push(format!("{answer:?}"));
            }
            return Transition::None;
        }
        let Some(pointer) = input.pointer() else {
            return Transition::None;
        };
        if let Some(hit) = pointer.clicked {
            log.push(format!("click {}", hit.item));
        }
        if let Some(hit) = pointer.secondary_clicked {
            log.push(format!("secondary {}", hit.item));
            self.popup.open_at_hit(&hit);
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        for (i, rect) in (0..).zip(ENTRIES) {
            buf.hit(rect, WidgetKey(0), i);
        }
        if let Some(view) = self.popup.view() {
            glyph::paint(ctx, &view, buf);
        }
    }
}

fn items(declares: Vec<Action>) -> (Harness<Toy>, Log) {
    let log = Log::default();
    let popup = PopupMenu::new(vec![MenuItem::new("Use").with_value("use")]).keyed(WidgetKey(5));
    let screen = Items {
        popup,
        declares,
        log: Rc::clone(&log),
    };
    let h = Harness::new(Game::new(
        toy::ctx(),
        Box::new(screen),
        GameHooks::default(),
    ));
    (h, log)
}

fn is_open(h: &Harness<Toy>) -> bool {
    (h.game().buffer().hits().iter()).any(|hit| hit.widget == WidgetKey(5))
}

#[test]
fn a_right_click_opens_the_menu_of_an_entry_in_a_screen_with_no_action() {
    let (mut h, log) = items(Vec::new());
    h.right_click(20, 56);
    assert_eq!(*log.borrow(), ["secondary 1"], "no primary click");
    assert!(is_open(&h));
}

#[test]
fn it_comes_on_the_release_and_only_over_the_entry_its_press_began_on() {
    let (mut h, log) = items(Vec::new());
    let right = Chord::plain(Key::MouseRight);
    let down = RawInputEvent::Down(right);
    let up = RawInputEvent::Up(right.key);
    h.point(20, 20).frame(&[down], 0.016);
    assert!(log.borrow().is_empty(), "nothing on the press");
    h.point(20, 56).frame(&[up], 0.016);
    h.frame(&[down], 0.016).leave_pointer().frame(&[up], 0.016);
    let middle = Chord::plain(Key::MouseMiddle);
    h.point(20, 20)
        .frame(&[RawInputEvent::Down(middle)], 0.016)
        .frame(&[RawInputEvent::Up(middle.key)], 0.016);
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    assert!(!is_open(&h));
}

#[test]
fn a_game_that_binds_cancel_to_the_right_button_still_cancels() {
    let (mut h, log) = items(vec![Action::Cancel]);
    let ctx = h.ctx_mut();
    let Some(layout) = ctx.layout() else {
        panic!("no layout is chosen");
    };
    let mut bindings = ctx.layout_bindings(layout);
    let right = Chord::plain(Key::MouseRight);
    if let Err(e) = bindings.bind(Action::Cancel, 2, right) {
        panic!("binding {right}: {e:?}");
    }
    if let Err(e) = ctx.set_layout_bindings(layout, bindings) {
        panic!("saving key bindings: {e}");
    }
    h.right_click(20, 20);
    // The action on the press, the pointer's click on the release.
    assert_eq!(*log.borrow(), ["Cancel", "secondary 0"]);
}
