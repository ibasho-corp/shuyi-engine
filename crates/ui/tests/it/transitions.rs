//! Screen transition looks (ticket 2339, ADR-0230) in the toy's lobby,
//! through the Harness: with idle motion on, its fade into the options
//! plays from the lobby's frame and drops the presses made during it;
//! with idle motion off (every Harness by default), it is a cut. And a
//! sprite put in an atlas while a look plays (ticket 4183).

use std::cell::RefCell;

use shuyi_assets::atlas::{Atlas, AtlasBuilder};
use shuyi_assets::image::Image;
use shuyi_platform::harness::Harness;
use shuyi_ui::frame::transition::{Edge, TransitionLook};
use shuyi_ui::frame::{Cell, GlyphBuffer, Layer, PaintedId, PxRect, Rgb, atlas};
use shuyi_ui::settings::Motion;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{FrameInput, Game, GameHooks, IdleMotion, Screen, Transition};

/// The toy at its lobby, idle motion `motion`.
fn lobby(motion: IdleMotion) -> Harness<Toy> {
    let mut h = Harness::new(toy::lobby());
    h.ctx_mut().idle_motion = motion;
    h
}

#[test]
fn the_lobbys_fade_plays_and_drops_the_presses_made_during_it() {
    let mut h = lobby(IdleMotion::On);
    // The first entry, the options: a frame for the press, one for the
    // release.
    h.keys("f");
    assert_eq!(h.screens(), ["lobby", "options"]);
    let (look, permille) = h.game().transition().expect("a fade plays");
    assert_eq!((look.name(), look.ms()), ("fade", 400));
    assert!(permille < 100, "{permille}");
    assert!(
        h.snapshot().contains("--- transition: fade "),
        "{}",
        h.snapshot()
    );
    // A Cancel during the fade would close the options: it doesn't.
    h.keys("d d");
    assert_eq!(h.screens(), ["lobby", "options"]);
    h.wait(0.5);
    assert_eq!(h.game().transition(), None);
    // Ended, the frame is the one a cut shows.
    let mut cut = lobby(IdleMotion::Off);
    cut.keys("f");
    assert_eq!(cut.game().transition(), None);
    assert_eq!(h.snapshot(), cut.snapshot());
    assert!(!h.snapshot().contains("--- veil"));
    // Presses count again.
    h.keys("d");
    assert_eq!(h.screens(), ["lobby"]);
}

/// The avatar's colour.
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// A screen that shows its atlas's coin, and from its `join`th drawing an
/// avatar, put in the atlas then and never again.
struct Hud {
    atlas: RefCell<Atlas>,
    drawn: RefCell<u32>,
    join: u32,
}

impl Screen<Toy> for Hud {
    fn name(&self) -> &'static str {
        "hud"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let grey = Rgb::new(9, 9, 9);
        buf.fill_rect(buf.bounds(), Cell::new(' ', grey, grey));
        let mut hud = self.atlas.borrow_mut();
        atlas::show(&hud, buf.pictures_mut());
        if self.drawn.replace_with(|n| *n + 1) == self.join {
            let avatar = Image::filled(4, 4, BLUE);
            let placed = atlas::insert(&mut hud, buf.pictures_mut(), "avatar", &avatar);
            assert!(placed.is_ok(), "{placed:?}");
        }
        for (x, name) in [(0, "coin"), (16, "avatar")] {
            let dest = PxRect::new(x, 0, 16, 16);
            if let Some(sprite) = atlas::sprite(&hud, name, dest, Layer::Over) {
                buf.add_painted(sprite);
            }
        }
    }
}

/// The colour the frame's atlas page has where the avatar is, if the frame
/// shows it.
fn avatar(h: &Harness<Toy>) -> Option<[u8; 4]> {
    let buf = h.game().buffer();
    let sprite = buf.painted_sprites().into_iter().find(|s| s.dest.x == 16)?;
    let page = buf.pictures().get(PaintedId::new("hud#0"))?;
    let (x, y) = (sprite.src.x.try_into().ok()?, sprite.src.y.try_into().ok()?);
    Some(page.rgba_at(x, y))
}

#[test]
fn a_sprite_put_in_an_atlas_as_a_look_plays_shows_after_it() {
    let black = Rgb::new(0, 0, 0);
    let wipe = TransitionLook::wipe(400, Edge::Left);
    for (look, motion) in [
        (TransitionLook::fade(400, black), Motion::Full),
        (wipe, Motion::Reduced),
        (wipe, Motion::Full),
    ] {
        let mut builder = AtlasBuilder::new("hud", 32);
        builder
            .add("coin", &Image::filled(8, 8, [255, 200, 0, 255]))
            .unwrap();
        let hud = Hud {
            atlas: RefCell::new(builder.build().unwrap()),
            drawn: RefCell::new(0),
            join: 3,
        };
        let mut h = Harness::new(Game::new(toy::ctx(), Box::new(hud), GameHooks::default()));
        h.ctx_mut().idle_motion = IdleMotion::On;
        h.ctx_mut().change_settings(|s| s.motion = motion).unwrap();
        h.ctx_mut().transition_look(look);
        h.wait(0.1);
        // Put in within the look's first half: the old frame shows none.
        let (played, permille) = h.game().transition().expect("the look plays");
        assert!(permille < 500, "{permille}");
        if played.name() == "fade" {
            assert_eq!(avatar(&h), None, "{motion:?}");
        }
        h.wait(0.5);
        assert_eq!(h.game().transition(), None);
        assert_eq!(avatar(&h), Some(BLUE), "{look:?} {motion:?}");
    }
}
