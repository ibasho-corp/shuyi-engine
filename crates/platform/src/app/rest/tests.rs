//! The rule over quiet and changed frames, and `App` finding them: what
//! rests a game, what wakes it, and the rate its frames carry.

use alloc::rc::Rc;
use core::cell::{Cell as Shared, RefCell};

use proptest::prelude::*;
use shuyi_assets::anim::{AnimationClip, ClipFrame};
use shuyi_assets::image::{ImageId, ImageInfo, ImageRect, ImageTable};
use shuyi_assets::{ContentError, hot::Reload};
use shuyi_core::Pos;
use shuyi_ui::frame::Veil;
use shuyi_ui::frame::glyph_buffer::{Cell, Layer, Rect, Sprite};
use shuyi_ui::frame::painted::{Painted, PaintedId, PaintedTable};
use shuyi_ui::grid::{TileMotion, TilePhase};
use shuyi_ui::input::{Chord, Key};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{GameHooks, RawInputEvent};

use super::super::{App, Card, Millis, Phase, Start, SystemEvent};
use super::*;
use crate::headless::HeadlessPlatform;

/// What a [`Scene`] shows, set from outside.
#[derive(Default)]
struct Controls {
    /// Its first cell's glyph changes each time this many milliseconds pass.
    every_ms: Shared<Option<u64>>,
    /// Its water plays.
    water: Shared<bool>,
    awake: Shared<bool>,
    /// The frame's first cell, put there by hand.
    glyph: Shared<Option<char>>,
    veil: Shared<Option<Veil>>,
    /// The frame's pictures, put there by hand.
    pictures: RefCell<PaintedTable>,
}

struct Scene {
    controls: Rc<Controls>,
    image: ImageId,
    motion: TileMotion,
}

/// The rectangle of the water's picture `column` across.
fn water(column: u32) -> ImageRect {
    ImageRect {
        x: column * 16,
        y: 0,
        w: 16,
        h: 16,
    }
}

impl Screen<Toy> for Scene {
    fn name(&self) -> &'static str {
        "scene"
    }

    fn update(&mut self, ctx: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        if self.controls.awake.get() {
            ctx.keep_awake();
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
        let turn = |every: u64| {
            let nth = usize::try_from(ctx.clock_ms() / every % 26).unwrap_or(0);
            ('a'..='z').nth(nth).unwrap_or('?')
        };
        let glyph = self.controls.every_ms.get().map(turn);
        if let Some(glyph) = glyph.or(self.controls.glyph.get()) {
            buf.set(0, 0, Cell::new(glyph, white, black));
        }
        if let Some(veil) = self.controls.veil.get() {
            buf.set_veil(Some(veil));
        }
        buf.pictures_mut()
            .clone_from(&self.controls.pictures.borrow());
        if self.controls.water.get() {
            for (x, y) in (0..8).flat_map(|x| (0..4).map(move |y| (x, y))) {
                let shown = self
                    .motion
                    .picture(water(0), Pos::new(x, y), ctx.clock_ms());
                let dest = Rect::new(x * 16, y * 16, 16, 16);
                buf.add_sprite(Sprite::new(self.image, shown.into(), dest, Layer::Under));
            }
        }
    }
}

/// A scene driven as a backend that paces drives it: each frame comes as
/// long after the last as that one asked.
struct Run {
    app: App<Toy>,
    platform: HeadlessPlatform,
    controls: Rc<Controls>,
    now: f64,
    /// The frames a second while it isn't at rest.
    fps: u16,
}

impl Run {
    fn new(policy: Rest) -> Self {
        let table = ImageTable::new([("water.png", ImageInfo::new(32, 16))].into());
        let image = table.id("water.png").unwrap_or_else(|| panic!("no water"));
        let frames = vec![
            ClipFrame {
                show: water(0),
                ms: 250,
            },
            ClipFrame {
                show: water(1),
                ms: 250,
            },
        ];
        let mut motion = TileMotion::new();
        motion.insert(water(0), AnimationClip::new(frames), TilePhase::Together);
        let controls = Rc::new(Controls::default());
        let scene = Scene {
            controls: Rc::clone(&controls),
            image,
            motion,
        };
        let game = Game::new(toy::ctx(), Box::new(scene), GameHooks::default());
        let mut app = App::running(game);
        app.resting = Resting::new(policy);
        Self {
            app,
            platform: HeadlessPlatform::new(),
            controls,
            now: 0.0,
            fps: 60,
        }
    }

