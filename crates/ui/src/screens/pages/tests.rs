//! The host's rules, with pages that log what they are asked: the history,
//! each transition a page answers, the actions merged, the pointer in the
//! region, and that every method of [`Screen`] reaches the page.

use super::*;
use alloc::rc::Rc;

use crate::debug::gizmo::{Channel, Gizmo, GizmoRole};
use crate::frame::KeyCapStyle;
use crate::frame::color::Rgb;
use crate::frame::key_cap::KeyCaps;
use crate::platform_facts::ScreenColor;
use crate::toy::{Action, Toy, ToyCtx, ctx};
use shuyi_assets::font::CellWidths;
use shuyi_core::{Away, AwayCause};

type Log = Rc<RefCell<Vec<String>>>;

const MARKS: Channel = Channel::new("marks", "Marks");

/// Four pages' labels, all in the toy's text.
const LABELS: [&str; 4] = [
    "menu.title",
    "options.title",
    "key_bindings.title",
    "levels.title",
];

/// A page that logs each call as `<name> <method>`, declares `reads`, and
/// answers its updates and its uncovering from `answers` and `uncovers`.
struct Probe {
    name: &'static str,
    reads: Option<Vec<Action>>,
    log: Log,
    answers: Vec<Transition<Toy>>,
    uncovers: Vec<Transition<Toy>>,
    /// The input of its last update.
    seen: Rc<RefCell<Option<FrameInput<Action>>>>,
}

impl Probe {
    fn new(name: &'static str, log: &Log) -> Self {
        Self {
            name,
            reads: Some(vec![]),
            log: Rc::clone(log),
            answers: vec![],
            uncovers: vec![],
            seen: Rc::default(),
        }
    }

    fn note(&self, what: &str) {
        self.log.borrow_mut().push(format!("{} {what}", self.name));
    }
}

fn first(answers: &mut Vec<Transition<Toy>>) -> Transition<Toy> {
    if answers.is_empty() {
        Transition::None
    } else {
        answers.remove(0)
    }
}

impl Screen<Toy> for Probe {
    fn name(&self) -> &'static str {
        self.name
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.note("update");
        *self.seen.borrow_mut() = Some(input.clone());
        first(&mut self.answers)
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        self.note("draw");
        buf.hit_cells(Rect::new(1, 1, 2, 1), WidgetKey(0), 7);
    }

    fn debug_draw(&self, _: &ToyCtx, out: &mut Gizmos) {
        self.note("debug_draw");
        let rect = Rect::new(1, 2, out.frame().w, out.frame().h);
        out.push(MARKS, GizmoRole::Note, Gizmo::Rect { rect });
    }

    fn debug_readout(&self, _: &ToyCtx) -> Vec<String> {
        self.note("debug_readout");
        vec![self.name.to_owned()]
    }

    /// Ignored in a page: the host never asks.
    fn is_overlay(&self) -> bool {
        self.note("is_overlay");
        true
    }

    fn actions(&self) -> Option<Vec<Action>> {
        self.note("actions");
        self.reads.clone()
    }

    fn state_hash(&self) -> Option<StateHash> {
        self.note("state_hash");
        Some(StateHash(u64::from(self.name.as_bytes()[0])))
    }

    fn is_type(&self, screen: TypeId) -> bool {
        self.note("is_type");
        screen == TypeId::of::<Self>()
    }

    fn as_any(&self) -> Option<&dyn Any> {
        self.note("as_any");
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        self.note("as_any_mut");
        Some(self)
    }

    fn covered(&mut self, _: &mut ToyCtx) {
        self.note("covered");
    }

    fn stopping(&mut self, _: &mut ToyCtx) {
        self.note("stopping");
    }

    fn uncovered(&mut self, _: &mut ToyCtx, result: Option<ScreenResult>) -> Transition<Toy> {
        self.note(if result.is_some() {
            "uncovered with a result"
        } else {
            "uncovered"
        });
        first(&mut self.uncovers)
    }
}

