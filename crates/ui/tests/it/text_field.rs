//! A text box takes the pointer, through the Harness (ticket 4136): a
//! click focuses it and places the caret, a drag selects, and a press
//! outside leaves it.

use std::cell::RefCell;
use std::rc::Rc;

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::{WidgetKey, grid_item};
use shuyi_ui::screens::profiles::{NAME_WIDGET, ProfilesScreen};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::NameBox;
use shuyi_ui::widgets::name_entry::{NameRules, glyph};
use shuyi_ui::widgets::text_field::FieldPress;
use shuyi_ui::{FrameInput, Game, GameHooks, Screen, Transition};

const BOX: WidgetKey = WidgetKey(1);
const CARD: WidgetKey = WidgetKey(2);
/// Where the name box is painted.
const AT: Rect = Rect::new(0, 0, 30, glyph::TYPING_HEIGHT);

/// What the screen holds, which the test reads.
struct State {
    name: NameBox,
    focused: bool,
    card_clicks: u32,
}

/// A search box and a card beside it, the keys the box's while it has the
/// focus.
struct Search(Rc<RefCell<State>>);

impl Screen<Toy> for Search {
    fn name(&self) -> &'static str {
        "search"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let state = &mut *self.0.borrow_mut();
        match state.name.point(input.pointer(), ctx) {
            Some(FieldPress::Inside) => state.focused = true,
            Some(FieldPress::Outside) => state.focused = false,
            _ => {}
        }
        let clicked = input.pointer().and_then(|p| p.clicked);
        if clicked.is_some_and(|hit| hit.widget == CARD) {
            state.card_clicks += 1;
        }
        if state.focused {
            state.name.handle(input, ctx);
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let view = self.0.borrow().name.view(ctx, "Search");
        glyph::paint_typing_in(ctx, buf, AT, &view);
        buf.hit_cells(Rect::new(0, 12, 6, 1), CARD, 0);
    }
}

/// The screen, its box holding `copper` and not focused.
fn search() -> (Harness<Toy>, Rc<RefCell<State>>) {
    let state = Rc::new(RefCell::new(State {
        name: NameBox::new("copper", NameRules::new(12)).keyed(BOX),
        focused: false,
        card_clicks: 0,
    }));
    let screen = Box::new(Search(Rc::clone(&state)));
    let game = Game::new(toy::ctx(), screen, GameHooks::default());
    (Harness::new(game), state)
}

/// The pixel in the middle of the cell of the character `at` of the box
/// keyed `widget`, its text shown from its start.
fn character(h: &Harness<Toy>, widget: WidgetKey, at: usize) -> (i32, i32) {
    let buffer = h.game().buffer();
    let item = grid_item(0, at);
    let found = buffer.hit_center(widget, item);
    found.unwrap_or_else(|| panic!("no character {at}: {:?}", buffer.hits()))
}

#[test]
fn a_click_focuses_the_box_and_typing_goes_in_where_it_was_clicked() {
    let (mut h, state) = search();
    h.type_text("z");
    assert_eq!(state.borrow().name.name(), "copper", "not focused");
    let (x, y) = character(&h, BOX, 2);
    h.click(x, y).type_text("x");
    assert!(state.borrow().focused);
    assert_eq!(state.borrow().name.name(), "coxpper");
}

#[test]
fn a_press_on_the_first_character_held_to_the_fourth_selects_four() {
    let (mut h, state) = search();
    let (from, to) = (character(&h, BOX, 0), character(&h, BOX, 3));
    h.point(from.0, from.1)
        .frame(&[shuyi_ui::RawInputEvent::PointerDown], 1.0 / 60.0)
        .point(to.0, to.1)
        .frame(&[shuyi_ui::RawInputEvent::PointerUp], 1.0 / 60.0);
    let view = state.borrow().name.view(h.ctx(), "Search");
    assert_eq!((view.selection, view.caret), (Some(0..4), 4));
}

#[test]
fn a_double_click_selects_the_word() {
    let (mut h, state) = search();
    let (x, y) = character(&h, BOX, 1);
    h.double_click(x, y).type_text("tin");
    assert_eq!(state.borrow().name.name(), "tin");
}

#[test]
fn a_click_outside_leaves_the_box_and_reaches_what_it_hits() {
    let (mut h, state) = search();
    let (x, y) = character(&h, BOX, 2);
    h.click(x, y);
    h.click_hit(CARD, 0).type_text("x");
    let state = state.borrow();
    assert!(!state.focused);
    assert_eq!(state.name.name(), "copper");
    assert_eq!(state.card_clicks, 1);
}

#[test]
fn the_profiles_screens_name_box_takes_the_pointer() {
    let mut ctx = toy::ctx();
    ctx.add_profile("copper")
        .unwrap_or_else(|e| panic!("{e:?}"));
    let screen = ProfilesScreen::new(&ctx);
    let mut h = Harness::new(Game::new(ctx, Box::new(screen), toy::hooks()));
    // The second profile's row, then its menu's Rename.
    h.keys("Down f").click_text("Rename");
    let (x, y) = character(&h, NAME_WIDGET, 2);
    h.click(x, y).type_text("x").keys("Enter");
    let names: Vec<_> = h.ctx().profiles().all().iter().map(|p| &p.name).collect();
    assert!(names.iter().any(|n| *n == "coxpper"), "{names:?}");
}
