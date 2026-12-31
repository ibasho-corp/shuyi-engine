//! What keeps a game from resting (ADR-0286), as the platform's `App` asks
//! it: `Ctx::keep_awake`, and a press held. The rest itself is tested in
//! `shuyi-platform`.

use shuyi_ui::input::{Chord, Key};
use shuyi_ui::toy;
use shuyi_ui::{Ctx, GameData, RawInputEvent};

/// Asked once, a game is kept awake until the platform takes it.
#[test]
fn keep_awake_holds_until_it_is_taken() {
    fn taken<G: GameData>(ctx: &mut Ctx<G>) -> [bool; 2] {
        [ctx.take_keep_awake(), ctx.take_keep_awake()]
    }
    let mut ctx = toy::ctx();
    assert_eq!(taken(&mut ctx), [false, false]);
    ctx.keep_awake();
    ctx.keep_awake();
    assert_eq!(taken(&mut ctx), [true, false]);
}

/// A key or a pointer press counts as held from its press to its release.
#[test]
fn a_game_holds_input_from_a_press_to_its_release() {
    let mut game = toy::game();
    let moved = RawInputEvent::PointerMoved { x: 9, y: 9 };
    let mut held = |events: &[RawInputEvent]| {
        let _ = game.frame(events, 1.0 / 60.0);
        game.holds_input()
    };
    assert!(!held(&[]));
    assert!(held(&[RawInputEvent::Down(Chord::plain(Key::F))]));
    assert!(held(&[]));
    assert!(!held(&[RawInputEvent::Up(Key::F)]));
    assert!(!held(&[moved]), "a pointer that only points holds nothing");
    assert!(held(&[RawInputEvent::PointerDown]));
    assert!(held(&[]));
    assert!(!held(&[RawInputEvent::PointerUp]));
}
