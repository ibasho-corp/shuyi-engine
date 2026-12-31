//! A game whose sounds load while it runs: the player, over a backend whose
//! loads take thirty frames, behind `App` as a backend puts it there.

use alloc::borrow::Cow;
use core::future::{Future, ready};
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use shuyi_assets::audio::{Bytes, Files};
use shuyi_ui::audio::{AudioRequest, SoundId};

use super::*;
use crate::audio::Audio;
use crate::audio::player::{Backend, Player, PlayerDevice};

/// How many frames each load takes.
const FRAMES: u32 = 30;

/// A backend that logs its plays, and readies every file it is asked for in
/// [`FRAMES`] frames.
#[derive(Default)]
struct Slow {
    waited: u32,
    plays: Vec<(u32, String, bool)>,
}

impl Backend for Slow {
    type Sound = String;
    type Loading = ();
    type Playing = ();

    fn load_sound(&mut self, bytes: &[u8]) -> impl Future<Output = Result<String, String>> {
        ready(String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string()))
    }
    fn load_ahead(&mut self, _wanted: &[&str], _files: &Files<'_>) {
        self.waited += 1;
    }
    fn still_arriving(&mut self, _file: &str, _files: &Files<'_>) -> bool {
        self.waited < FRAMES
    }
    fn load_music(&mut self, _path: &str) {}
    fn poll_music(&mut self, (): &mut ()) -> Option<Result<String, String>> {
        None
    }
    fn length(&self, _sound: &String) -> Option<f64> {
        None
    }
    fn play(&mut self, sound: &String, _volume: f32, looped: bool) {
        self.plays.push((self.waited, sound.clone(), looped));
    }
    fn set_volume(&mut self, _sound: &String, _volume: f32) {}
    fn stop(&mut self, _sound: &String) {}
    fn set_playing_volume(&mut self, (): &(), _volume: f32) {}
    fn stop_playing(&mut self, (): ()) {}
}

/// The headless platform, its sound the player's over [`Slow`].
struct Sounding(HeadlessPlatform, PlayerDevice<Slow>);

impl Platform for Sounding {
    fn display(&self) -> DisplayInfo {
        self.0.display()
    }
    fn present(&mut self, frame: &Frame<'_>) {
        self.0.present(frame);
    }
    fn poll_input(&mut self, out: &mut Vec<RawInputEvent>) {
        self.0.poll_input(out);
    }
    fn system_events(&mut self, out: &mut Vec<SystemEvent>) {
        self.0.system_events(out);
    }
    fn storage(&mut self) -> Box<dyn Storage> {
        self.0.storage()
    }
    fn audio(&mut self) -> &mut dyn Audio {
        &mut self.1
    }
    fn text_input(&mut self) -> Option<&mut dyn TextInput> {
        None
    }
    fn facts(&self) -> PlatformFacts {
        self.0.facts()
    }
}

/// Every sound file holds its own name.
fn bytes(file: &str) -> Bytes {
    Some(Cow::Owned(file.as_bytes().to_vec()))
}

fn shown(file: &str) -> String {
    file.to_owned()
}

/// `future`'s value: nothing here waits.
fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a frame waited for a sound"),
    }
}

/// A screen that starts two loops and plays a click in its third frame, stops
/// one of the loops in its fifth, and draws the presses it has seen.
#[derive(Default)]
struct Early {
    frame: u32,
    presses: u32,
    stopped: Option<SoundId>,
}

impl Screen<Toy> for Early {
    fn name(&self) -> &'static str {
        "early"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.frame += 1;
        self.presses += u32::from(input.actions.contains(&Action::Confirm));
        if self.frame == 3 {
            ctx.audio.play_sound("click");
            ctx.audio.start_sound("hum");
            self.stopped = Some(ctx.audio.start_sound("hum"));
        }
        if let Some(id) = self.stopped.filter(|_| self.frame == 5) {
            ctx.audio.stop_sound(id, 0);
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let glyph = char::from_digit(self.presses, 10).unwrap_or('?');
        let white = Rgb::new(255, 255, 255);
        buf.set(0, 0, Cell::new(glyph, white, Rgb::new(0, 0, 0)));
    }
}

/// What a run of forty frames did: each frame's first cell and its sound
/// requests, and the backend's plays.
type Run = (
    Vec<(Option<char>, Vec<AudioRequest<toy::Voice>>)>,
    Vec<(u32, String, bool)>,
);

/// Forty frames with a key pressed in the second, the sounds loading between
/// them, or all loaded before the first.
fn run(loaded: bool) -> Run {
    let ctx = toy::ctx();
    let manifest = ctx.game.audio.clone();
    let game = Game::new(ctx, Box::new(Early::default()), GameHooks::default());
    let mut app = App::running(game);
    let mut p = Sounding(HeadlessPlatform::new(), PlayerDevice::new(Slow::default()));
    let files = Files::new(&bytes, &shown, &|_| false, "music");
    let (music, voice) = ("music".to_owned(), "voice".to_owned());
    let player = if loaded {
        now(Player::load(
            p.1.backend_mut(),
            manifest,
            &files,
            music,
            voice,
        ))
    } else {
        Player::unloaded(manifest, music, voice)
    };
    p.1.set_player(player);
    let mut frames = Vec::new();
    for frame in 1..=40 {
        if frame == 2 {
            p.0.push_input(&press(Key::F));
        }
        let _ = app.frame(&mut p, Millis(17 * frame));
        frames.push((shown_glyph(&p.0), app.audio().to_vec()));
        now(p.1.load_waiting(&files, 8));
    }
    (frames, core::mem::take(&mut p.1.backend_mut().plays))
}

#[test]
fn a_game_steps_and_takes_input_while_its_sounds_load() {
    let (frames, plays) = run(false);
    let shown: Vec<_> = frames.iter().map(|(cell, _)| *cell).collect();
    assert_eq!(shown[..3], [Some('0'), Some('1'), Some('1')]);
    // The click never plays, nor the loop stopped before it was loaded (the
    // toy's hum is a click that loops).
    assert_eq!(plays, [(FRAMES, "click.wav".to_owned(), true)]);
}

/// Nothing the game does or asks for sees the load.
#[test]
fn a_run_is_the_same_whatever_has_loaded() {
    let (loading, _) = run(false);
    let (loaded, plays) = run(true);
    assert_eq!(loading, loaded);
    assert_eq!(loading, run(false).0);
    assert_eq!(plays.len(), 3, "{plays:?}");
}