/// The nav at the frame's left, the page from the cell (20, 2) on, 12 by 6
/// cells.
fn layout(_: ConsoleSpec) -> PageLayout {
    PageLayout::new((0, 2), Rect::new(20, 2, 12, 6))
}

/// The region of [`layout`], in the pixels of 8 by 16 cells.
const REGION: PxRect = Rect::new(160, 32, 96, 96);

fn host_of(pages: Vec<Probe>) -> PageHost<Toy> {
    let mut pages = LABELS.into_iter().zip(pages);
    let Some((label, page)) = pages.next() else {
        panic!("a host has a page");
    };
    let host = PageHost::new(layout, label, Box::new(page));
    pages.fold(host, |host, (label, page)| {
        host.with_page(label, Box::new(page))
    })
}

/// Pages `a`, `b` and `c`.
fn abc(log: &Log) -> PageHost<Toy> {
    host_of(["a", "b", "c"].map(|name| Probe::new(name, log)).into())
}

fn frame() -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    GlyphBuffer::new(40, 20, Cell::new('·', black, black))
}

fn keys(actions: &[Action]) -> FrameInput<Action> {
    FrameInput::new(actions.to_vec(), 0.5, actions.to_vec()).with_ticks(3)
}

/// Gives the host one frame for each of `actions`; the last one's answer.
fn press(host: &mut PageHost<Toy>, actions: &[Action]) -> Transition<Toy> {
    let mut ctx = ctx();
    let mut answer = Transition::None;
    for &action in actions {
        answer = host.update(&mut ctx, &keys(&[action]));
    }
    answer
}

/// Focuses page `to` in the nav, which has the focus, and enters it.
fn enter(host: &mut PageHost<Toy>, to: usize) {
    host.nav = host.nav.clone().focused(to);
    press(host, &[Action::Confirm]);
    assert_eq!((host.shown(), host.in_page()), (to, true));
}

fn is_none(answer: &Transition<Toy>) -> bool {
    matches!(answer, Transition::None)
}

#[test]
fn an_entry_chosen_shows_its_page_and_tells_both() {
    let log = Log::default();
    let mut host = abc(&log);
    assert_eq!((host.shown(), host.in_page()), (0, false));
    press(&mut host, &[Action::CursorDown]);
    assert_eq!((host.shown(), host.in_page()), (0, false), "only moved");
    log.borrow_mut().clear();
    press(&mut host, &[Action::Confirm]);
    assert_eq!((host.shown(), host.in_page()), (1, true));
    // A page shown for the first time isn't told it is shown again.
    assert_eq!(*log.borrow(), ["a covered", "b update"]);
    log.borrow_mut().clear();
    press(&mut host, &[Action::Cancel]);
    assert_eq!((host.shown(), host.in_page()), (0, false));
    let told = ["b actions", "b covered", "a uncovered", "a update"];
    assert_eq!(*log.borrow(), told);
}

#[test]
fn every_page_saves_as_the_game_stops() {
    let log = Log::default();
    let mut host = abc(&log);
    enter(&mut host, 1);
    log.borrow_mut().clear();
    host.stopping(&mut ctx());
    assert_eq!(*log.borrow(), ["a stopping", "b stopping", "c stopping"]);
}

#[test]
fn right_enters_a_page_as_confirm_does() {
    let log = Log::default();
    let mut host = abc(&log);
    press(&mut host, &[Action::CursorRight]);
    assert_eq!((host.shown(), host.in_page()), (0, true));
    assert!(host.history.is_empty(), "the same page is no change");
}

#[test]
fn back_goes_through_the_pages_shown_then_the_nav_then_out() {
    let log = Log::default();
    let mut host = abc(&log);
    enter(&mut host, 1);
    host.focus_nav();
    enter(&mut host, 2);
    host.focus_nav();
    enter(&mut host, 1);
    assert_eq!(host.history, [0, 1, 2]);
    for shown in [2, 1, 0] {
        assert!(is_none(&press(&mut host, &[Action::Cancel])));
        assert_eq!((host.shown(), host.in_page()), (shown, false));
        assert_eq!(host.nav.focus(), shown);
    }
    // Into the first page: Cancel gives the focus back, then leaves.
    press(&mut host, &[Action::Confirm]);
    assert!(host.in_page());
    assert!(is_none(&press(&mut host, &[Action::Cancel])));
    assert!(!host.in_page());
    let left = press(&mut host, &[Action::Cancel]);
    assert!(matches!(left, Transition::Pop), "{left:?}");
}

