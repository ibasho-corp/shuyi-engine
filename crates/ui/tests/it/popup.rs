//! A pop-up menu through the Harness (ticket 4133): a right click on an
//! entry, bound to an action, opens it beside the entry; a key on the
//! focused entry opens the same menu; a row's click, Cancel and a click
//! outside close it; the click outside never reaches the screen below.

use std::cell::RefCell;
use std::rc::Rc;

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::{Hit, WidgetKey};
use shuyi_ui::input::{Chord, FrameInput};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::popup::glyph;
use shuyi_ui::widgets::{MenuItem, PopupMenu};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

/// An entry at the top left and one in the bottom right corner of the
/// toy's 320 by 320 pixel frame.
const ENTRIES: [Rect; 2] = [Rect::new(8, 16, 64, 16), Rect::new(248, 288, 64, 16)];

/// What the screen saw, in order.
type Log = Rc<RefCell<Vec<String>>>;

/// Two entries, a pop-up of two rows on `Info` beside the entry the
/// pointer is over (or the focused one, by a key), a log of its answers
/// and of the clicks the screen itself got.
struct Entries {
    popup: PopupMenu<&'static str>,
    focus: usize,
    log: Log,
}

impl Screen<Toy> for Entries {
    fn name(&self) -> &'static str {
        "entries"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if self.popup.is_open() {
            let mut answer = self.popup.point(input.pointer());
            for &action in &input.actions {
                answer = answer.or(self.popup.handle(action));
            }
            if let Some(answer) = answer {
                self.log.borrow_mut().push(format!("{answer:?}"));
            }
            return Transition::None;
        }
        let over = input.pointer().and_then(|p| p.over);
        if let Some(hit) = input.pointer().and_then(|p| p.clicked) {
            self.log.borrow_mut().push(format!("click {}", hit.item));
        }
        if input.actions.contains(&Action::Info) {
            match over.filter(|h| h.item().is_some()) {
                Some(hit) => self.popup.open_at_hit(&hit),
                None => self.popup.open_at(ENTRIES[self.focus]),
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        buf.hit(buf.pixel_bounds(), WidgetKey(0), Hit::AREA);
        for (i, rect) in (0..).zip(ENTRIES) {
            buf.hit(rect, WidgetKey(0), i);
        }
        if let Some(view) = self.popup.view() {
            glyph::paint(ctx, &view, buf);
        }
    }
}

fn entries() -> (Harness<Toy>, Log) {
    let log = Log::default();
    let popup = PopupMenu::new(vec![
        MenuItem::new("Use").with_value("use"),
        MenuItem::new("Drop").with_value("drop"),
    ])
    .keyed(WidgetKey(5));
    let screen = Entries {
        popup,
        focus: 1,
        log: Rc::clone(&log),
    };
    let mut h = Harness::new(Game::new(
        toy::ctx(),
        Box::new(screen),
        GameHooks::default(),
    ));
    // `Info` is the right button and the `i` key.
    let ctx = h.ctx_mut();
    let Some(layout) = ctx.layout() else {
        panic!("no layout is chosen");
    };
    let mut bindings = ctx.layout_bindings(layout);
    for (slot, chord) in [(2, "MouseRight"), (0, "i")] {
        let chord = Chord::parse(chord).unwrap_or_else(|e| panic!("{e}"));
        if let Err(e) = bindings.bind(Action::Info, slot, chord) {
            panic!("binding {chord}: {e:?}");
        }
    }
    if let Err(e) = ctx.set_layout_bindings(layout, bindings) {
        panic!("saving key bindings: {e}");
    }
    (h, log)
}

/// The pop-up's box on the frame shown: the hit area of its whole box.
fn menu_box(h: &Harness<Toy>) -> Rect {
    let hits = h.game().buffer().hits();
    let found = hits
        .iter()
        .rev()
        .find(|hit| hit.widget == WidgetKey(5) && hit.item == Hit::AREA);
    let Some(hit) = found else {
        panic!("no pop-up is open: {hits:?}");
    };
    hit.rect
}

/// The centre of row `item` of the pop-up on the frame shown.
fn row(h: &Harness<Toy>, item: u32) -> (i32, i32) {
    let hit = (h.game().buffer().hits().iter())
        .rev()
        .find(|hit| hit.widget == WidgetKey(5) && hit.item == item)
        .unwrap_or_else(|| panic!("no row {item}"));
    (hit.rect.x + hit.rect.w / 2, hit.rect.y + hit.rect.h / 2)
}

fn is_open(h: &Harness<Toy>) -> bool {
    (h.game().buffer().hits().iter()).any(|hit| hit.widget == WidgetKey(5))
}

#[test]
fn a_right_click_on_an_entry_opens_it_beside_the_entry_and_a_row_chooses() {
    let (mut h, log) = entries();
    h.right_click(20, 20);
    let open = menu_box(&h);
    assert_eq!(open.x, ENTRIES[0].x + ENTRIES[0].w, "right of the entry");
    assert_eq!(open.y, ENTRIES[0].y + ENTRIES[0].h, "below it");
    let (x, y) = row(&h, 1);
    h.click(x, y);
    assert_eq!(*log.borrow(), ["Chosen(\"drop\")"]);
    assert!(!is_open(&h), "a choice closes it");
}

#[test]
fn at_the_frames_corner_it_opens_to_the_left_and_above() {
    let (mut h, _) = entries();
    h.right_click(300, 296);
    let open = menu_box(&h);
    assert_eq!(open.x + open.w, ENTRIES[1].x, "left");
    assert_eq!(open.y + open.h, ENTRIES[1].y, "above");
}

#[test]
fn a_click_outside_closes_it_and_never_reaches_the_screen_below() {
    let (mut h, log) = entries();
    h.right_click(20, 20);
    // The pointer is over the frame's backdrop of the screen, which has
    // its own hit there (item AREA): the click closes the pop-up and the
    // screen sees none.
    h.click(200, 100);
    assert_eq!(*log.borrow(), ["Closed"]);
    assert!(!is_open(&h));
    // Closed, the same click is the screen's.
    h.click(200, 100);
    assert_eq!(log.borrow().len(), 2);
    assert!(log.borrow()[1].starts_with("click"), "{:?}", log.borrow());
}

#[test]
fn the_key_opens_the_same_menu_on_the_focused_entry_and_cancel_closes_it() {
    let (mut h, log) = entries();
    h.keys("i");
    let open = menu_box(&h);
    // The focused entry is the second, in the corner.
    assert_eq!(open.y + open.h, ENTRIES[1].y);
    h.keys("Down f");
    assert_eq!(*log.borrow(), ["Chosen(\"drop\")"]);
    h.keys("i");
    assert!(is_open(&h));
    h.keys("Escape");
    assert_eq!(log.borrow().last().map(String::as_str), Some("Closed"));
    assert!(!is_open(&h));
}
