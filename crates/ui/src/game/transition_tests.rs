//! Screen transition looks played by `Game` (ADR-0230): from the last
//! frame, with presses dropped while one plays, and never with idle
//! motion off.

use super::*;
use alloc::rc::Rc;
use core::cell::RefCell;

use crate::debug::gizmo::{Gizmo, GizmoRole, Gizmos};
use crate::frame::{Layer, Overlay, Rgb, Veil};
use crate::toy::{Action, Toy, ToyCtx, ctx};

mod pictures;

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
    for debug_tools in [true, false] {
        let (game, _) = game(IdleMotion::On, FADE);
        let game = game.with_debug_screens(debug_tools);
        let mut game = game.with_module(Marker).unwrap();
        assert_eq!(corner(&game), 'm');
        game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.0);
        for _ in 0..8 {
            assert_eq!(corner(&game), 'm');
            // The old frame is the stack's drawing alone: `a`s.
            let from = &game.look.as_ref().unwrap().from;
            assert_eq!(from.get(0, 0).map(|c| c.glyph), Some('a'), "{debug_tools}");
            game.frame(&[], 0.04);
        }
    }
}

/// A module that draws a bar of `m`s over the top row, with a rectangle
/// over the bar, over the screens.
struct Banner;

impl Module<Toy> for Banner {
    fn name(&self) -> &'static str {
        "banner"
    }
    fn install(&mut self, install: &mut Install<'_, Toy>) {
        install.hook(Hook::DrawOver);
    }
    fn draw_over(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let red = Rgb::new(255, 0, 0);
        buf.fill_rect(Rect::new(0, 0, 6, 1), Cell::new('m', red, red));
        buf.add_overlay(Overlay::new(Rect::new(0, 0, 48, 16), red, Layer::Over));
    }
}

#[test]
fn a_module_keeps_its_cells_and_items_whole_through_a_dissolve() {
    let dissolve = TransitionLook::dissolve(400);
    let (game, _) = game(IdleMotion::On, dissolve);
    let mut game = game.with_module(Banner).unwrap();
    game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.0);
    let mut seen = Vec::new();
    while let Some((_, permille)) = game.transition() {
        seen.push(permille);
        let buf = game.buffer();
        let bar: String = (0..6)
            .map(|x| buf.get(x, 0).map_or('?', |c| c.glyph))
            .collect();
        assert_eq!(bar, "mmmmmm", "{permille}");
        let red = Rgb::new(255, 0, 0);
        let bars: Vec<Rect> = buf
            .overlays()
            .iter()
            .filter(|o| o.color == red)
            .map(|o| o.rect)
            .collect();
        assert_eq!(bars, [Rect::new(0, 0, 48, 16)], "{permille}");
        // Under the bar, the screens' frames are dissolving.
        assert_eq!(buf.transition_note().map(|n| n.look), Some("dissolve"));
        game.frame(&[], 0.02);
    }
    assert!(
        seen.len() > 10 && seen.iter().any(|&p| p > 400 && p < 600),
        "{seen:?}"
    );
}

/// The channel [`Gizmoed`] draws on.
const MARKS: crate::debug::gizmo::Channel = crate::debug::gizmo::Channel::new("marks", "Marks");

/// A [`First`] that draws a rectangle of the debug view over itself.
struct Gizmoed(First);

impl Screen<Toy> for Gizmoed {
    fn name(&self) -> &'static str {
        "gizmoed"
    }
    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.0.update(ctx, input)
    }
    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        self.0.draw(ctx, buf);
    }
    fn debug_draw(&self, _: &ToyCtx, out: &mut Gizmos) {
        let rect = Rect::new(0, 0, 8, 8);
        out.push(MARKS, GizmoRole::Note, Gizmo::Rect { rect });
    }
}

#[test]
fn the_debug_views_gizmos_are_drawn_over_a_look_and_not_kept_in_the_old_frame() {
    let mut ctx = ctx();
    ctx.idle_motion = IdleMotion::On;
    ctx.debug_view.set(MARKS.id(), true);
    let first = Gizmoed(First(FADE, Heard::default()));
    let mut game = Game::new(ctx, Box::new(first), GameHooks::default()).with_debug_screens(true);
    assert_eq!(game.buffer().gizmos().len(), 1);
    game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.0);
    let from = &game.look.as_ref().unwrap().from;
    assert_eq!(from.gizmos(), []);
}

