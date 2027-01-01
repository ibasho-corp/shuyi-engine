//! The time missed ([`FrameInput::away`]) on the stack: the top screen is
//! told at once, a covered one when it is on top again.

use shuyi_core::AwayCause::{LateFrame, Suspended, Unfocused};

use super::*;

/// The times missed each screen was told, in order, with the screen's name.
type Told = Rc<RefCell<Vec<(&'static str, Away)>>>;

struct Listens(&'static str, Told);

impl Screen<Toy> for Listens {
    fn name(&self) -> &'static str {
        self.0
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if let Some(away) = input.away() {
            self.1.borrow_mut().push((self.0, away));
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

/// A stack, and what its screens were told.
struct Screens {
    stack: ScreenStack<Toy>,
    ctx: ToyCtx,
    told: Told,
}

impl Screens {
    fn new() -> Self {
        let told = Told::default();
        Self {
            stack: ScreenStack::new(Box::new(Listens("world", Rc::clone(&told)))),
            ctx: ctx(),
            told,
        }
    }

    /// Opens `name` over the top screen.
    fn open(&mut self, name: &'static str) {
        let screen = Box::new(Listens(name, Rc::clone(&self.told)));
        self.apply(Transition::Push(screen));
    }

    fn apply(&mut self, transition: Transition<Toy>) {
        self.stack.apply_in(&mut self.ctx, transition);
    }

    /// Updates the top screen after `away`, and takes what was told.
    fn update(&mut self, away: Option<Away>) -> Vec<(&'static str, Away)> {
        let input = FrameInput::new(vec![], 0.0, vec![]).with_away(away);
        assert!(!self.stack.update(&mut self.ctx, &input));
        core::mem::take(&mut self.told.borrow_mut())
    }
}

#[test]
fn a_screen_under_an_overlay_is_told_once_when_it_is_on_top_again() {
    let mut s = Screens::new();
    let slept = Away::new(600_000, Suspended);
    assert_eq!(s.update(Some(slept)), [("world", slept)]);
    s.open("pause");
    assert_eq!(s.update(Some(slept)), [("pause", slept)]);
    assert_eq!(s.update(None), []);
    s.apply(Transition::Pop);
    assert_eq!(s.update(None), [("world", slept)]);
    assert_eq!(s.update(None), []);
}

#[test]
fn each_covered_screen_gets_what_came_while_it_was_covered() {
    let mut s = Screens::new();
    s.open("menu");
    let _ = s.update(Some(Away::new(5, LateFrame)));
    s.open("credits");
    assert_eq!(
        s.update(Some(Away::new(70, Unfocused))),
        [("credits", Away::new(70, Unfocused))]
    );
    let _ = s.update(Some(Away::new(900, LateFrame)));
    s.apply(Transition::Pop);
    // With one that comes in the very frame it is on top again.
    assert_eq!(
        s.update(Some(Away::new(1_000, LateFrame))),
        [("menu", Away::new(1_970, Unfocused))]
    );
    s.apply(Transition::Pop);
    assert_eq!(s.update(None), [("world", Away::new(1_975, Unfocused))]);
}

#[test]
fn a_new_screen_is_not_told_what_the_one_before_it_missed() {
    let mut s = Screens::new();
    s.open("menu");
    s.open("credits");
    let slept = Away::new(9, Suspended);
    let _ = s.update(Some(slept));
    s.apply(Transition::Pop);
    let screen = Box::new(Listens("other", Rc::clone(&s.told)));
    s.apply(Transition::Replace(screen));
    assert_eq!(s.update(None), []);
    s.apply(Transition::Pop);
    assert_eq!(s.update(None), [("world", slept)]);
}
