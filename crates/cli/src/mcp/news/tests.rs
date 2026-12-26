use serde_json::{Value, json};

use super::*;
use crate::contract::diff::apply;
use crate::frame_png::Script;

/// A session whose log, events and sounds grow as it plays: each frame a
/// sound, each step a log line and an event of its own, and every third
/// frame an event of the game's.
#[derive(Default)]
struct Growing {
    frames: u32,
    log: Vec<LogEntry>,
    dropped: u32,
    events: Vec<Event>,
    game: Vec<Event>,
    sounds: Vec<Sound>,
}

impl Growing {
    /// A step of `frames`, logging `level`.
    fn steps(&mut self, frames: u32, level: &str) {
        for _ in 0..frames {
            self.frames += 1;
            let frame = self.frames;
            self.sounds.push(Sound {
                frame,
                cue: "tick".to_owned(),
            });
            if frame.is_multiple_of(3) {
                self.game.push(Event::Game {
                    text: format!("third {frame}"),
                });
            }
        }
        let frame = self.frames;
        self.events.push(Event::Quit { frame });
        self.log.push(LogEntry {
            frame,
            level: level.to_owned(),
            category: "game".to_owned(),
            text: format!("on {frame}"),
        });
    }
}

impl Session for Growing {
    fn play(&mut self, _: &Script) -> Result<(), String> {
        Ok(())
    }
    fn idle(&mut self, frames: u32) {
        self.steps(frames, "info");
    }
    fn frame_count(&self) -> u32 {
        self.frames
    }
    fn screens(&self) -> Vec<String> {
        vec!["stage".to_owned()]
    }
    fn quit_frame(&self) -> Option<u32> {
        None
    }
    fn snapshot(&self) -> String {
        format!("frame {}", self.frames / 4)
    }
    fn events(&self) -> Vec<Event> {
        self.events.iter().chain(&self.game).cloned().collect()
    }
    fn sounds(&self) -> Vec<Sound> {
        self.sounds.clone()
    }
    fn scene(&self) -> Result<Scene, String> {
        Err("none".to_owned())
    }
    fn log(&self) -> Vec<LogEntry> {
        self.log.clone()
    }
    fn log_dropped(&self) -> u32 {
        self.dropped
    }
}

/// What a `step` of `answering` carries of `game`'s events, sounds and
/// log, with the frames at the last that carried them.
fn carry(
    carried: &mut Carried,
    game: &Growing,
    answering: Answering,
) -> (Vec<Event>, Vec<Sound>, Vec<LogEntry>, u32) {
    let (mut events, mut sounds, mut log) = (game.events(), game.sounds(), game.log());
    let since = carried.take_events(game.frames, &mut events, &mut sounds, None, answering);
    let log_at = carried.take_log(game, &mut log, answering);
    assert_eq!(since, log_at);
    (events, sounds, log, since)
}

#[test]
fn each_kind_answers_what_came_after_the_last_answer_that_carried_it() {
    let (mut game, mut carried) = (Growing::default(), Carried::default());
    game.steps(4, "info");
    let (events, sounds, log, since) = carry(&mut carried, &game, Answering::New);
    assert_eq!((events.len(), sounds.len(), log.len(), since), (2, 4, 1, 0));
    game.steps(2, "info");
    let (events, sounds, log, since) = carry(&mut carried, &game, Answering::New);
    // Frame 6's own event and the game's sixth-frame one, after the last.
    assert_eq!(
        events,
        [
            Event::Quit { frame: 6 },
            Event::Game {
                text: "third 6".to_owned()
            }
        ]
    );
    assert_eq!(sounds.iter().map(|s| s.frame).collect::<Vec<_>>(), [5, 6]);
    assert_eq!(log.iter().map(|l| l.frame).collect::<Vec<_>>(), [6]);
    assert_eq!(since, 4);
    // An `all` answer carries everything, and moves the cursors on.
    game.steps(1, "info");
    let (events, sounds, ..) = carry(&mut carried, &game, Answering::All);
    assert_eq!((events.len(), sounds.len()), (5, 7));
    let (events, sounds, log, since) = carry(&mut carried, &game, Answering::New);
    assert_eq!((events.len(), sounds.len(), log.len(), since), (0, 0, 0, 7));
}