#[test]
fn the_history_keeps_the_last_pages_only() {
    let log = Log::default();
    let mut host = abc(&log);
    for i in 0..=HISTORY {
        host.focus_nav();
        enter(&mut host, 1 + i % 2);
    }
    assert_eq!(host.history.len(), HISTORY);
    // The first page, the oldest, is the one forgotten.
    assert_eq!(host.history.front(), Some(&1));
    host.focus_nav();
    host.history.truncate(HISTORY - 1);
    enter(&mut host, 0);
    assert_eq!(host.history.len(), HISTORY);
    assert_eq!(host.history.front(), Some(&1), "nothing more forgotten");
}

#[test]
fn a_page_that_declares_cancel_gets_it_and_its_pop_goes_back() {
    let log = Log::default();
    let mut b = Probe::new("b", &log);
    b.reads = Some(vec![Action::Cancel]);
    b.answers = vec![Transition::None, Transition::None, Transition::pop_with(4)];
    let seen = Rc::clone(&b.seen);
    let mut host = host_of(vec![Probe::new("a", &log), b]);
    enter(&mut host, 1);
    press(&mut host, &[Action::Cancel]);
    let got = seen.borrow().as_ref().map(|input| input.actions.clone());
    assert_eq!(got, Some(vec![Action::Cancel]));
    assert_eq!(host.shown(), 1, "the page kept it");
    log.borrow_mut().clear();
    assert!(is_none(&press(&mut host, &[Action::Cancel])));
    assert_eq!((host.shown(), host.in_page()), (0, false));
    // What it popped with is dropped.
    assert_eq!(log.borrow().last().map(String::as_str), Some("a uncovered"));
}

#[test]
fn a_page_that_declares_nothing_never_keeps_cancel() {
    let log = Log::default();
    let mut b = Probe::new("b", &log);
    b.reads = None;
    let mut host = host_of(vec![Probe::new("a", &log), b]);
    enter(&mut host, 1);
    press(&mut host, &[Action::Cancel]);
    assert_eq!(host.shown(), 0);
}

#[test]
fn a_replace_takes_the_pages_place_and_push_and_quit_go_on() {
    let log = Log::default();
    let mut a = Probe::new("a", &log);
    a.answers = vec![
        Transition::Push(Box::new(Probe::new("over", &log))),
        Transition::Quit,
        Transition::Replace(Box::new(Probe::new("new", &log))),
    ];
    let mut host = host_of(vec![a, Probe::new("b", &log)]);
    let mut c = ctx();
    let nothing = keys(&[]);
    let pushed = host.update(&mut c, &nothing);
    assert!(matches!(&pushed, Transition::Push(s) if s.name() == "over"));
    let quit = host.update(&mut c, &nothing);
    assert!(matches!(quit, Transition::Quit), "{quit:?}");
    log.borrow_mut().clear();
    assert!(is_none(&host.update(&mut c, &nothing)));
    assert_eq!((host.shown(), host.page().name()), (0, "new"));
    assert!(host.history.is_empty());
    // As on the stack, nobody is told.
    assert_eq!(*log.borrow(), ["a update"]);
}

