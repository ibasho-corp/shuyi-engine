//! A game at rest (ADR-0286) on the Harness, driven as a backend that paces
//! drives it: a map whose water plays rests, a key wakes it, and the
//! record of it all replays to the same hashes.

use shuyi_assets::anim::{AnimationClip, ClipFrame};
use shuyi_assets::image::{ImageId, ImageInfo, ImageRect, ImageTable};
use shuyi_core::{Pos, StateHash};
use shuyi_platform::app::Start;
use shuyi_platform::harness::Harness;
use shuyi_platform::session::SessionRecord;
use shuyi_ui::frame::glyph_buffer::{GlyphBuffer, Layer, Rect, Sprite};
use shuyi_ui::grid::{TileMotion, TilePhase};
use shuyi_ui::input::{Chord, Key};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{Action, Toy, ToyCtx};
use shuyi_ui::{Ctx, Game, GameData, GameHooks, RawInputEvent};

use crate::session::{playing, record_of, recording, start_at};

/// A lake of 32 tiles whose water shows its two pictures 250 ms each, and
/// the keys it was given.
struct Lake {
    image: ImageId,
    motion: TileMotion,
    pressed: u64,
}

/// The water's picture `column` across.
fn water(column: u32) -> ImageRect {
    ImageRect {
        x: column * 16,
        y: 0,
        w: 16,
        h: 16,
    }
}

impl Lake {
    fn new() -> Self {
        let table = ImageTable::new([("water.png", ImageInfo::new(32, 16))].into());
        let image = table.id("water.png").unwrap_or_else(|| panic!("no water"));
        let shown = |column| ClipFrame {
            show: water(column),
            ms: 250,
        };
        let mut motion = TileMotion::new();
        let clip = AnimationClip::new(vec![shown(0), shown(1)]);
        motion.insert(water(0), clip, TilePhase::Together);
        Self {
            image,
            motion,
            pressed: 0,
        }
    }
}

impl Screen<Toy> for Lake {
    fn name(&self) -> &'static str {
        "lake"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.pressed += u64::try_from(input.actions.len()).unwrap_or(u64::MAX);
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        for (x, y) in (0..8).flat_map(|x| (0..4).map(move |y| (x, y))) {
            let at = Pos::new(x, y);
            let shown = self.motion.picture(water(0), at, ctx.clock_ms());
            let dest = Rect::new(x * 16, y * 16, 16, 16);
            buf.add_sprite(Sprite::new(self.image, shown.into(), dest, Layer::Under));
        }
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

/// The lake, hashing the keys it was given and its clock.
fn lake() -> Start<Toy> {
    start_at(|| Box::new(Lake::new())).state_hash(|game| {
        let pressed = game.screen::<Lake>()?.pressed;
        Some(StateHash((game.ctx().clock_ms() << 8) | pressed))
    })
}

/// A frame of `events`, as long after the last as that one asked: the rate
/// it rests at.
fn paced(h: &mut Harness<Toy>, events: &[RawInputEvent]) -> Option<u16> {
    let fps = h.platform().rest().unwrap_or(60);
    h.frame(events, 1.0 / f32::from(fps));
    h.platform().rest()
}

#[test]
fn a_map_with_an_idle_clip_rests_takes_a_key_and_replays_the_same() {
    let mut h = recording(lake());
    let rests: Vec<_> = (0..130).map(|_| paced(&mut h, &[])).collect();
    let first = rests.iter().position(Option::is_some);
    assert!(first.is_some_and(|first| first < 62), "{rests:?}");
    assert!(
        rests
            .iter()
            .skip_while(|rest| rest.is_none())
            .all(|&rest| rest == Some(20)),
        "{rests:?}"
    );
    let key = [
        RawInputEvent::Down(Chord::plain(Key::F)),
        RawInputEvent::Up(Key::F),
    ];
    assert_eq!(paced(&mut h, &key), None, "the key's own frame is awake");
    assert_eq!(h.screen::<Lake>().map(|lake| lake.pressed), Some(1));
    let again: Vec<_> = (0..60).map(|_| paced(&mut h, &[])).collect();
    assert_eq!(again.iter().position(Option::is_some), Some(59));

    let text = record_of(&h).to_ron();
    let record = SessionRecord::from_ron(&text).unwrap_or_else(|e| panic!("{e}"));
    let mut played = playing(lake(), &record);
    let answer = played.play_all().clone();
    assert_eq!(answer.first_difference, None);
    assert_eq!(answer.frames, h.frame_count());
    assert_eq!(played.platform().rest(), Some(20), "the replay rests too");
}

/// Asked once, a game is kept awake until the platform takes it.
#[test]
fn keep_awake_holds_until_it_is_taken() {
    fn taken<G: GameData>(ctx: &mut Ctx<G>) -> [bool; 2] {
        [ctx.take_keep_awake(), ctx.take_keep_awake()]
    }
    let mut ctx = shuyi_ui::toy::ctx();
    assert_eq!(taken(&mut ctx), [false, false]);
    ctx.keep_awake();
    ctx.keep_awake();
    assert_eq!(taken(&mut ctx), [true, false]);
}

/// A key or a pointer press counts as held from its press to its release.
#[test]
fn a_game_holds_input_from_a_press_to_its_release() {
    let mut game = Game::new(
        shuyi_ui::toy::ctx(),
        Box::new(Lake::new()),
        GameHooks::default(),
    );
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