    /// One frame: the rate it rests at.
    fn frame(&mut self) -> Option<u16> {
        self.now += 1.0 / f64::from(self.platform.rest().unwrap_or(self.fps));
        let _ = self
            .app
            .frame(&mut self.platform, Millis::from_secs_f64(self.now));
        self.platform.rest()
    }

    fn set_cap(&mut self, cap: FrameCap) {
        let game = self.app.game_mut().unwrap_or_else(|| panic!("no game"));
        let _ = game.ctx_mut().request_frame_cap(cap);
    }

    fn frames(&mut self, count: usize) -> Vec<Option<u16>> {
        (0..count).map(|_| self.frame()).collect()
    }

    /// The frames until one rests, which is the first of them that does.
    fn until_rest(&mut self) -> usize {
        (1..=3000)
            .find(|_| self.frame().is_some())
            .unwrap_or_else(|| panic!("never rests"))
    }
}

#[test]
fn a_still_game_rests_from_its_set_frame_on() {
    let mut run = Run::new(Rest::DEFAULT);
    assert_eq!(run.until_rest(), 60);
    assert_eq!(run.frames(200), [Some(20); 200]);
    let mut run = Run::new(Rest::new(30).with_after_frames(7));
    // One change, the first frame's, in 7 × 30 ÷ 60 ÷ 2.
    assert_eq!(run.until_rest(), 7);
    assert_eq!(run.platform.rest(), Some(30));
}

#[test]
fn a_policy_of_never_never_rests() {
    let mut run = Run::new(Rest::NEVER);
    assert_eq!(run.frames(200), [None; 200]);
}

impl Run {
    /// One frame: whether it says it repeats the last.
    fn repeats(&mut self) -> bool {
        self.frame();
        self.platform.repeats()
    }

    fn pictures(&self, change: impl FnOnce(&mut PaintedTable)) {
        change(&mut self.controls.pictures.borrow_mut());
    }
}

/// At rest or not, and whether the game may rest at all.
#[test]
fn a_frame_with_the_last_ones_picture_says_it_repeats_it() {
    for policy in [Rest::DEFAULT, Rest::NEVER] {
        let mut run = Run::new(policy);
        assert!(!run.repeats(), "the first");
        assert!((0..200).all(|_| run.repeats()), "{policy:?}");
        run.controls.glyph.set(Some('x'));
        assert!(!run.repeats(), "another cell");
        assert!(run.repeats());
        // Input alone changes no pixel.
        run.platform
            .push_input(&[RawInputEvent::PointerMoved { x: 9, y: 9 }]);
        assert!(run.repeats());
        let veil = Veil::new(Rgb::new(0, 0, 0), 9);
        run.controls.veil.set(Some(veil));
        assert!(!run.repeats(), "a veil");
        assert!(run.repeats());
        run.controls.every_ms.set(Some(10));
        assert!((0..20).all(|_| !run.repeats()), "motion");
    }
}

/// A picture written over whole brings its own revision, so its revision
/// alone could hide its new pixels.
#[test]
fn another_picture_at_the_same_revision_doesnt_repeat() {
    const ID: PaintedId = PaintedId::new("plasma");
    let picture = |value: u8| {
        let mut picture = Painted::rgba(4, 4);
        picture.pixels_mut().fill(value);
        picture
    };
    let mut run = Run::new(Rest::NEVER);
    run.repeats();
    run.pictures(|table| _ = table.insert(ID, picture(1)));
    assert!(!run.repeats(), "put in");
    assert!(run.repeats());
    run.pictures(|table| {
        let held = table.get_mut(ID).unwrap_or_else(|| panic!("put in"));
        let old = held.revision();
        *held = picture(2);
        assert_eq!(held.revision(), old);
    });
    assert!(!run.repeats(), "other pixels at the same revision");
    assert!(run.repeats());
    run.pictures(|table| _ = table.remove(ID));
    assert!(!run.repeats(), "taken out");
}

/// A file read again may be a font or a picture at the same place.
#[test]
fn a_reload_doesnt_repeat() {
    let mut run = Run::new(Rest::NEVER);
    run.repeats();
    assert!(run.repeats());
    let layer =
        shuyi_assets::Layer::owned("files".to_owned(), [].into()).unwrap_or_else(|e| panic!("{e}"));
    run.platform.change_file(layer, "map.txt", Vec::new());
    assert!(!run.repeats());
    assert!(run.repeats());
}