#[test]
fn no_first_key_screen_opens_while_a_look_plays() {
    let mut ctx = crate::toy::first_launch();
    ctx.idle_motion = IdleMotion::On;
    let hooks = GameHooks {
        first_key: Some(ScreenHook::new("picker", |_| {
            Box::new(Second(Heard::default()))
        })),
        ..GameHooks::default()
    };
    let mut game = Game::new(ctx, Box::new(First(FADE, Heard::default())), hooks);
    game.ctx_mut().transition_look(FADE);
    game.redraw();
    assert!(game.transition().is_some());
    press(&mut game, Key::Z, 0.05);
    assert_eq!(game.screens(), ["first"]);
    // Once it ends, the first key opens it (a `Second`).
    game.frame(&[], 0.5);
    press(&mut game, Key::Z, 0.0);
    assert_eq!(game.screens(), ["first", "second"]);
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

/// The frames of [`game`] at `motion`'s player setting, idle motion on,
/// asking for `look`: after the press, then every 40 ms until it ends.
fn frames_under(motion: crate::settings::Motion, look: TransitionLook) -> Vec<GlyphBuffer> {
    let (mut game, _) = game(IdleMotion::On, look);
    game.ctx_mut()
        .change_settings(|s| s.motion = motion)
        .unwrap();
    game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.0);
    let mut frames = vec![game.buffer().clone()];
    for _ in 0..12 {
        game.frame(&[], 0.04);
        frames.push(game.buffer().clone());
    }
    frames
}

#[test]
fn under_reduced_motion_a_wipe_or_a_dissolve_draws_a_fades_frames() {
    use crate::frame::transition::Edge;
    use crate::settings::Motion;
    let clear = ctx().game.blank_cell(&ctx().palette).bg;
    let fade = |ms, through| frames_under(Motion::Full, TransitionLook::fade(ms, through));
    let reduced = |look| frames_under(Motion::Reduced, look);
    assert_eq!(
        reduced(TransitionLook::wipe(400, Edge::Left)),
        fade(400, clear)
    );
    assert_eq!(reduced(TransitionLook::dissolve(300)), fade(300, clear));
    let red = Rgb::new(255, 0, 0);
    assert_eq!(
        reduced(TransitionLook::dissolve(300).through(red)),
        fade(300, red)
    );
    // A fade plays as asked, and full motion keeps the wipe.
    assert_eq!(reduced(FADE), frames_under(Motion::Full, FADE));
    let wipe = TransitionLook::wipe(400, Edge::Left);
    assert_ne!(frames_under(Motion::Full, wipe), fade(400, clear));
}

#[test]
fn a_flash_shows_in_place_of_a_fades_veil_and_the_frame_shakes() {
    use crate::frame::flash::Flash;
    use crate::frame::shake::Shake;
    let (mut game, _) = game(IdleMotion::On, FADE);
    game.frame(&[RawInputEvent::Down(Chord::plain(Key::F))], 0.1);
    let white = Rgb::new(255, 255, 255);
    game.ctx_mut().flash(Flash::new(white, 200));
    game.ctx_mut().shake(Shake::new(1000).with_max_px(6));
    game.redraw();
    assert!(game.transition().is_some(), "the fade plays on");
    assert_eq!(game.buffer().veil(), Some(Veil::new(white, 255)));
    let mut moved = false;
    for _ in 0..6 {
        game.frame(&[], 0.034);
        moved |= game.buffer().shake() != (0, 0);
    }
    assert!(moved);
    // The flash faded, the fade's veil is back; the shake settles.
    assert_eq!(
        game.buffer().veil().map(|v| v.color),
        Some(Rgb::new(0, 0, 0))
    );
    game.frame(&[], 1.0);
    assert_eq!(
        (game.buffer().shake(), game.buffer().veil()),
        ((0, 0), None)
    );
}

#[test]
fn with_idle_motion_off_a_shake_or_a_flash_leaves_no_offset_and_no_veil() {
    use crate::frame::flash::Flash;
    use crate::frame::shake::Shake;
    let (mut game, _) = game(IdleMotion::Off, FADE);
    let before = game.buffer().clone();
    game.ctx_mut().shake(Shake::new(1000));
    game.ctx_mut()
        .flash(Flash::new(Rgb::new(255, 255, 255), 500));
    game.frame(&[], 0.1);
    assert_eq!(game.buffer(), &before);
    assert_eq!(
        (game.buffer().shake(), game.buffer().veil()),
        ((0, 0), None)
    );
}