#[test]
fn what_a_page_shown_again_answers_is_done_at_once() {
    let log = Log::default();
    let mut b = Probe::new("b", &log);
    // Shown again, it goes back further.
    b.uncovers = vec![Transition::Pop];
    let mut host = host_of(vec![Probe::new("a", &log), b, Probe::new("c", &log)]);
    enter(&mut host, 1);
    host.focus_nav();
    enter(&mut host, 2);
    press(&mut host, &[Action::Cancel]);
    assert_eq!(host.shown(), 0);
    // And a push goes to the stack, before the page is updated.
    let mut a = Probe::new("a", &log);
    a.uncovers = vec![Transition::Push(Box::new(Probe::new("over", &log)))];
    let mut host = host_of(vec![a, Probe::new("b", &log)]);
    enter(&mut host, 1);
    log.borrow_mut().clear();
    let pushed = press(&mut host, &[Action::Cancel]);
    assert!(matches!(pushed, Transition::Push(_)), "{pushed:?}");
    assert_eq!(log.borrow().last().map(String::as_str), Some("a uncovered"));
}

#[test]
fn a_page_gets_keys_only_with_the_focus_and_the_hook_never() {
    let log = Log::default();
    let a = Probe::new("a", &log);
    let seen = Rc::clone(&a.seen);
    let hooked = Rc::new(RefCell::new(Vec::new()));
    let hook = Rc::clone(&hooked);
    let mut host = host_of(vec![a, Probe::new("b", &log)]).every_frame(move |_, input| {
        hook.borrow_mut().push(input.clone());
    });
    let quiet = keys(&[]);
    // The nav's frames: time and steps go on, with no key.
    for action in [Action::Info, Action::Confirm] {
        press(&mut host, &[action]);
        assert_eq!(seen.borrow().as_ref(), Some(&quiet), "{action:?}");
    }
    // The page's.
    press(&mut host, &[Action::Info]);
    assert_eq!(seen.borrow().as_ref(), Some(&keys(&[Action::Info])));
    assert_eq!(*hooked.borrow(), vec![quiet; 3]);
}

#[test]
fn the_page_shown_and_the_hook_hear_the_time_missed() {
    let away = Some(Away::new(9, AwayCause::Suspended));
    let a = Probe::new("a", &Log::default());
    let seen = Rc::clone(&a.seen);
    let hooked = Rc::new(RefCell::new(None));
    let hook = Rc::clone(&hooked);
    let mut host = host_of(vec![a]).every_frame(move |_, input| *hook.borrow_mut() = input.away());
    // The nav has the keys: the page gets the frame without them.
    host.update(&mut ctx(), &keys(&[]).with_away(away));
    assert_eq!(seen.borrow().as_ref().and_then(FrameInput::away), away);
    assert_eq!(*hooked.borrow(), away);
}

#[test]
fn a_guarded_page_sees_only_what_it_declares() {
    let log = Log::default();
    let mut a = Probe::new("a", &log);
    a.reads = Some(vec![Action::Info]);
    let mut b = Probe::new("b", &log);
    b.reads = Some(vec![Action::Menu]);
    let seen = Rc::clone(&a.seen);
    let mut host = host_of(vec![a, b]);
    enter(&mut host, 0);
    let both = keys(&[Action::Info, Action::Menu]);
    let declared = host.actions().unwrap_or_default();
    host.update(&mut ctx(), &both.declared("page_host", &declared).0);
    let got = seen.borrow().as_ref().map(|input| input.actions.clone());
    assert_eq!(got, Some(vec![Action::Info]));
    // With no guard, as in a game, it sees them all.
    host.update(&mut ctx(), &both);
    let got = seen.borrow().as_ref().map(|input| input.actions.clone());
    assert_eq!(got, Some(both.actions));
}

#[test]
fn the_actions_are_the_hosts_and_every_pages_once() {
    let log = Log::default();
    let mut a = Probe::new("a", &log);
    a.reads = Some(vec![Action::Info, Action::Confirm]);
    let mut b = Probe::new("b", &log);
    b.reads = Some(vec![Action::Menu, Action::Info]);
    let host = host_of(vec![a, b]);
    let own: Vec<Action> = ui_actions(PageHost::<Toy>::ACTIONS);
    assert!(own.contains(&Action::CursorRight) && own.contains(&Action::Cancel));
    let expected = [own, vec![Action::Info, Action::Menu]].concat();
    assert_eq!(host.actions(), Some(expected));
    // One page that hasn't declared its own: neither has the host.
    let mut silent = Probe::new("b", &log);
    silent.reads = None;
    let host = host_of(vec![Probe::new("a", &log), silent]);
    assert_eq!(host.actions(), None);
}

