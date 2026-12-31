//! The link's server on the toy game, on the headless backend: the wire's
//! lines, the hello, a play matching the Harness's (`Script::play`), an
//! action by name, the log by number, the frames' records by number with a
//! heap snapshot, the picture, and the waits.

use alloc::collections::BTreeMap;

use proptest::prelude::*;
use shuyi_ui::input::{Button, ButtonChord, Chord, Key};
use shuyi_ui::log::{LogCategory, LogLevel, LogLine};
use shuyi_ui::perf::PerfClock;
use shuyi_ui::toy::{self, Toy};
use shuyi_ui::{Game, GameData};

use super::*;
use crate::harness::{FRAME_DT, Harness};
use crate::headless::HeadlessPlatform;
use crate::script::{Press, Script, press_for};
use crate::{Card, Look, Start, SystemEvent};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

/// A build of `app` on the headless backend with a server attached.
struct Build<G: GameData> {
    app: App<G>,
    platform: HeadlessPlatform,
    server: Server,
    /// Every answer sent, in order.
    sent: Vec<String>,
    /// The input the server gave each frame, in order.
    inputs: Vec<Vec<RawInputEvent>>,
}

impl<G: GameData> Build<G> {
    fn new(app: App<G>) -> Self {
        let mut build = Self {
            app,
            platform: HeadlessPlatform::new(),
            server: Server::new(TOKEN.to_owned(), "Toy".to_owned()),
            sent: Vec::new(),
            inputs: Vec::new(),
        };
        let hello = build.send(&hello(VERSION));
        assert!(matches!(hello, Handled::Answer(_)), "{hello:?}");
        build.sent.clear();
        build
    }

    /// Hands the server `request`, keeping an answer it gives now.
    fn send(&mut self, request: &str) -> Handled {
        let handled = self.server.handle(request, &self.app);
        if let Handled::Answer(answer) = &handled {
            self.sent.push(answer.clone());
        }
        handled
    }

    /// Runs one frame as a backend does: the server's input after the
    /// devices' (none), the frame, then the answers due.
    fn frame(&mut self) {
        let mut events = Vec::new();
        self.server.input(&self.app, &mut events);
        self.platform.push_input(&events);
        self.inputs.push(events);
        let _ = self.app.frame_after(&mut self.platform, FRAME_DT);
        let due = self.server.after_frame(&self.app);
        self.sent.extend(due);
    }

    /// Runs frames until an answer is sent (at most `MAX_FRAMES`), and
    /// takes it.
    fn answer(&mut self) -> Answer {
        for _ in 0..crate::harness::MAX_FRAMES {
            if !self.sent.is_empty() {
                return Answer::from_line(&self.sent.remove(0)).unwrap();
            }
            self.frame();
        }
        panic!("no answer");
    }

    /// Plays `steps` and waits for their answer.
    fn play(&mut self, steps: Vec<Step>) -> Answer {
        let _ = self.send(&Request::Play { steps }.to_line());
        self.answer()
    }

    fn game(&self) -> &Game<G> {
        self.app.game().unwrap()
    }
}

/// The toy game running as the Harness runs it: its screens get only the
/// actions they declare.
fn toy_build() -> Build<Toy> {
    build_of(toy::game())
}

/// `game` running as the Harness runs it.
fn build_of(mut game: Game<Toy>) -> Build<Toy> {
    game.guard_actions(true);
    Build::new(App::running(game))
}

fn hello(link: u32) -> String {
    Request::Hello {
        token: TOKEN.to_owned(),
        link,
    }
    .to_line()
}

fn keys(script: &str) -> Step {
    Step::Keys(script.to_owned())
}

fn pad(script: &str) -> Step {
    Step::Pad(script.to_owned())
}

fn act(name: &str) -> Step {
    Step::Act(name.to_owned())
}

/// A wait of `frames` frames, in seconds.
fn wait(frames: u32) -> Step {
    #[allow(clippy::cast_precision_loss)] // a few frames
    Step::Wait(frames as f32 / 60.0)
}

/// The link's input goes where a player's goes, so a session record holds
/// it.
#[test]
fn a_key_sent_over_the_link_is_in_the_session_record() {
    let mut build = toy_build();
    assert!(build.app.record());
    let _ = build.send(
        &Request::Play {
            steps: vec![keys("f")],
        }
        .to_line(),
    );
    for frame in 0..2 {
        let mut events = Vec::new();
        build.server.input(&build.app, &mut events);
        build.platform.push_input(&events);
        let _ = build.app.frame(&mut build.platform, crate::Millis(frame));
        let _ = build.server.after_frame(&build.app);
    }
    let record = build.app.take_session().unwrap();
    assert_eq!(
        record.frames[0].input,
        [RawInputEvent::Down(Chord::plain(Key::F))]
    );
    assert_eq!(record.frames[1].input, [RawInputEvent::Up(Key::F)]);
    assert!(!record.truncated);
}