#[test]
fn the_log_counts_the_lines_it_dropped() {
    let (mut game, mut carried) = (Growing::default(), Carried::default());
    game.steps(1, "info");
    carry(&mut carried, &game, Answering::New);
    // Three lines since, of which the log keeps the last two.
    for level in ["warn", "error", "info"] {
        game.steps(1, level);
    }
    game.log.drain(..2);
    game.dropped = 2;
    assert_eq!(carried.problems(&game).0, 1);
    let (_, _, log, _) = carry(&mut carried, &game, Answering::New);
    assert_eq!(log.iter().map(|l| l.frame).collect::<Vec<_>>(), [3, 4]);
    assert_eq!(carried.problems(&game), (0, None));
}

#[test]
fn a_warning_logged_in_a_step_rings_once() {
    let (mut game, mut carried) = (Growing::default(), Carried::default());
    game.steps(2, "warn");
    let (count, limit) = carried.problems(&game);
    assert_eq!(count, 1);
    assert_eq!(
        limit.as_deref(),
        Some(
            "1 new warning(s) or error(s) in the log since the last answer that carried it; the \
             first, on frame 2: warn game: on 2"
        )
    );
    // Asked again before an answer carries the log, it rings again.
    assert_eq!(carried.problems(&game).0, 1);
    carry(&mut carried, &game, Answering::All);
    assert_eq!(carried.problems(&game), (0, None));
    game.steps(1, "error");
    game.steps(1, "warn");
    assert_eq!(carried.problems(&game).0, 2);
}

/// A grid scene on `screen` of `text` and `data`.
fn scene(screen: &str, text: &str, data: Value) -> Scene {
    Scene {
        screen: screen.to_owned(),
        kind: "grid map".to_owned(),
        text: text.to_owned(),
        data,
        shape: None,
    }
}

#[test]
fn the_scene_is_whole_first_then_patched_unchanged_or_whole_again() {
    let mut carried = Carried::default();
    let first = scene("stage", "@.", json!({ "hero": { "x": 0 } }));
    let news = carried.take_scene(Some(first.clone()), Answering::New);
    assert_eq!(news.scene, ShownScene::Whole(first.clone()));
    let news = carried.take_scene(Some(first.clone()), Answering::New);
    assert_eq!(
        news,
        SceneNews {
            unchanged: true,
            ..SceneNews::default()
        }
    );
    // The hero moves on one screen: a patch of the data, and the new text.
    let moved = scene("stage", ".@", json!({ "hero": { "x": 1 } }));
    let news = carried.take_scene(Some(moved.clone()), Answering::New);
    assert!(news.scene.is_left_out(), "{news:?}");
    assert!(!news.unchanged);
    assert_eq!(news.text.as_deref(), Some(".@"));
    let mut data = first.data.clone();
    apply(&mut data, news.patch.as_deref().unwrap_or_default()).unwrap();
    assert_eq!(data, moved.data);
    // Only the data changes: a patch, and no text.
    let turned = scene("stage", ".@", json!({ "hero": { "x": 1 }, "turn": 2 }));
    let news = carried.take_scene(Some(turned.clone()), Answering::New);
    assert_eq!(
        (news.text, news.patch),
        (
            None,
            Some(vec![PatchOp::Add {
                path: "/turn".to_owned(),
                value: json!(2)
            }])
        )
    );
    // Only the text changes: an empty patch, and the text.
    let redrawn = scene("stage", "_@", turned.data.clone());
    let news = carried.take_scene(Some(redrawn.clone()), Answering::New);
    assert_eq!(
        (news.text.as_deref(), news.patch),
        (Some("_@"), Some(Vec::new()))
    );
    // Another kind on the same screen is whole.
    let listed = Scene {
        kind: "list".to_owned(),
        ..redrawn.clone()
    };
    let news = carried.take_scene(Some(listed.clone()), Answering::New);
    assert_eq!(news.scene, ShownScene::Whole(listed));
    assert_eq!((news.patch, news.text), (None, None));
    // Another screen's scene is whole; none is null, then unchanged.
    let other = scene("map", "#", json!(null));
    let news = carried.take_scene(Some(other.clone()), Answering::New);
    assert_eq!(news.scene, ShownScene::Whole(other.clone()));
    assert_eq!((news.patch, news.text), (None, None));
    assert_eq!(
        carried.take_scene(None, Answering::New).scene,
        ShownScene::None
    );
    assert!(carried.take_scene(None, Answering::New).unchanged);
    // A scene that appears is whole.
    let news = carried.take_scene(Some(other.clone()), Answering::New);
    assert_eq!(news.scene, ShownScene::Whole(other));
    // `all` is whole, never patched, and kept as the last.
    let news = carried.take_scene(Some(turned.clone()), Answering::All);
    assert_eq!(news.scene, ShownScene::Whole(turned.clone()));
    assert_eq!(news.patch, None);
    assert!(carried.take_scene(Some(turned), Answering::New).unchanged);
}