/// A pointer at `at` over `over`, its press begun at `down`.
fn pointer(at: (i32, i32), over: Option<Hit>, down: Option<(i32, i32)>) -> PointerInput {
    PointerInput {
        down_at: down,
        over,
        clicked: over,
        secondary_clicked: over,
        double_clicked: over,
        wheel: 2,
        ..PointerInput::at(at.0, at.1)
    }
}

#[test]
fn the_pointer_is_moved_into_the_region_with_its_hits() {
    let hit = Hit::new(Rect::new(168, 48, 16, 16), WidgetKey(0), 7);
    let p = pointer((170, 50), Some(hit), Some((161, 33)));
    let moved = Some(Hit::new(Rect::new(8, 16, 16, 16), WidgetKey(0), 7));
    let expected = pointer((10, 18), moved, Some((1, 1)));
    assert_eq!(moved_into(&p, REGION), Some(expected));
}

#[test]
fn a_pointer_outside_the_region_is_none_but_for_a_drag_out_of_it() {
    // The region's corners are in it, and the pixels past them out.
    for (at, inside) in [
        ((160, 32), true),
        ((255, 127), true),
        ((159, 32), false),
        ((160, 31), false),
        ((256, 127), false),
        ((255, 128), false),
    ] {
        let p = pointer(at, None, None);
        assert_eq!(moved_into(&p, REGION).is_some(), inside, "{at:?}");
    }
    let dragged = pointer((150, 40), None, Some((170, 40)));
    let expected = pointer((-10, 8), None, Some((10, 8)));
    assert_eq!(moved_into(&dragged, REGION), Some(expected));
}

#[test]
fn a_page_never_sees_a_hit_that_isnt_its_own() {
    // The nav's, and the header's that reaches out of the region.
    for hit in [
        Hit::new(Rect::new(168, 48, 16, 16), NAV_WIDGET, 0),
        Hit::new(Rect::new(150, 48, 32, 16), WidgetKey(0), 0),
    ] {
        let seen = moved_into(&pointer((170, 50), Some(hit), None), REGION);
        assert_eq!(seen, Some(pointer((10, 18), None, None)), "{hit:?}");
    }
}

/// A frame of `host` drawn, then one with the pointer `p`.
fn point(host: &mut PageHost<Toy>, p: PointerInput) {
    let mut c = ctx();
    host.draw(&c, &mut frame());
    host.update(&mut c, &keys(&[]).with_pointer(Some(p)));
}

fn pressed_at(x: i32, y: i32) -> PointerInput {
    PointerInput {
        pressed: true,
        down_at: Some((x, y)),
        ..PointerInput::at(x, y)
    }
}

#[test]
fn a_press_in_the_region_enters_the_page_shown() {
    let log = Log::default();
    let a = Probe::new("a", &log);
    let seen = Rc::clone(&a.seen);
    let mut host = host_of(vec![a, Probe::new("b", &log)]);
    press(&mut host, &[Action::CursorDown]);
    point(&mut host, pressed_at(159, 40));
    assert!(!host.in_page(), "outside");
    point(&mut host, PointerInput::at(170, 40));
    assert!(!host.in_page(), "hover alone");
    point(&mut host, pressed_at(170, 40));
    assert_eq!((host.shown(), host.in_page()), (0, true));
    assert_eq!(host.nav.focus(), 0, "the nav shows the page entered");
    let got = seen.borrow().as_ref().and_then(|i| i.pointer().copied());
    assert_eq!(got, Some(pressed_at(10, 8)));
}