#[test]
fn a_game_paused_without_focus_quit_or_shown_again_repeats_its_frame() {
    let mut run = Run::new(Rest::NEVER);
    run.controls.every_ms.set(Some(10));
    run.app
        .set_background(shuyi_ui::settings::Background::KEEP_RUNNING.paused());
    assert!(!run.repeats());
    run.app.present_again(&mut run.platform);
    assert!(run.platform.repeats(), "shown again");
    assert!(!run.repeats(), "it moves");
    run.platform.push_system(SystemEvent::FocusLost);
    assert!((0..5).all(|_| run.repeats()), "paused");
    run.platform.push_system(SystemEvent::FocusGained);
    run.frame(); // The clock starts again: no time passed in it.
    assert!(!run.repeats(), "it moves on");
    run.platform.push_system(SystemEvent::QuitRequested);
    assert!((0..5).all(|_| run.repeats()), "quit");
}

/// Rests a run, disturbs it with `wake` for one frame, and counts the frames
/// to the next rest.
#[track_caller]
fn wakes(what: &str, wake: impl FnOnce(&mut Run)) {
    let mut run = Run::new(Rest::DEFAULT);
    run.until_rest();
    run.frames(5);
    wake(&mut run);
    assert_eq!(run.frame(), None, "{what} ends the rest on its frame");
    assert_eq!(run.until_rest(), 60, "{what} starts the count again");
}

#[test]
fn what_is_no_quiet_frame_ends_the_rest_and_starts_the_count_again() {
    wakes("a key", |run| {
        let events = [
            RawInputEvent::Down(Chord::plain(Key::F)),
            RawInputEvent::Up(Key::F),
        ];
        run.platform.push_input(&events);
    });
    wakes("the mouse", |run| {
        let moved = RawInputEvent::PointerMoved { x: 9, y: 9 };
        run.platform.push_input(&[moved]);
    });
    for event in [
        SystemEvent::FocusLost,
        SystemEvent::FocusGained,
        SystemEvent::LowBattery,
        SystemEvent::ToggleFullscreen,
    ] {
        wakes(&format!("{event:?}"), |run| run.platform.push_system(event));
    }
    wakes("a call of keep_awake", |run| {
        if let Some(game) = run.app.game_mut() {
            game.ctx_mut().keep_awake();
        }
    });
    wakes("the debug view", |run| {
        if let Some(game) = run.app.game_mut() {
            game.ctx_mut().debug_view.set("hits", true);
        }
    });
    wakes("a reload's error", |run| {
        if let Some(game) = run.app.game_mut() {
            let broken = Reload::Failed(vec![ContentError::new("map.txt", "broken")]);
            game.ctx_mut().note_reload("map", &broken);
        }
    });
    wakes("the fullscreen setting", |run| {
        if let Some(game) = run.app.game_mut() {
            let _ = game
                .ctx_mut()
                .change_settings(|s| s.fullscreen = !s.fullscreen);
        }
    });
    wakes("a reload", |run| {
        let layer = shuyi_assets::Layer::owned("files".to_owned(), [].into())
            .unwrap_or_else(|e| panic!("{e}"));
        run.platform.change_file(layer, "map.txt", Vec::new());
    });
}

/// A key held gives no event of its own, and its repeats may move a cursor a
/// few times a second: the game stays awake until it is let go.
#[test]
fn a_key_or_the_pointer_held_keeps_the_game_awake() {
    let moved = RawInputEvent::PointerMoved { x: 9, y: 9 };
    for (down, up) in [
        (
            vec![RawInputEvent::Down(Chord::plain(Key::F))],
            RawInputEvent::Up(Key::F),
        ),
        (
            vec![moved, RawInputEvent::PointerDown],
            RawInputEvent::PointerUp,
        ),
    ] {
        let mut run = Run::new(Rest::DEFAULT);
        run.until_rest();
        run.platform.push_input(&down);
        assert_eq!(run.frames(200), [None; 200]);
        run.platform.push_input(&[up]);
        assert_eq!(run.frame(), None);
        assert_eq!(run.until_rest(), 60);
    }
}