#[test]
fn requests_and_answers_are_one_json_object_a_line() {
    let requests = [
        Request::Hello {
            token: "t".into(),
            link: 1,
        },
        Request::Status,
        Request::Frame,
        Request::Screenshot,
        Request::Play {
            steps: vec![
                keys("f Up"),
                pad("South+East"),
                act("Confirm"),
                Step::Wait(0.5),
            ],
        },
        Request::Log { since: 7 },
        Request::Perf {
            since: 9,
            max: 30,
            snapshot: true,
        },
    ];
    for request in requests {
        let line = request.to_line();
        assert!(!line.contains('\n'), "{line}");
        assert_eq!(serde_json::from_str::<Request>(&line).unwrap(), request);
    }
    assert_eq!(
        Request::Play {
            steps: vec![keys("f"), Step::Wait(0.5), act("Cancel")]
        }
        .to_line(),
        r#"{"op":"play","steps":[{"keys":"f"},{"wait":0.5},{"act":"Cancel"}]}"#
    );
    let read = |line: &str| serde_json::from_str::<Request>(line);
    assert_eq!(read(r#"{"op":"log"}"#).unwrap(), Request::Log { since: 0 });
    assert_eq!(read(r#"{"op":"status"}"#).unwrap(), Request::Status);
    assert_eq!(
        read(r#"{"op":"perf"}"#).unwrap(),
        Request::Perf {
            since: 0,
            max: PERF_MAX,
            snapshot: false
        }
    );
    assert!(read(r#"{"op":"perf","since":-1}"#).is_err());
    assert!(read(r#"{"op":"hello","token":"t","link":1,"more":2}"#).is_err());
    assert!(read(r#"{"op":"reset"}"#).is_err());

    let answers = [
        Answer::Hello {
            link: 1,
            game: "Toy".into(),
        },
        Answer::Status(Status::of(&App::running(toy::game()))),
        Answer::Frame {
            frame: "ab\n".into(),
            limit: None,
        },
        Answer::Screenshot(Screenshot {
            png: "cG5n".into(),
            width: 2,
            height: 1,
            limit: Some("why".into()),
        }),
        Answer::Played(Played {
            frames: 4,
            waited_loading: true,
            waited_suspended: false,
        }),
        Answer::Log(log(&LogRing::new(2), 0)),
        Answer::Perf(PerfAnswer {
            records: vec![FrameRecord::new(3)],
            next: 3,
            dropped: 2,
            measured: true,
            frames: 3,
            snapshot: Some(HeapSnapshot::new(4096, Vec::new()).with_peak_bytes(8192)),
        }),
        Answer::Error { error: "no".into() },
        Answer::Busy,
    ];
    for answer in answers {
        let line = answer.to_line();
        assert!(!line.contains('\n'), "{line}");
        assert_eq!(Answer::from_line(&format!("{line}\n")).unwrap(), answer);
    }
    assert_eq!(Answer::Busy.to_line(), r#"{"answer":"busy"}"#);
    assert!(Answer::from_line("GET / HTTP/1.1").is_err());
}

#[test]
fn base64_is_rfc_4648s() {
    // RFC 4648 §10's test vectors: "foobar"'s first 0 to 6 letters.
    let encoded = [
        "", "Zg==", "Zm8=", "Zm9v", "Zm9vYg==", "Zm9vYmE=", "Zm9vYmFy",
    ];
    for (n, encoded) in encoded.into_iter().enumerate() {
        let plain = &"foobar"[..n];
        assert_eq!(base64::encode(plain.as_bytes()), encoded);
        assert_eq!(base64::decode(encoded).unwrap(), plain.as_bytes());
    }
    let all: Vec<u8> = (0..=255).collect();
    assert_eq!(base64::decode(&base64::encode(&all)).unwrap(), all);
    for bad in ["Zg=", "Z===", "Zg==Zm9v", "Zm9*", "Zm 9"] {
        assert!(base64::decode(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_first_line_must_be_a_hello_with_the_token_or_the_link_closes() {
    let app = App::running(toy::game());
    let server = || Server::new(TOKEN.to_owned(), "Toy".to_owned());
    let wrong = Request::Hello {
        token: "fedcba9876543210fedcba9876543210".into(),
        link: VERSION,
    }
    .to_line();
    let long = format!("{}{}", hello(VERSION), " ".repeat(MAX_LINE));
    for first in [
        wrong.as_str(),
        "GET / HTTP/1.1",
        "POST /rpc HTTP/1.1",
        r#"{"op":"status"}"#,
        "",
        long.as_str(),
    ] {
        let mut s = server();
        assert_eq!(s.handle(first, &app), Handled::Close(None), "{first:.40}");
    }
    // The right token and another version: the build's hello, then closed.
    let mut s = server();
    let Handled::Close(Some(line)) = s.handle(&hello(VERSION + 1), &app) else {
        panic!("not closed");
    };
    let built = Answer::Hello {
        link: VERSION,
        game: "Toy".into(),
    };
    assert_eq!(Answer::from_line(&line).unwrap(), built);
    // The right token and version: the hello's answer, then requests.
    let mut s = server();
    assert_eq!(
        s.handle(&hello(VERSION), &app),
        Handled::Answer(built.to_line())
    );
    let Handled::Answer(again) = s.handle(&hello(VERSION), &app) else {
        panic!("a second hello closed the link");
    };
    assert!(matches!(
        Answer::from_line(&again),
        Ok(Answer::Error { .. })
    ));
    let Handled::Answer(junk) = s.handle("not json", &app) else {
        panic!("junk after the hello closed the link");
    };
    assert!(matches!(Answer::from_line(&junk), Ok(Answer::Error { .. })));
    assert_eq!(s.handle(&long, &app), Handled::Close(None));
}

/// The bridge's `detached` drops the client's play and the requests behind
/// it, and the server waits for a new hello, as a native listener's new
/// server does.
#[test]
fn detached_makes_the_server_wait_for_a_new_hello() {
    let mut b = toy_build();
    let play = Request::Play {
        steps: vec![keys("f f f"), wait(30)],
    };
    assert_eq!(b.send(&play.to_line()), Handled::Later);
    assert_eq!(b.send(&Request::Status.to_line()), Handled::Later);
    let detached = Request::Detached.to_line();
    assert_eq!(detached, r#"{"op":"detached"}"#);
    assert_eq!(b.send(&detached), Handled::Detached);
    for _ in 0..40 {
        b.frame();
    }
    assert_eq!(b.sent, Vec::<String>::new(), "the old client's answers");
    assert!(b.inputs.iter().all(Vec::is_empty), "the play went on");
    // A request is no hello: it closes the next client.
    assert_eq!(b.send(&Request::Status.to_line()), Handled::Close(None));
    let mut b = toy_build();
    let _ = b.send(&detached);
    assert!(matches!(b.send(&hello(VERSION)), Handled::Answer(_)));
    assert!(matches!(
        b.send(&Request::Status.to_line()),
        Handled::Answer(_)
    ));
    // Before any hello, it changes nothing.
    let app = App::running(toy::game());
    let mut s = Server::new(TOKEN.to_owned(), "Toy".to_owned());
    assert_eq!(s.handle(&detached, &app), Handled::Detached);
    assert!(matches!(
        s.handle(&hello(VERSION), &app),
        Handled::Answer(_)
    ));
}

/// The page's own messages round-trip as JSON, tagged by `page`, and an
/// answer line is none of them.
#[test]
fn a_pages_messages_are_tagged_by_page_and_answers_are_not_ones() {
    let hello = Page::Hello {
        token: TOKEN.to_owned(),
        link: VERSION,
        game: "Toy".to_owned(),
    };
    let line = hello.to_line();
    assert_eq!(
        line,
        format!(r#"{{"page":"hello","token":"{TOKEN}","link":{VERSION},"game":"Toy"}}"#)
    );
    assert_eq!(Page::from_line(&line), Some(hello));
    assert_eq!(Page::Close.to_line(), r#"{"page":"close"}"#);
    assert_eq!(Page::Detached.to_line(), r#"{"page":"detached"}"#);
    assert_eq!(Page::from_line("{\"page\":\"close\"}\n"), Some(Page::Close));
    for other in [
        Answer::Busy.to_line(),
        Answer::Hello {
            link: VERSION,
            game: "Toy".into(),
        }
        .to_line(),
        r#"{"page":"bye"}"#.to_owned(),
        "not json".to_owned(),
    ] {
        assert_eq!(Page::from_line(&other), None, "{other}");
    }
}

#[test]
fn a_step_that_cant_be_played_is_refused_at_once_naming_it() {
    let mut b = toy_build();
    for (steps, said) in [
        (vec![keys("f"), keys("f Nope")], "step 2: keys: unknown key"),
        (vec![pad("South+Nope")], "step 1: pad: "),
        (vec![act(" ")], "step 1: act: no action named"),
        (vec![Step::Wait(-1.0)], "step 1: wait: -1 is not"),
        (vec![Step::Wait(MAX_WAIT + 1.0)], "step 1: wait: at most"),
        (
            vec![keys("f"), Step::Crank(30.0)],
            "step 2: crank: not over the live link",
        ),
    ] {
        let Handled::Answer(line) = b.send(&Request::Play { steps }.to_line()) else {
            panic!("not answered at once");
        };
        let Answer::Error { error } = Answer::from_line(&line).unwrap() else {
            panic!("{line}");
        };
        assert!(error.starts_with(said), "{error}");
    }
    assert_eq!(b.app.frame_number(), 0);
}

/// `steps` played by the Harness as a script.
fn harness_play(steps: &[Step]) -> Harness<Toy> {
    harness_play_on(toy::game(), steps)
}

/// `steps` played by the Harness on `game` as a script.
fn harness_play_on(game: Game<Toy>, steps: &[Step]) -> Harness<Toy> {
    let mut h = Harness::new(game);
    Script::new(steps.to_vec()).play(&mut h);
    h
}

/// Whether the server's play of `steps` ends as the Harness's does: the
/// same screens and frame text, in as many frames, with the same input in
/// each frame.
fn plays_as_the_harness(steps: &[Step]) {
    let h = harness_play(steps);
    let mut b = toy_build();
    let answer = b.play(steps.to_vec());
    let Answer::Played(played) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(played.frames, h.frame_count());
    assert_eq!(b.app.frame_number(), h.frame_count());
    assert_eq!(b.game().screens(), h.screens());
    let Answer::Frame { frame, limit } = frame(&b.app) else {
        unreachable!()
    };
    assert_eq!((frame, limit), (h.snapshot(), None));
    // The Harness's frames of the script, as its session record holds
    // them (a record of a real start, after its card's and load's frames).
    let start = Start::new(Card::text("Toy"), look, |setup| {
        Ok(toy::game_on(setup.ctx(toy::ctx())))
    });
    let mut recorded = Harness::start_recording(start).unwrap_or_else(|e| panic!("{e}"));
    let started = recorded.session().unwrap().frames.len();
    Script::new(steps.to_vec()).play(&mut recorded);
    let record = recorded.session().unwrap();
    let played: Vec<Vec<RawInputEvent>> = record.frames[started..]
        .iter()
        .map(|frame| frame.input.clone())
        .collect();
    assert_eq!(b.inputs, played);
}

#[test]
fn a_play_of_keys_buttons_and_waits_ends_as_the_harness_does() {
    plays_as_the_harness(&[keys("f"), wait(3), keys("Down f")]);
    plays_as_the_harness(&[pad("South"), wait(2), pad("DpadDown East")]);
    plays_as_the_harness(&[keys("f Down"), pad("South"), wait(5), keys("d")]);
    plays_as_the_harness(&[keys("f"), Step::Wait(0.51), act("Confirm"), Step::Wait(0.0)]);
}

/// A key or button step of the toy's, an action, or a wait.
fn any_step() -> impl Strategy<Value = Step> {
    let key = prop::sample::select(vec![
        "f", "d", "j", "Up", "Down", "Left", "Right", "Space", "Enter", "Escape", "F2",
    ]);
    let button = prop::sample::select(vec![
        "South",
        "East",
        "North",
        "DpadUp",
        "DpadDown",
        "Start",
        "South+East",
    ]);
    let action = prop::sample::select(vec!["Confirm", "Cancel", "CursorUp", "CursorDown"]);
    prop_oneof![
        key.prop_map(keys),
        button.prop_map(pad),
        action.prop_map(act),
        (0u32..6).prop_map(wait),
        (0.0f32..0.1).prop_map(Step::Wait),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn any_script_plays_over_the_server_as_on_the_harness(
        steps in prop::collection::vec(any_step(), 0..10)
    ) {
        plays_as_the_harness(&steps);
    }
}

#[test]
fn act_presses_an_actions_key_or_its_button_and_names_one_it_cant() {
    // In the right-handed layout Confirm is on a key and Menu on nothing;
    // before a layout is picked, Cancel is on a button only.
    let keymap = toy::game().input().keymap().clone();
    let Ok(Press::Keys(confirm)) = press_for(&keymap, "Confirm") else {
        panic!("Confirm has no key");
    };
    assert!(press_for(&keymap, "Menu").is_err());
    let first = || toy::game_on(toy::first_launch());
    assert_eq!(
        press_for(first().input().keymap(), "Cancel"),
        Ok(Press::Pad(ButtonChord::single(Button::East)))
    );

    let mut b = toy_build();
    assert!(matches!(b.play(vec![act("Confirm")]), Answer::Played(_)));
    let h = harness_play(&[keys(confirm.key.name())]);
    assert_eq!(b.game().screens(), h.screens());
    assert_eq!(frame(&b.app), frame_of(&h));
    assert_eq!(frame_of(&harness_play(&[act("Confirm")])), frame_of(&h));

    let mut b = build_of(first());
    assert!(matches!(b.play(vec![act("Cancel")]), Answer::Played(_)));
    let h = harness_play_on(first(), &[pad("East")]);
    assert_eq!(b.game().screens(), h.screens());
    assert_eq!(frame(&b.app), frame_of(&h));
    let by_name = harness_play_on(first(), &[act("Cancel")]);
    assert_eq!(frame_of(&by_name), frame_of(&h));

    for (name, said) in [
        ("Menu", "neither a key nor a button"),
        ("Jump", "no action"),
    ] {
        let mut b = toy_build();
        let screens = b.game().screens();
        let Answer::Error { error } = b.play(vec![keys("f"), act(name)]) else {
            panic!("{name} played");
        };
        assert!(error.contains(name) && error.contains(said), "{error}");
        // Nothing of the play was played: one frame passed, with no input.
        assert_eq!(b.game().screens(), screens);
        assert_eq!(b.app.frame_number(), 1);
    }
}

/// The Harness's frame as the link answers it.
fn frame_of(h: &Harness<Toy>) -> Answer {
    Answer::Frame {
        frame: h.snapshot(),
        limit: None,
    }
}

/// The toy's grid field with its hooks.
fn field() -> Game<Toy> {
    let field = shuyi_ui::toy::grid::Field::glyphs();
    Game::new(toy::ctx(), Box::new(field), toy::hooks())
}

/// A client pauses a running build and steps it with the game's actions
/// for `DebugPause` and `DebugStep` (ADR-0153), and it ends as the same
/// updates run with no pause: each `act` is a press and a release, a step
/// runs one update on its press, and the unpause press and its release
/// run one each.
#[test]
fn a_build_paused_and_stepped_over_the_link_ends_as_its_updates_run_straight() {
    let mut b = build_of(field());
    let paused = b.play(vec![
        keys("f Right"),
        act("DebugPause"),
        act("DebugStep"),
        act("DebugStep"),
        act("DebugStep"),
    ]);
    assert!(matches!(paused, Answer::Played(_)), "{paused:?}");
    assert!(b.game().ctx().debug_view.paused());
    assert_eq!(b.game().ctx().debug_view.steps(), 3);
    let resumed = b.play(vec![act("DebugPause")]);
    assert!(matches!(resumed, Answer::Played(_)), "{resumed:?}");
    assert!(!b.game().ctx().debug_view.paused());

    let mut straight = Harness::new(field());
    straight.keys("f Right").wait(5.0 / 60.0);
    assert_eq!(b.game().screens(), straight.screens());
    assert_eq!(b.game().state_hash(), straight.game().state_hash());
    assert_eq!(frame(&b.app), frame_of(&straight));
}

#[test]
fn a_request_after_a_play_waits_for_its_answer() {
    let mut b = toy_build();
    assert_eq!(
        b.send(
            &Request::Play {
                steps: vec![keys("f")]
            }
            .to_line()
        ),
        Handled::Later
    );
    assert_eq!(b.send(&Request::Status.to_line()), Handled::Later);
    assert_eq!(b.send(&Request::Frame.to_line()), Handled::Later);
    assert!(matches!(
        b.answer(),
        Answer::Played(Played { frames: 2, .. })
    ));
    let Answer::Status(status) = b.answer() else {
        panic!("not the status");
    };
    assert_eq!(status.frames, 2);
    assert_eq!(status.screens, b.game().screens());
    assert!(matches!(b.answer(), Answer::Frame { limit: None, .. }));
    // A play of nothing, or of waits of no frame, is answered at once.
    for steps in [vec![], vec![Step::Wait(0.0), Step::Wait(0.0)]] {
        let Handled::Answer(line) = b.send(&Request::Play { steps }.to_line()) else {
            panic!("not answered");
        };
        assert!(matches!(
            Answer::from_line(&line),
            Ok(Answer::Played(Played { frames: 0, .. }))
        ));
    }
    assert_eq!(b.app.frame_number(), 2);
}

#[test]
fn the_status_and_the_frame_say_where_the_build_is() {
    let mut b = toy_build();
    let _ = b.play(vec![keys("f")]);
    let status = Status::of(&b.app);
    let screens: Vec<String> = b.game().screens().iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(status.phase, Phase::Running);
    assert_eq!(status.top_screen, *screens.last().unwrap());
    assert_eq!(status.screens, screens);
    assert_eq!((status.frames, status.errors), (2, None));
    assert!(status.focused && !status.suspended && !status.quit);
    b.platform.push_system(SystemEvent::FocusLost);
    b.frame();
    assert!(!Status::of(&b.app).focused);
}

/// The toy's look, for a start: it draws with neither.
fn look(_: &Toy) -> Look<'_> {
    Look::new(&FONT, &IMAGES)
}

static FONT: shuyi_assets::font::FontAtlasDef =
    shuyi_assets::font::FontAtlasDef::new(0, 0, BTreeMap::new(), 0);
static IMAGES: shuyi_assets::image::ImageTable =
    shuyi_assets::image::ImageTable::new(BTreeMap::new());

#[test]
fn the_steps_wait_while_the_game_loads_and_a_failed_load_ends_the_play() {
    let start = Start::new(Card::text("Toy"), look, |setup| {
        Ok(toy::game_on(setup.ctx(toy::ctx())))
    });
    let mut b = Build::new(App::new(start));
    assert_eq!(Status::of(&b.app).phase, Phase::Loading);
    let Answer::Frame { frame, limit } = frame(&b.app) else {
        unreachable!()
    };
    assert_eq!(frame, "");
    assert!(limit.unwrap().contains("loading card"));
    let _ = b.send(&Request::Screenshot.to_line());
    assert!(b.server.wants_screenshot());
    let line = b.server.screenshot(b"png", 2, 1);
    let Ok(Answer::Screenshot(shot)) = Answer::from_line(&line) else {
        panic!("{line}");
    };
    assert!(shot.limit.unwrap().contains("loading card"));
    let Answer::Played(played) = b.play(vec![wait(2)]) else {
        panic!("not played");
    };
    assert!(played.waited_loading && !played.waited_suspended);
    assert_eq!(played.frames, 2);
    // Two frames for the card and the load, then the play's two.
    assert_eq!(b.app.frame_number(), 4);

    let start: Start<Toy> = Start::new(Card::text("Toy"), look, |_| Err("no font".to_owned()));
    let mut b = Build::new(App::new(start));
    let Answer::Error { error } = b.play(vec![keys("f")]) else {
        panic!("a failed game played");
    };
    assert!(
        error.contains("didn't load") && error.contains("no font"),
        "{error}"
    );
    let status = Status::of(&b.app);
    assert_eq!(
        (status.phase, status.errors.as_deref()),
        (Phase::Failed, Some("no font"))
    );
}

#[test]
fn the_steps_wait_while_the_build_is_suspended() {
    let mut b = toy_build();
    b.platform.push_system(SystemEvent::Suspend);
    b.frame();
    assert!(b.app.is_suspended());
    let _ = b.send(
        &Request::Play {
            steps: vec![keys("f")],
        }
        .to_line(),
    );
    for _ in 0..5 {
        b.frame();
    }
    assert_eq!(b.sent, Vec::<String>::new());
    b.platform.push_system(SystemEvent::Resume);
    b.frame();
    let Answer::Played(played) = b.answer() else {
        panic!("not played");
    };
    assert!(played.waited_suspended && !played.waited_loading);
    assert_eq!(played.frames, 2);
    let h = harness_play(&[keys("f")]);
    assert_eq!(b.game().screens(), h.screens());
}

#[test]
fn a_screenshot_is_answered_after_the_frame_and_requests_behind_it_wait() {
    let mut b = toy_build();
    assert_eq!(b.send(&Request::Screenshot.to_line()), Handled::Screenshot);
    assert_eq!(b.send(&Request::Status.to_line()), Handled::Later);
    b.frame();
    assert!(b.sent.is_empty() && b.server.wants_screenshot());
    let line = b.server.screenshot(b"png", 2, 1);
    assert!(!b.server.wants_screenshot());
    assert_eq!(
        Answer::from_line(&line).unwrap(),
        Answer::Screenshot(Screenshot {
            png: "cG5n".into(),
            width: 2,
            height: 1,
            limit: None,
        })
    );
    assert!(matches!(b.answer(), Answer::Status(_)));
}

/// A ring keeping `capacity` lines, `pushed` pushed into it.
fn ring(capacity: usize, pushed: u32) -> LogRing {
    let mut ring = LogRing::new(capacity);
    for i in 0..pushed {
        ring.push(LogLine::new(
            i,
            LogLevel::Warn,
            LogCategory::Game,
            format!("line {i}"),
        ));
    }
    ring
}

#[test]
fn the_log_is_read_by_number_with_the_dropped_ones_counted() {
    let numbers = |answer: &LogAnswer| answer.lines.iter().map(|l| l.seq).collect::<Vec<_>>();
    // Nothing logged.
    let empty = log(&ring(3, 0), 0);
    assert_eq!((empty.lines.len(), empty.next, empty.dropped), (0, 0, 0));
    // Two kept of two: 0 gives both, numbered.
    let two = log(&ring(3, 2), 0);
    assert_eq!((numbers(&two), two.next, two.dropped), (vec![0, 1], 2, 0));
    let first = &two.lines[0];
    assert_eq!(
        (
            first.frame,
            first.level.as_str(),
            first.category.as_str(),
            first.text.as_str()
        ),
        (0, "warn", "game", "line 0")
    );
    // `next` gives none until a line is pushed, then that one.
    assert_eq!(log(&ring(3, 2), two.next).lines, []);
    assert_eq!(numbers(&log(&ring(3, 3), two.next)), vec![2]);
    // Five pushed, three kept: 0..2 are gone.
    let five = log(&ring(3, 5), 0);
    assert_eq!(
        (numbers(&five), five.next, five.dropped),
        (vec![2, 3, 4], 5, 2)
    );
    assert_eq!(five.lines[0].text, "line 2");
    let from_one = log(&ring(3, 5), 1);
    assert_eq!((numbers(&from_one), from_one.dropped), (vec![2, 3, 4], 1));
    let from_three = log(&ring(3, 5), 3);
    assert_eq!((numbers(&from_three), from_three.dropped), (vec![3, 4], 0));
    let later = log(&ring(3, 5), 9);
    assert_eq!((later.lines.len(), later.next, later.dropped), (0, 5, 0));
}

#[test]
fn the_log_request_reads_the_apps_ring() {
    let mut b = toy_build();
    let ctx = b.app.game_mut().unwrap().ctx_mut();
    ctx.log(LogLevel::Warn, LogCategory::Game, "hello");
    b.frame();
    let _ = b.send(&Request::Log { since: 0 }.to_line());
    let Answer::Log(answer) = b.answer() else {
        panic!("not the log");
    };
    let line = answer.lines.last().unwrap();
    assert_eq!((line.frame, line.text.as_str()), (1, "hello"));
    assert_eq!(answer.next, b.app.log().next_seq());
    assert_eq!(line.seq, answer.next - 1);
    let _ = b.send(&Request::Log { since: answer.next }.to_line());
    let Answer::Log(after) = b.answer() else {
        panic!("not the log");
    };
    assert_eq!(after.lines, []);
}

#[test]
fn the_limits_are_the_adrs_and_hold_to_the_byte_and_the_frame() {
    assert_eq!(MAX_LINE, 65_536);
    assert_eq!(MAX_UNSENT, 67_108_864);
    assert_eq!(MAX_WAIT.to_bits(), 1_800.0f32.to_bits());
    // A wait of the most seconds is played; a longer one is refused.
    assert_eq!(check_play(&[Step::Wait(MAX_WAIT)]), Ok(()));
    assert!(check_play(&[Step::Wait(MAX_WAIT + 1.0)]).is_err());
    assert_eq!(
        check_play(&[Step::Debug("grid".to_owned())]),
        Err("step 1: debug: not over the live link yet".to_owned())
    );
    assert_eq!(script::wait_frames(MAX_WAIT), 108_000);
    // A hello of exactly the longest line is heard; one byte more closes.
    let app = App::running(toy::game());
    let hello = hello(VERSION);
    let padded = format!("{hello}{}", " ".repeat(MAX_LINE - hello.len()));
    assert_eq!(padded.len(), MAX_LINE);
    let mut server = Server::new(TOKEN.to_owned(), "Toy".to_owned());
    assert!(matches!(server.handle(&padded, &app), Handled::Answer(_)));
    let mut server = Server::new(TOKEN.to_owned(), "Toy".to_owned());
    let over = format!("{padded} ");
    assert_eq!(server.handle(&over, &app), Handled::Close(None));
}

#[test]
fn a_play_whose_steps_press_nothing_takes_no_frame() {
    let mut b = toy_build();
    let blank = Request::Play {
        steps: vec![keys(" "), pad("")],
    };
    assert_eq!(b.send(&blank.to_line()), Handled::Later);
    let Answer::Played(played) = b.answer() else {
        panic!("not played");
    };
    assert_eq!(played.frames, 0);
}

/// The toy's build measuring its frames with a fake clock and reading a
/// fake heap, as `shuyi-app`'s debug build measures with its own.
fn clocked_build() -> Build<Toy> {
    let mut b = toy_build();
    b.platform = HeadlessPlatform::new()
        .with_clock(PerfClock::fake())
        .with_fake_memory();
    b
}

/// The answer to a perf request sent now, with no snapshot.
fn perf_now<G: GameData>(b: &mut Build<G>, since: u64, max: u32) -> PerfAnswer {
    let request = Request::Perf {
        since,
        max,
        snapshot: false,
    };
    let Handled::Answer(line) = b.send(&request.to_line()) else {
        panic!("not answered at once");
    };
    b.sent.clear();
    match Answer::from_line(&line) {
        Ok(Answer::Perf(answer)) => answer,
        other => panic!("{other:?}"),
    }
}

/// The frames of `answer`'s records.
fn frames_of(answer: &PerfAnswer) -> Vec<u32> {
    answer.records.iter().map(|r| r.frame).collect()
}

#[test]
fn perf_from_0_answers_every_kept_record_and_from_next_none_until_a_frame_runs() {
    let mut b = clocked_build();
    let none = perf_now(&mut b, 0, PERF_MAX);
    assert_eq!(
        (none.records.len(), none.next, none.measured),
        (0, 0, false)
    );
    for _ in 0..3 {
        b.frame();
    }
    let all = perf_now(&mut b, 0, PERF_MAX);
    assert_eq!(frames_of(&all), [1, 2, 3]);
    assert_eq!((all.next, all.dropped, all.frames), (3, 0, 3));
    assert!(all.measured && all.snapshot.is_none());
    assert_eq!(
        all.records,
        b.app.perf().records().cloned().collect::<Vec<_>>()
    );
    // The records carry the heap's counts, as the ring has them.
    assert!(all.records.iter().all(|r| r.heap.is_some()));
    let since = perf_now(&mut b, all.next, PERF_MAX);
    assert_eq!((since.records.len(), since.next), (0, 3));
    b.frame();
    let one = perf_now(&mut b, all.next, PERF_MAX);
    assert_eq!((frames_of(&one), one.next), (vec![4], 4));
}

#[test]
fn perf_answers_at_most_max_and_nothing_past_next() {
    let mut b = clocked_build();
    for _ in 0..5 {
        b.frame();
    }
    let two = perf_now(&mut b, 1, 2);
    assert_eq!((frames_of(&two), two.next), (vec![2, 3], 3));
    let past = perf_now(&mut b, 9, PERF_MAX);
    assert_eq!((past.records.len(), past.next, past.dropped), (0, 0, 0));
    for max in [0, 601] {
        let request = Request::Perf {
            since: 0,
            max,
            snapshot: false,
        };
        let Handled::Answer(line) = b.send(&request.to_line()) else {
            panic!("not answered at once");
        };
        let Ok(Answer::Error { error }) = Answer::from_line(&line) else {
            panic!("{line}");
        };
        assert!(error.contains("max: 1 to 600"), "{error}");
    }
    // A build that measures nothing answers none, measured or not.
    let mut b = toy_build();
    b.frame();
    let unmeasured = perf_now(&mut b, 0, PERF_MAX);
    assert_eq!((unmeasured.measured, unmeasured.frames), (false, 1));
}

#[test]
fn perf_past_a_full_ring_counts_the_dropped_records() {
    let mut b = clocked_build();
    let over = PERF_FRAMES + 5;
    for _ in 0..over {
        b.frame();
    }
    let read = perf_now(&mut b, 0, 600);
    assert_eq!(read.records.len(), PERF_FRAMES);
    assert_eq!(
        (read.records[0].frame, read.dropped, read.next),
        (6, 5, 605)
    );
    let late = perf_now(&mut b, 3, 600);
    assert_eq!(late.dropped, 2);
}

#[test]
fn a_perf_snapshot_is_answered_after_the_frame_and_requests_behind_it_wait() {
    let mut b = clocked_build();
    b.frame();
    let asked = Request::Perf {
        since: 0,
        max: PERF_MAX,
        snapshot: true,
    };
    assert_eq!(b.send(&asked.to_line()), Handled::Snapshot);
    assert_eq!(b.send(&Request::Status.to_line()), Handled::Later);
    b.frame();
    assert!(b.sent.is_empty() && b.server.wants_snapshot());
    let snapshot = b.app.heap_snapshot(&mut b.platform);
    assert!(snapshot.is_some());
    let line = b.server.snapshot(&b.app, snapshot.clone());
    assert!(!b.server.wants_snapshot());
    let Ok(Answer::Perf(answer)) = Answer::from_line(&line) else {
        panic!("{line}");
    };
    assert_eq!((frames_of(&answer), answer.frames), (vec![1, 2], 2));
    assert_eq!(answer.snapshot, snapshot);
    assert_eq!(answer.snapshot.map(|s| s.frame), Some(2));
    assert!(matches!(b.answer(), Answer::Status(_)));
}

fn held(keys: &str, seconds: f32) -> Step {
    Step::Hold {
        keys: keys.to_owned(),
        pad: String::new(),
        act: String::new(),
        seconds,
    }
}

#[test]
fn held_and_pointer_steps_play_over_the_server_as_on_the_harness() {
    let click = |x, y, right, double| Step::Click {
        x,
        y,
        right,
        double,
    };
    plays_as_the_harness(&[held("Down", 0.1), keys("f")]);
    plays_as_the_harness(&[
        Step::Down("Down".to_owned()),
        Step::ActDown("Confirm".to_owned()),
        wait(3),
        Step::Up("Down".to_owned()),
    ]);
    plays_as_the_harness(&[
        Step::Point { x: 4, y: 4 },
        Step::PointerDown,
        Step::Point { x: 40, y: 40 },
        Step::Wheel(1),
        Step::LeavePointer,
        click(8, 8, false, true),
        click(8, 8, true, false),
        Step::PadDown("South".to_owned()),
    ]);
    // A second click where the pointer is moves it no more.
    plays_as_the_harness(&[click(8, 8, false, false), click(8, 8, false, false)]);
    plays_as_the_harness(&[
        click(8, 8, false, false),
        Step::LeavePointer,
        click(8, 8, false, false),
    ]);
    // An item of a menu shown, found when the click plays.
    let h = harness_play_on(toy::lobby(), &[wait(1)]);
    let hit = *h
        .game()
        .buffer()
        .hits()
        .iter()
        .find(|h| h.item().is_some())
        .unwrap();
    let steps = [
        wait(1),
        Step::ClickHit {
            widget: hit.widget.0,
            item: hit.item,
            right: false,
            double: false,
        },
    ];
    let h = harness_play_on(toy::lobby(), &steps);
    let mut b = build_of(toy::lobby());
    let answer = b.play(steps.to_vec());
    assert!(matches!(answer, Answer::Played(_)), "{answer:?}");
    assert_eq!(b.app.frame_number(), h.frame_count());
    assert_eq!(b.game().screens(), h.screens());
    // The server knows where its pointer is: a click where it stands moves
    // it no more, and one after it left the window moves it again.
    let shown = harness_play_on(toy::lobby(), &[wait(1)]);
    let (x, y) = shown
        .game()
        .buffer()
        .hit_center(hit.widget, hit.item)
        .unwrap();
    let click = Step::ClickHit {
        widget: hit.widget.0,
        item: hit.item,
        right: false,
        double: false,
    };
    for between in [Vec::new(), vec![Step::LeavePointer]] {
        let mut steps = vec![wait(1), Step::Point { x, y }];
        steps.extend(between);
        steps.push(click.clone());
        let h = harness_play_on(toy::lobby(), &steps);
        let mut b = build_of(toy::lobby());
        let answer = b.play(steps);
        assert!(matches!(answer, Answer::Played(_)), "{answer:?}");
        assert_eq!(b.app.frame_number(), h.frame_count());
    }
}

#[test]
fn a_click_text_step_is_refused_and_a_click_on_nothing_lets_go() {
    let steps = vec![Step::ClickText {
        text: "Play".to_owned(),
        right: false,
        double: false,
    }];
    let error = check_play(&steps).unwrap_err();
    assert!(error.contains("doesn't read the frame's words"), "{error}");
    assert!(
        check_play(&[Step::Up("Right".to_owned())])
            .unwrap_err()
            .contains("isn't down")
    );
    let mut b = toy_build();
    let answer = b.play(vec![
        Step::Down("Right".to_owned()),
        Step::ClickHit {
            widget: 9,
            item: 9,
            right: false,
            double: false,
        },
    ]);
    let Answer::Error { error } = answer else {
        panic!("{answer:?}");
    };
    assert!(error.starts_with("click_hit: no hit area"), "{error}");
    b.frame();
    let right = Chord::parse("Right").unwrap();
    assert_eq!(
        b.inputs.concat(),
        [RawInputEvent::Down(right), RawInputEvent::Up(right.key)]
    );
}

#[test]
fn a_play_dropped_half_way_lets_go_in_the_next_frame() {
    let mut b = toy_build();
    let play = Request::Play {
        steps: vec![held("Right", 1.0)],
    };
    assert_eq!(b.send(&play.to_line()), Handled::Later);
    b.frame();
    b.frame();
    assert_eq!(b.send(&Request::Detached.to_line()), Handled::Detached);
    b.frame();
    b.frame();
    let right = Chord::parse("Right").unwrap();
    assert_eq!(
        b.inputs.concat(),
        [RawInputEvent::Down(right), RawInputEvent::Up(right.key)]
    );
}