#[test]
fn hover_and_the_wheel_move_the_nav_only_while_it_has_the_focus() {
    let log = Log::default();
    let row = Hit::new(Rect::new(8, 64, 80, 16), NAV_WIDGET, 1);
    let hover = PointerInput {
        moved: true,
        over: Some(row),
        ..PointerInput::at(10, 70)
    };
    let wheel = PointerInput {
        moved: false,
        wheel: -1,
        ..hover
    };
    let mut host = abc(&log).with_nav_rows(1);
    point(&mut host, hover);
    assert_eq!(host.nav.focus(), 1);
    point(&mut host, wheel);
    assert_eq!(host.nav.focus(), 2);
    host.focus_nav();
    enter(&mut host, 0);
    point(&mut host, hover);
    point(&mut host, wheel);
    assert_eq!(host.nav.focus(), 0);
    // A click on an entry works from the page too.
    let clicked = PointerInput {
        clicked: Some(row),
        ..hover
    };
    point(&mut host, clicked);
    assert_eq!((host.shown(), host.in_page()), (1, true));
}

#[test]
fn a_region_out_of_the_frame_draws_no_page_and_gives_no_pointer() {
    let log = Log::default();
    let a = Probe::new("a", &log);
    let seen = Rc::clone(&a.seen);
    let far = |_: ConsoleSpec| PageLayout::new((0, 0), Rect::new(90, 0, 5, 5));
    let mut host = PageHost::<Toy>::new(far, LABELS[0], Box::new(a));
    let mut c = ctx();
    host.draw(&c, &mut frame());
    let mut out = Gizmos::all_on();
    host.debug_draw(&c, &mut out);
    assert_eq!((log.borrow().len(), out.len()), (0, 0));
    let input = keys(&[]).with_pointer(Some(PointerInput::at(721, 1)));
    host.update(&mut c, &input);
    assert_eq!(seen.borrow().as_ref(), Some(&keys(&[])));
}

/// A page that notes the size it is given, checks it is cleared, and puts
/// the caret at its cell (1, 1).
struct Size(Rc<RefCell<Vec<Rect>>>);

impl Screen<Toy> for Size {
    fn name(&self) -> &'static str {
        "size"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        assert_eq!(buf.get(0, 0).map(|c| c.glyph), Some(' '), "cleared");
        let (ink, paper) = (Rgb::new(1, 1, 1), Rgb::new(0, 0, 0));
        buf.set(0, 0, Cell::new('x', ink, paper));
        buf.set_text_caret(1, 1);
        self.0.borrow_mut().push(buf.bounds());
    }
}

#[test]
fn a_page_is_the_size_of_its_regions_part_in_the_frame() {
    let sizes = Rc::default();
    let page = Box::new(Size(Rc::clone(&sizes)));
    // From the middle column on, half of it past the frame.
    let half = |console: ConsoleSpec| {
        let cols = i32::from(console.cols);
        PageLayout::new((0, 0), Rect::new(cols / 2, 1, cols, 4))
    };
    let host = PageHost::<Toy>::new(half, LABELS[0], page);
    let c = ctx();
    let mut buf = frame();
    host.draw(&c, &mut buf);
    host.draw(&c, &mut buf);
    assert_eq!(buf.text_caret(), Some((21, 2)));
    // Another console, as when the player picks another size.
    let black = Rgb::new(0, 0, 0);
    let mut small = GlyphBuffer::new(20, 20, Cell::new('·', black, black));
    host.draw(&c, &mut small);
    let expected = [
        Rect::new(0, 0, 20, 4),
        Rect::new(0, 0, 20, 4),
        Rect::new(0, 0, 10, 4),
    ];
    assert_eq!(*sizes.borrow(), expected);
}

/// On a black and white screen the page with the focus is marked as the one
/// shown, never with the `×` of an entry that can't be chosen.
#[test]
fn a_one_bit_nav_marks_the_page_that_has_the_focus() {
    let mut c = ctx();
    c.platform.screen = ScreenColor::OneBit;
    let log = Log::default();
    let mut host = abc(&log);
    let marks = |host: &PageHost<Toy>| {
        let mut buf = frame();
        host.draw(&c, &mut buf);
        [3, 4, 5].map(|y| buf.get(1, y).map(|cell| cell.glyph))
    };
    assert_eq!(marks(&host), [Some(' '); 3]);
    enter(&mut host, 1);
    assert_eq!(marks(&host), [Some(' '), Some('►'), Some(' ')]);
}