#[test]
fn a_changed_picture_wakes_the_game_only_by_its_third_frame_in_a_row() {
    let mut run = Run::new(Rest::DEFAULT);
    run.until_rest();
    run.controls.glyph.set(Some('x'));
    assert_eq!(run.frames(5), [Some(20); 5], "one cell, once");
    for glyph in ['a', 'b'] {
        run.controls.glyph.set(Some(glyph));
        assert_eq!(run.frame(), Some(20));
    }
    assert_eq!(run.frame(), Some(20), "a still frame breaks the row");
    for (glyph, rest) in [('c', Some(20)), ('d', Some(20)), ('e', None)] {
        run.controls.glyph.set(Some(glyph));
        assert_eq!(run.frame(), rest, "{glyph}");
    }
    assert_eq!(run.until_rest(), 60, "the count starts again");
}

/// No pictures.
static IMAGES: ImageTable = ImageTable::new(alloc::collections::BTreeMap::new());

/// The background and the look are part of the picture.
#[test]
fn a_changed_background_or_look_counts_as_a_changed_picture() {
    let mut run = Run::new(Rest::DEFAULT);
    let font = || shuyi_assets::font::FontAtlasDef::new(0, 0, [].into(), 0);
    let fonts: &'static [_; 2] = Box::leak(Box::new([font(), font()]));
    let ids = fonts
        .each_ref()
        .map(|font| look_id(&Look::new(font, &IMAGES)));
    assert_ne!(ids[0], ids[1]);
    assert_eq!(ids[0], look_id(&Look::new(&fonts[0], &IMAGES)));

    run.frame();
    let changed = |run: &mut Run| {
        let Phase::Running(game) = &run.app.phase else {
            panic!("not running");
        };
        run.app.resting.compare(game, None)
    };
    assert_eq!(changed(&mut run), (true, false));
    for tamper in [
        (|shown: &mut Shown| shown.background = Rgb::new(1, 2, 3)) as fn(&mut Shown),
        |shown| shown.look = Some([1; 5]),
    ] {
        if let Some(last) = &mut run.app.resting.last {
            tamper(last);
        }
        assert_eq!(changed(&mut run), (true, true));
        assert_eq!(changed(&mut run), (true, false), "kept for the next");
    }
}

#[test]
fn a_map_whose_water_moves_four_times_a_second_rests_and_stays_so() {
    let mut run = Run::new(Rest::DEFAULT);
    run.controls.water.set(true);
    assert_eq!(run.until_rest(), 60);
    // Ten seconds.
    assert_eq!(run.frames(200), [Some(20); 200]);
}

#[test]
fn a_walk_never_rests_and_one_that_starts_by_itself_wakes_the_game() {
    let mut run = Run::new(Rest::DEFAULT);
    run.controls.every_ms.set(Some(10));
    assert_eq!(run.frames(300), [None; 300]);
    run.controls.every_ms.set(None);
    run.until_rest();
    run.controls.every_ms.set(Some(10));
    assert_eq!(run.frames(3), [Some(20), Some(20), None]);
    assert_eq!(run.frames(300), [None; 300]);
}

#[test]
fn a_clip_of_twenty_frames_a_second_never_rests() {
    let mut run = Run::new(Rest::DEFAULT);
    run.controls.every_ms.set(Some(50));
    assert_eq!(run.frames(600), [None; 600]);
}

/// With no cap a display of 144 frames a second, or a machine of 1,000,
/// changes neither how long a game is left alone nor what counts as moving.
#[test]
fn with_no_cap_a_rest_takes_as_long_at_any_rate() {
    for fps in [60, 144, 1000] {
        let mut run = Run::new(Rest::DEFAULT);
        run.fps = fps;
        run.set_cap(FrameCap::Off);
        run.controls.every_ms.set(Some(50));
        assert_eq!(run.frames(3000), vec![None; 3000], "{fps}");
        run.controls.every_ms.set(None);
        let mut run = Run::new(Rest::DEFAULT);
        run.fps = fps;
        run.set_cap(FrameCap::Off);
        run.until_rest();
        assert!((0.95..1.1).contains(&run.now), "{fps}: {}", run.now);
    }
}

/// A frame shown again rests no faster than a cap set since.
#[test]
fn a_frame_shown_again_rests_under_the_cap_of_now() {
    let mut run = Run::new(Rest::DEFAULT);
    run.until_rest();
    run.set_cap(FrameCap::Fps(15));
    run.app.present_again(&mut run.platform);
    assert_eq!(run.platform.rest(), Some(15));
}

