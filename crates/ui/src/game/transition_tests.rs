//! Screen transition looks played by `Game` (ADR-0230): from the last
//! frame, with presses dropped while one plays, and never with idle
//! motion off.

use super::*;
use alloc::rc::Rc;
use core::cell::RefCell;

use crate::frame::{Rgb, Veil};
use crate::toy::{Action, Toy, ToyCtx, ctx};

/// How many actions the second screen was handed.
type Heard = Rc<RefCell<u32>>;

const FADE: TransitionLook = TransitionLook::fade(400, Rgb::new(0, 0, 0));

/// A screen of `a`s that asks for `look` and opens a [`Second`] when
/// Confirm goes down.
struct First(TransitionLook, Heard);

impl Screen<Toy> for First {
    fn name(&self) -> &'static str {
        "first"
    }
    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Confirm) {
            ctx.transition_look(self.0);
            return Transition::Push(Box::new(Second(Rc::clone(&self.1))));
        }
        Transition::None
    }
    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        fill(buf, 'a');
    }
}

/// A screen of `b`s that counts the actions it is handed.
struct Second(Heard);

impl Screen<Toy> for Second {
    fn name(&self) -> &'static str {
        "second"
    }
    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        *self.0.borrow_mut() += u32::try_from(input.actions.len()).unwrap();
        Transition::None
    }
    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        fill(buf, 'b');
    }
}

fn fill(buf: &mut GlyphBuffer, glyph: char) {
    let white = Rgb::new(255, 255, 255);
    buf.fill_rect(buf.bounds(), Cell::new(glyph, white, Rgb::new(9, 9, 9)));
}

/// The toy at [`First`], idle motion `motion`, asking for `look`.
fn game(motion: IdleMotion, look: TransitionLook) -> (Game<Toy>, Heard) {
    let mut ctx = ctx();
    ctx.idle_motion = motion;
    let heard = Heard::default();
    let first = First(look, Rc::clone(&heard));
    let hooks = GameHooks {
        debug: Some(ScreenHook::new("tools", |_| {
            Box::new(Second(Heard::default()))
        })),
        ..GameHooks::default()
    };
    (Game::new(ctx, Box::new(first), hooks), heard)
}

fn press(game: &mut Game<Toy>, key: Key, dt: f32) {
    game.frame(&[RawInputEvent::Down(Chord::plain(key))], dt);
    game.frame(&[RawInputEvent::Up(key)], dt);
}

/// The glyph of the frame's top-left cell.
fn corner(game: &Game<Toy>) -> char {
    game.buffer().get(0, 0).map_or('?', |c| c.glyph)
}

#[test]
fn with_idle_motion_off_a_look_is_a_cut() {
    let (mut game, heard) = game(IdleMotion::Off, FADE);
    press(&mut game, Key::F, 0.1);
    assert_eq!(game.screens(), ["first", "second"]);
    assert_eq!(game.transition(), None);
    assert_eq!((corner(&game), game.buffer().veil()), ('b', None));
    assert_eq!(game.buffer().transition_note(), None);
    press(&mut game, Key::F, 0.0);
    assert_eq!(*heard.borrow(), 1, "no press is dropped");
}

#[test]
fn a_fade_plays_from_the_last_frame_and_drops_the_presses() {
    let (mut game, heard) = game(IdleMotion::On, FADE);
    game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.0);
    // The stack changed at once; the frame is the old one, unveiled.
    assert_eq!(game.screens(), ["first", "second"]);
    assert_eq!(game.transition(), Some((FADE, 0)));
    assert_eq!(corner(&game), 'a');
    assert_eq!(game.buffer().veil(), Some(Veil::new(Rgb::new(0, 0, 0), 0)));
    game.frame(&[RawInputEvent::Up(Key::F)], 0.1);
    assert_eq!(game.transition(), Some((FADE, 156)));
    // A press half way reaches no screen, and `act` does nothing.
    press(&mut game, Key::F, 0.05);
    game.act(Action::Confirm);
    assert_eq!(game.transition().map(|(_, p)| p), Some(500));
    assert_eq!(game.buffer().veil().map(|v| v.alpha), Some(255));
    assert_eq!(corner(&game), 'b');
    // The Debug key opens no tools either.
    press(&mut game, Key::F2, 0.05);
    assert_eq!(game.screens(), ["first", "second"]);
    assert_eq!(*heard.borrow(), 0);
    // Its time up, the frame is the stack's own, and presses count.
    game.frame(&[], 0.2);
    assert_eq!(game.transition(), None);
    let (mut cut, _) = self::game(IdleMotion::Off, FADE);
    press(&mut cut, Key::F, 0.0);
    assert_eq!(game.buffer(), cut.buffer());
    press(&mut game, Key::F, 0.0);
    assert_eq!(*heard.borrow(), 1);
}

#[test]
fn a_look_asked_for_while_one_plays_replaces_it_from_the_same_frame() {
    let (mut game, _) = game(IdleMotion::On, FADE);
    press(&mut game, Key::F, 0.1);
    assert_eq!(game.transition().map(|(_, p)| p), Some(156));
    let white = TransitionLook::fade(800, Rgb::new(255, 255, 255));
    game.ctx_mut().transition_look(white);
    game.redraw();
    assert_eq!(game.transition(), Some((white, 0)));
    // Composed from the frame before the first look: the first screen's.
    assert_eq!(corner(&game), 'a');
    assert_eq!(
        game.buffer().veil().map(|v| v.color),
        Some(Rgb::new(255, 255, 255))
    );
    // A cut stops it.
    game.ctx_mut().transition_look(TransitionLook::Cut);
    game.redraw();
    assert_eq!((game.transition(), corner(&game)), (None, 'b'));
}

#[test]
fn a_look_with_no_change_of_screen_plays_between_two_frames() {
    let (mut game, _) = game(IdleMotion::On, FADE);
    game.ctx_mut().transition_look(FADE);
    game.frame(&[], 0.25);
    assert_eq!(game.screens(), ["first"]);
    assert!(game.transition().is_some());
    assert_eq!(
        game.buffer().transition_note().map(|n| n.look),
        Some("fade")
    );
}

/// A module that writes `m` in the top-left cell, over the screens.
struct Marker;

impl Module<Toy> for Marker {
    fn name(&self) -> &'static str {
        "marker"
    }
    fn install(&mut self, install: &mut Install<'_, Toy>) {
        install.hook(Hook::DrawOver);
    }
    fn draw_over(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let red = Rgb::new(255, 0, 0);
        buf.set(0, 0, Cell::new('m', red, red));
    }
}

#[test]
fn a_module_draws_over_a_look_and_the_old_frame_holds_none_of_it() {
    let (game, _) = game(IdleMotion::On, FADE);
    let mut game = game.with_module(Marker).unwrap();
    assert_eq!(corner(&game), 'm');
    game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.0);
    for _ in 0..8 {
        assert_eq!(corner(&game), 'm');
        // The old frame is the stack's drawing alone: `a`s.
        let from = &game.look.as_ref().unwrap().from;
        assert_eq!(from.get(0, 0).map(|c| c.glyph), Some('a'));
        game.frame(&[], 0.04);
    }
}

#[test]
fn a_redraw_drops_the_last_frames_veil_and_note() {
    let (mut game, _) = game(IdleMotion::On, FADE);
    game.buffer.set_veil(Some(Veil::new(Rgb::new(1, 1, 1), 9)));
    game.buffer
        .set_transition_note(Some(crate::frame::TransitionNote::new("fade", 9)));
    game.redraw();
    assert_eq!(game.buffer().veil(), None);
    assert_eq!(game.buffer().transition_note(), None);
}