/// A page whose cells show a scene behind them, as a map does.
struct Scenic(Rc<GlyphBuffer>);

impl Screen<Toy> for Scenic {
    fn name(&self) -> &'static str {
        "scenic"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        buf.set_backdrop(Rc::clone(&self.0), Rect::new(1, 1, 4, 3), (5.0, 6.0), 2);
    }
}

#[test]
fn a_pages_backdrop_comes_along() {
    let scene = Rc::new(frame());
    let host = PageHost::new(layout, LABELS[0], Box::new(Scenic(Rc::clone(&scene))));
    let mut buf = frame();
    host.draw(&ctx(), &mut buf);
    let mut expected = frame();
    expected.set_backdrop(scene, Rect::new(21, 3, 4, 3), (5.0, 6.0), 2);
    assert_eq!(buf.backdrop(), expected.backdrop());
}

#[test]
fn a_page_measures_text_and_draws_keys_as_the_frame_does() {
    let mut region = Region::default();
    let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let cells = Rect::new(0, 0, 4, 2);
    let mut frame = frame();
    let color = Some(Rgb::new(9, 9, 9));
    let narrow = frame.widths().clone();
    let caps = KeyCaps::with_colors(KeyCapStyle::new(), (color, color), &narrow, frame.spec());
    // Each may change while the game runs (a language, a theme).
    for (widths, caps) in [
        (narrow.clone(), None),
        (CellWidths::wide(['あ']), None),
        (CellWidths::wide(['あ']), Some(caps)),
        (narrow, None),
    ] {
        frame.set_widths(widths);
        frame.set_key_caps(caps);
        let page = region.blank(&frame, cells, blank);
        assert_eq!(page.widths(), frame.widths());
        assert_eq!(page.key_caps(), frame.key_caps());
    }
}

/// A page that prints a word past its region's right edge.
struct Wide;

impl Screen<Toy> for Wide {
    fn name(&self) -> &'static str {
        "wide"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        buf.print(10, 1, "wide", Rgb::new(1, 1, 1), Rgb::new(0, 0, 0));
    }
}

/// The region hides the text from the frame's own check of its edges.
#[test]
fn text_a_page_has_no_room_for_is_lost_in_the_frame_too() {
    let host = PageHost::new(layout, LABELS[0], Box::new(Wide));
    let mut buf = frame();
    host.draw(&ctx(), &mut buf);
    assert_eq!(buf.lost_text(), []);
    // Each frame's own, never the one's before.
    for _ in 0..2 {
        buf.watch_lost_text(true);
        host.draw(&ctx(), &mut buf);
        let lost: Vec<_> = (buf.lost_text().iter())
            .map(|lost| (lost.text.as_str(), lost.x, lost.y))
            .collect();
        assert_eq!(lost, [("wide", 30, 3)]);
    }
}

#[test]
fn a_page_draws_at_the_frames_text_size() {
    let mut region = Region::default();
    let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let cells = Rect::new(0, 0, 4, 2);
    for scale in [1, 2, 1] {
        let frame = frame().with_glyph_scale(scale);
        let page = region.blank(&frame, cells, blank);
        assert_eq!(page.glyph_scale(), scale);
    }
}

/// The methods of [`Screen`] the host answers itself, and why.
const OWN: [&str; 2] = [
    // The host is the screen on the stack.
    "name",
    // It paints the whole frame; a page's region is cleared first.
    "is_overlay",
];

/// The methods it passes on to its page, each called in
/// [`every_method_passed_on_reaches_the_page`].
const PASSED_ON: [&str; 12] = [
    "update",
    "draw",
    "debug_draw",
    "debug_readout",
    "actions",
    "state_hash",
    "is_type",
    "as_any",
    "as_any_mut",
    "covered",
    "stopping",
    "uncovered",
];