#[test]
fn a_game_left_alone_slows_though_it_moves_until_the_next_input() {
    let policy = Rest::DEFAULT.with_idle(Duration::from_secs(30), 30);
    let mut run = Run::new(policy);
    run.controls.every_ms.set(Some(10));
    // The first frame counts no time.
    let alone = run.until_rest();
    assert!(alone.abs_diff(30 * 60 + 1) <= 1, "{alone}");
    assert_eq!(run.frames(60), [Some(30); 60]);
    run.platform
        .push_input(&[RawInputEvent::PointerMoved { x: 9, y: 9 }]);
    assert_eq!(run.frame(), None);
    assert_eq!(run.frames(1700), [None; 1700]);
    // The lower of the two rates holds: the rest's, once it is still.
    run.controls.every_ms.set(None);
    let rates = run.frames(400);
    assert!(rates[200..].iter().all(|&r| r == Some(20)), "{rates:?}");
    // Kept awake, and without the second rate, it never slows.
    let mut run = Run::new(policy);
    run.controls.every_ms.set(Some(10));
    run.controls.awake.set(true);
    assert!(run.frames(2000).iter().all(Option::is_none));
    let mut run = Run::new(Rest::DEFAULT);
    run.controls.every_ms.set(Some(10));
    assert!(run.frames(2000).iter().all(Option::is_none));
}

/// A game that only idles still compares nothing it doesn't need to: it
/// rests at no other time.
#[test]
fn a_game_with_only_the_second_rate_slows_only_once_left_alone() {
    let policy = Rest::NEVER.with_idle(Duration::from_secs(2), 24);
    let mut run = Run::new(policy);
    assert!(run.until_rest().abs_diff(121) <= 1);
    assert_eq!(run.platform.rest(), Some(24));
}

#[test]
fn a_rate_over_the_cap_is_the_cap() {
    let mut run = Run::new(Rest::new(100));
    run.until_rest();
    assert_eq!(run.platform.rest(), Some(60));
    let mut run = Run::new(Rest::new(3));
    run.until_rest();
    assert_eq!(run.platform.rest(), Some(15));
}