#[test]
fn the_frame_is_left_out_when_it_is_the_last_ones() {
    let mut carried = Carried::default();
    let take = |c: &mut Carried, text: &str, answering| c.take_frame(text.to_owned(), answering);
    let frame = |text: &str, unchanged| (text.to_owned(), unchanged);
    assert_eq!(take(&mut carried, "A", Answering::New), frame("A", false));
    assert_eq!(take(&mut carried, "A", Answering::New), frame("", true));
    assert_eq!(take(&mut carried, "A", Answering::All), frame("A", false));
    assert_eq!(take(&mut carried, "B", Answering::New), frame("B", false));
}

#[test]
fn a_moved_session_is_named_with_what_was_expected() {
    let mut expect = Expect::default();
    assert_eq!(moved(None, 3, 0), Ok(()));
    assert_eq!(moved(Some(&expect), 3, 0), Ok(()));
    expect.frame = Some(3);
    assert_eq!(moved(Some(&expect), 3, 0), Ok(()));
    let (code, error) = moved(Some(&expect), 5, 0).unwrap_err();
    assert_eq!(code, codes::SESSION_MOVED);
    assert_eq!(
        error,
        "the session moved since you read it: it is on frame 5 (expected 3); nothing played: \
         read it again (`scene`), then plan from there"
    );
    expect.run = Some(1);
    let on = |run, frames| OnNow {
        run,
        frames,
        unframed: None,
    };
    assert_eq!(
        moved_error(&expect, on(Some(2), None)),
        "the session moved since you read it: it is on run 2 (expected 1); nothing played: read \
         it again (`scene`), then plan from there"
    );
    assert!(moved_error(&expect, on(Some(2), Some(0))).contains("run 2 (expected 1) and frame 0"));
}

#[test]
fn a_change_no_frame_counts_moves_the_session_on_either_side() {
    let mut expect = Expect {
        frame: Some(3),
        ..Expect::default()
    };
    // Not expected: only the frame is checked, and a risen count is named.
    assert_eq!(moved(Some(&expect), 3, 2), Ok(()));
    let (_, error) = moved(Some(&expect), 4, 2).unwrap_err();
    assert!(
        error.contains("frame 4 (expected 3) and unframed 2"),
        "{error}"
    );
    // Expected: refused when the session's is higher, or lower.
    expect.unframed = Some(1);
    assert_eq!(moved(Some(&expect), 3, 1), Ok(()));
    for unframed in [0, 2] {
        let (code, error) = moved(Some(&expect), 3, unframed).unwrap_err();
        assert_eq!(code, codes::SESSION_MOVED);
        assert!(
            error.contains(&format!(
                "frame 3 (expected 3) and unframed {unframed} (expected 1)"
            )),
            "{error}"
        );
    }
}