/// The names of the methods of `pub trait Screen`, read from its source.
fn screen_methods() -> Vec<&'static str> {
    let source = include_str!("../../screen.rs");
    let (_, body) = source
        .split_once("pub trait Screen<G: GameData> {")
        .unwrap_or_else(|| panic!("no trait Screen"));
    // Up to the trait's own closing brace, at the line's start.
    let body = body.lines().take_while(|line| *line != "}");
    body.filter_map(|line| line.strip_prefix("    fn ")?.split(['(', '<']).next())
        .collect()
}

#[test]
fn every_method_of_screen_is_passed_on_or_the_hosts_own() {
    let mut known = [&OWN[..], &PASSED_ON].concat();
    let mut methods = screen_methods();
    known.sort_unstable();
    methods.sort_unstable();
    assert_eq!(
        methods, known,
        "a method of `Screen` that `PageHost` doesn't pass on to its page is silently lost: \
         pass it on and add it to PASSED_ON, or to OWN with why"
    );
}

#[test]
fn every_method_passed_on_reaches_the_page() {
    let log = Log::default();
    let mut host = host_of(vec![Probe::new("a", &log)]);
    let mut c = ctx();
    let mut reached = Vec::new();
    let mut called = |method: &'static str| {
        let calls = core::mem::take(&mut *log.borrow_mut());
        let call = format!("a {method}");
        assert!(calls.contains(&call), "{method}: {calls:?}");
        reached.push(method);
    };
    host.update(&mut c, &keys(&[]));
    called("update");
    host.draw(&c, &mut frame());
    called("draw");
    let mut gizmos = Gizmos::with_on(["marks"]);
    host.debug_draw(&c, &mut gizmos);
    called("debug_draw");
    // Its own frame starts at 0; what it hands in is moved.
    let rect = Rect::new(161, 34, REGION.w, REGION.h);
    let drawn: Vec<&Gizmo> = gizmos.drawn().iter().map(|d| &d.gizmo).collect();
    assert_eq!(drawn, [&Gizmo::Rect { rect }]);
    // A channel that is off is offered to the debug menu all the same.
    let mut off = Gizmos::new();
    host.debug_draw(&c, &mut off);
    assert_eq!((off.len(), off.offered()), (0, &[MARKS][..]));
    assert_eq!(host.debug_readout(&c), ["a"]);
    called("debug_readout");
    assert!(host.actions().is_some());
    called("actions");
    assert_eq!(host.state_hash(), Some(StateHash(u64::from(b'a'))));
    called("state_hash");
    assert!(host.is_type(TypeId::of::<Probe>()));
    called("is_type");
    assert!(host.is_type(TypeId::of::<PageHost<Toy>>()));
    assert!(!host.is_type(TypeId::of::<Gizmos>()));
    log.borrow_mut().clear();
    assert!(host.as_any().is_some_and(<dyn Any>::is::<Probe>));
    called("as_any");
    assert!(host.as_any_mut().is_some_and(|a| a.is::<Probe>()));
    called("as_any_mut");
    host.covered(&mut c);
    called("covered");
    host.stopping(&mut c);
    called("stopping");
    host.uncovered(&mut c, None);
    called("uncovered");
    assert_eq!(reached, PASSED_ON);
    // What a screen over the host popped with reaches the page too.
    host.uncovered(&mut c, Some(ScreenResult::new(1)));
    assert_eq!(*log.borrow(), ["a uncovered with a result"]);
    assert_eq!((host.name(), host.is_overlay()), ("page_host", false));
}

/// The keys a host puts round its pages are the last ones, clear of those
/// the screens count from 0, and each its own.
#[test]
fn the_hosts_widget_keys_are_the_last_ones_and_each_its_own() {
    let keys = [HOST_BACK_WIDGET, crate::screens::BACK_WIDGET, NAV_WIDGET];
    let last = [u16::MAX - 2, u16::MAX - 1, u16::MAX];
    assert_eq!(keys.map(|key| key.0), last);
}