/// While it loads a game never rests, and after it the count starts.
#[test]
fn a_load_never_rests_and_a_failed_ones_errors_do() {
    let mut loading = 0;
    let start: Start<Toy> = Start::in_steps(
        Card::text("Toy"),
        |_| panic!("no game to look at"),
        move |_| {
            move || {
                loading += 1;
                if loading < 100 {
                    super::super::Progress::Wait
                } else {
                    super::super::Progress::done(Err("broken".to_owned()))
                }
            }
        },
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let frame = |app: &mut App<Toy>, p: &mut HeadlessPlatform, n: u64| {
        let _ = app.frame(p, Millis(n * 16));
        p.rest()
    };
    let rests: Vec<_> = (0..170).map(|n| frame(&mut app, &mut p, n)).collect();
    let first = rests.iter().position(Option::is_some);
    // The card's frame, a hundred of the load, then 60 of the errors.
    assert_eq!(first, Some(160));
    // Shown again, they rest too.
    let mut again = HeadlessPlatform::new();
    app.present_again(&mut again);
    assert_eq!(again.rest(), Some(20));
    p.push_input(&[RawInputEvent::PointerMoved { x: 1, y: 1 }]);
    assert_eq!(frame(&mut app, &mut p, 170), None);
}

#[test]
fn paused_without_focus_or_quit_a_game_rests_and_shows_it_again_so() {
    let mut run = Run::new(Rest::DEFAULT);
    run.app
        .set_background(shuyi_ui::settings::Background::KEEP_RUNNING.paused());
    run.platform.push_system(SystemEvent::FocusLost);
    assert_eq!(run.frame(), None);
    assert_eq!(run.until_rest(), 60);
    run.app.present_again(&mut run.platform);
    assert_eq!(run.platform.rest(), Some(20));
    run.platform.push_system(SystemEvent::FocusGained);
    assert_eq!(run.frame(), None);
    run.platform.push_system(SystemEvent::QuitRequested);
    assert_eq!(run.frame(), None);
    assert_eq!(run.until_rest(), 60);
}

/// A window without focus rests too, never over the background's cap,
/// running or paused, and input ends the rest alone.
#[test]
fn without_the_focus_a_rest_is_held_to_the_lower_cap() {
    use shuyi_ui::settings::Background;
    for (cap, rest) in [(FrameCap::Fps(30), 20), (FrameCap::Fps(15), 15)] {
        let running = Background::KEEP_RUNNING.with_frame_cap(cap);
        for policy in [running, running.paused()] {
            let mut run = Run::new(Rest::DEFAULT);
            run.app.set_background(policy);
            run.until_rest();
            assert_eq!(run.platform.rest(), Some(20));
            run.platform.push_system(SystemEvent::FocusLost);
            assert_eq!(run.frame(), None);
            assert_eq!(run.until_rest(), 60);
            assert_eq!(run.platform.rest(), Some(rest), "{policy:?}");
            assert_eq!(run.platform.background_cap(), Some(cap));
            let moved = RawInputEvent::PointerMoved { x: 1, y: 1 };
            run.platform.push_input(&[moved]);
            assert_eq!(run.frame(), None);
            assert_eq!(run.platform.background_cap(), Some(cap));
        }
    }
}

/// A picture that changes in 15 of 60 frames may rest where the background
/// shows 30 a second, and not where the player's 60 holds.
#[test]
fn the_changes_a_rest_allows_are_counted_at_the_lower_cap() {
    use shuyi_ui::settings::Background;
    let rests = |background: Background| {
        let mut run = Run::new(Rest::DEFAULT);
        run.app.set_background(background);
        run.platform.push_system(SystemEvent::FocusLost);
        run.frame();
        (0..120u32).any(|n| {
            let glyph = if n / 4 % 2 == 0 { 'a' } else { 'b' };
            run.controls.glyph.set(Some(glyph));
            run.frame().is_some()
        })
    };
    let keep = Background::KEEP_RUNNING;
    assert!(rests(keep.with_frame_cap(FrameCap::Fps(30))));
    assert!(!rests(keep));
}

#[test]
fn the_lower_cap_holds_and_off_is_no_limit() {
    let (off, c30, c60) = (FrameCap::Off, FrameCap::Fps(30), FrameCap::Fps(60));
    assert_eq!(lower(c60, Some(c30)), c30);
    assert_eq!(lower(c30, Some(c60)), c30);
    assert_eq!(lower(off, Some(c30)), c30);
    assert_eq!(lower(c30, Some(off)), c30);
    assert_eq!(lower(off, None), off);
}

#[test]
fn a_rest_allows_half_as_many_changes_as_it_shows_frames() {
    assert_eq!(most_changes(60, 20, FrameCap::Fps(60)), 10);
    assert_eq!(most_changes(60, 20, FrameCap::Fps(30)), 20);
    assert_eq!(most_changes(60, 20, FrameCap::Off), 10);
    assert_eq!(most_changes(60, 20, FrameCap::Fps(120)), 5);
}

/// `frames` (quiet, changed) as the rule reads them, from the last wake on
/// each time: whether each is at rest.
fn by_the_rule(frames: &[(bool, bool)], after: usize, limit: usize) -> Vec<bool> {
    let mut rests = Vec::new();
    // The first frame since the last wake, and the first at rest.
    let (mut since, mut rest_from) = (0, None);
    for now in 0..frames.len() {
        let wakes = !frames[now].0
            || rest_from
                .is_some_and(|from| now >= from + 3 && frames[now - 2..=now].iter().all(|f| f.1));
        if wakes {
            (since, rest_from) = (now + 1, None);
        } else if rest_from.is_none() && now + 1 >= since + after {
            let changed = frames[now + 1 - after..=now].iter().filter(|f| f.1).count();
            if changed <= limit {
                rest_from = Some(now);
            }
        }
        rests.push(rest_from.is_some());
    }
    rests
}

proptest! {
    #[test]
    fn a_rest_starts_and_ends_exactly_as_the_rule_says(
        frames in prop::collection::vec((prop::bool::weighted(0.97), prop::bool::weighted(0.4)), 0..400),
        after in 1_u16..12,
        limit in 0_usize..6,
    ) {
        let mut counter = Counter::default();
        let rests: Vec<bool> = frames
            .iter()
            .map(|&(quiet, changed)| counter.frame(quiet, changed, WHOLE_FRAME, after, limit))
            .collect();
        prop_assert_eq!(rests, by_the_rule(&frames, usize::from(after), limit));
    }
}
