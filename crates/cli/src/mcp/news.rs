//! What the session's answers have carried since `start`, so an answer
//! with `answer: "new"` carries only what is new: a cursor
//! for each kind (the events, sounds, dropped plays and log lines already
//! answered), the last scene and the last frame an answer carried, and the
//! log's new warnings and errors, which every answer counts.
//!
//! Every answer that carries a kind moves its cursor on, whatever its
//! `answer`: what an `all` answer carried is not new to the next one.

use crate::contract::diff::{PatchOp, json_patch};
use crate::contract::session::{Dropped, Event, LogEntry, Scene, Session, Sound};
use crate::contract::{Answer, codes};

use super::{Answering, Expect, ShownScene};

/// What the session's answers carried since its game started.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Carried {
    /// The events of frames answered (screens, music, voices, the quit).
    timed: usize,
    /// The game's own events answered.
    game: usize,
    /// The sound cues answered.
    sounds: usize,
    /// The dropped plays answered.
    dropped: usize,
    /// The frames run at the last answer that carried the events.
    events_at: u32,
    /// The log's lines answered, counted from the game's first, the
    /// dropped ones too.
    log: u64,
    /// The frames run at the last answer that carried the log.
    log_at: u32,
    /// The last scene an answer carried: null if no stage was open, left
    /// out before the first.
    scene: ShownScene,
    /// The last frame's text an answer carried.
    frame: Option<String>,
}

/// The scene as an answer carries it: whole, left out unchanged, or
/// left out and patched.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SceneNews {
    /// The scene, whole, null, or left out.
    pub(crate) scene: ShownScene,
    /// Whether it is the last one carried.
    pub(crate) unchanged: bool,
    /// The changes from the last one's data, when it is on the same screen
    /// and of the same kind and its data or text changed.
    pub(crate) patch: Option<Vec<PatchOp>>,
    /// With a patch, the scene's text, if it changed.
    pub(crate) text: Option<String>,
}

/// The game's log's lines since the first: the dropped and those kept.
fn log_total(game: &dyn Session, kept: usize) -> u64 {
    u64::from(game.log_dropped()) + u64::try_from(kept).unwrap_or(u64::MAX)
}

/// Whether `entry` is a warning or an error.
fn serious(entry: &LogEntry) -> bool {
    matches!(entry.level.as_str(), "warn" | "error")
}

/// How many warnings and errors `lines` (the log's new lines) hold, and a
/// limit naming the first.
pub(crate) fn doorbell<'a>(lines: impl IntoIterator<Item = &'a LogEntry>) -> (u32, Option<String>) {
    let mut new = lines.into_iter().filter(|e| serious(e));
    let first = new.next();
    let count = u32::try_from(new.count() + usize::from(first.is_some())).unwrap_or(u32::MAX);
    (count, first.map(|first| problems_limit(count, first)))
}

/// The limit naming the first of `count` new problems, `first`.
fn problems_limit(count: u32, first: &LogEntry) -> String {
    format!(
        "{count} new warning(s) or error(s) in the log since the last answer that carried it; \
         the first, on frame {}: {} {}: {}",
        first.frame, first.level, first.category, first.text
    )
}

impl Carried {
    /// The lines of `log` (the game's, all kept) after the last answer
    /// that carried the log.
    fn new_lines<'a>(&self, game: &dyn Session, log: &'a [LogEntry]) -> &'a [LogEntry] {
        let new = log_total(game, log.len()).saturating_sub(self.log);
        let new = usize::try_from(new).unwrap_or(usize::MAX).min(log.len());
        &log[log.len() - new..]
    }

    /// The doorbell: how many warnings and errors the log has since the
    /// last answer that carried it, and a limit naming the first.
    pub(crate) fn problems(&self, game: &dyn Session) -> (u32, Option<String>) {
        doorbell(self.new_lines(game, &game.log()))
    }

    /// `log`, the game's, as an answer `answering` carries it, the cursor
    /// moved past it; and the frames run at the last answer that carried
    /// it.
    pub(crate) fn take_log(
        &mut self,
        game: &dyn Session,
        log: &mut Vec<LogEntry>,
        answering: Answering,
    ) -> u32 {
        let total = log_total(game, log.len());
        if answering == Answering::New {
            *log = self.new_lines(game, log).to_vec();
        }
        self.log = total;
        std::mem::replace(&mut self.log_at, game.frame_count())
    }

    /// `events`, `sounds` and `dropped` plays (the game's, all of them;
    /// none for an answer that carries no dropped plays) as an answer
    /// `answering` carries them, the cursors moved past them; and the
    /// frames run at the last answer that carried the events.
    pub(crate) fn take_events(
        &mut self,
        frames: u32,
        events: &mut Vec<Event>,
        sounds: &mut Vec<Sound>,
        dropped: Option<&mut Vec<Dropped>>,
        answering: Answering,
    ) -> u32 {
        let game = events
            .iter()
            .filter(|e| matches!(e, Event::Game { .. }))
            .count();
        let timed = events.len() - game;
        if answering == Answering::New {
            let (mine, theirs) = events.split_at(timed);
            let skip = |list: &[Event], n: usize| list.iter().skip(n).cloned().collect::<Vec<_>>();
            let mut new = skip(mine, self.timed);
            new.extend(skip(theirs, self.game));
            *events = new;
        }
        (self.timed, self.game) = (timed, game);
        self.sounds = newer(sounds, self.sounds, answering);
        if let Some(dropped) = dropped {
            self.dropped = newer(dropped, self.dropped, answering);
        }
        std::mem::replace(&mut self.events_at, frames)
    }

    /// The scene `now` as an answer `answering` carries it, kept as the
    /// last one carried: with `new`, left out when it is that one, patched
    /// when it is on its screen and of its kind, whole otherwise.
    pub(crate) fn take_scene(&mut self, now: Option<Scene>, answering: Answering) -> SceneNews {
        let last = std::mem::replace(&mut self.scene, ShownScene::of(now.clone()));
        let whole = |now| SceneNews {
            scene: ShownScene::of(now),
            ..SceneNews::default()
        };
        if answering == Answering::All {
            return whole(now);
        }
        let unchanged = SceneNews {
            unchanged: true,
            ..SceneNews::default()
        };
        match (last, now) {
            (ShownScene::None, None) => unchanged,
            (ShownScene::Whole(was), Some(now))
                if (&was.screen, &was.kind) == (&now.screen, &now.kind) =>
            {
                if (&was.text, &was.data) == (&now.text, &now.data) {
                    return unchanged;
                }
                SceneNews {
                    patch: Some(json_patch(&was.data, &now.data)),
                    text: (was.text != now.text).then_some(now.text),
                    ..SceneNews::default()
                }
            }
            (_, now) => whole(now),
        }
    }

    /// The frame's text `now` as an answer `answering` carries it (empty
    /// when it is the last one carried) and whether it is unchanged, kept
    /// as the last one carried.
    pub(crate) fn take_frame(&mut self, now: String, answering: Answering) -> (String, bool) {
        let same = self.frame.as_ref() == Some(&now);
        self.frame = Some(now.clone());
        if answering == Answering::New && same {
            (String::new(), true)
        } else {
            (now, false)
        }
    }
}

/// Where a session is: its run, the frames it ran and its changes that no
/// frame counts (`unframed`), each where known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct OnNow {
    /// The session's run (the server's).
    pub(crate) run: Option<u32>,
    /// The frames run.
    pub(crate) frames: Option<u32>,
    /// The changes no frame counts: a `debug` step played, a step that
    /// stopped part way.
    pub(crate) unframed: Option<u32>,
}

/// Why a call that `expect`s the session on a frame and a count of
/// changes no frame counts is refused, when it is on `frames` and
/// `unframed` (the session's run is the server's to check): the problem
/// code and the error, naming them; or nothing to refuse.
pub(crate) fn moved(
    expect: Option<&Expect>,
    frames: u32,
    unframed: u32,
) -> Result<(), (codes::Code, String)> {
    let Some(expect) = expect else {
        return Ok(());
    };
    let differs = |expected: Option<u32>, is: u32| expected.is_some_and(|e| e != is);
    if differs(expect.frame, frames) || differs(expect.unframed, unframed) {
        let now = OnNow {
            run: None,
            frames: Some(frames),
            // Named when expected, or when it rose.
            unframed: (expect.unframed.is_some() || unframed > 0).then_some(unframed),
        };
        return Err((codes::SESSION_MOVED, moved_error(expect, now)));
    }
    Ok(())
}

/// The error of a call `expect`ing what the session isn't on: where it is
/// `now`, as far as known.
pub(crate) fn moved_error(expect: &Expect, now: OnNow) -> String {
    let side = |name: &str, expected: Option<u32>, is: Option<u32>| {
        is.map(|is| match expected {
            Some(expected) => format!("{name} {is} (expected {expected})"),
            None => format!("{name} {is}"),
        })
    };
    let sides: Vec<String> = [
        side("run", expect.run, now.run),
        side("frame", expect.frame, now.frames),
        side("unframed", expect.unframed, now.unframed),
    ]
    .into_iter()
    .flatten()
    .collect();
    format!(
        "the session moved since you read it: it is on {}; nothing played: read it again \
         (`scene`), then plan from there",
        sides.join(" and ")
    )
}

/// `answer` with the doorbell `problems` rung: its count set by `set`
/// (when it has a result) and its limit added.
pub(crate) fn rung<T>(
    mut answer: Answer<T>,
    (count, limit): (u32, Option<String>),
    set: impl FnOnce(&mut T, u32),
) -> Answer<T> {
    if let Some(result) = answer.result.as_mut() {
        set(result, count);
        answer.limits.extend(limit);
    }
    answer
}

/// `answer` with its result made by `f`.
pub(crate) fn mapped<T, U>(answer: Answer<T>, f: impl FnOnce(T) -> U) -> Answer<U> {
    Answer {
        contract: answer.contract,
        op: answer.op,
        ok: answer.ok,
        result: answer.result.map(f),
        error: answer.error,
        code: answer.code,
        help: answer.help,
        limits: answer.limits,
    }
}

/// `list` (all of a kind, in order) as an answer `answering` carries it,
/// the first `answered` left out with `new`; and how many there are.
fn newer<T>(list: &mut Vec<T>, answered: usize, answering: Answering) -> usize {
    let all = list.len();
    if answering == Answering::New {
        list.drain(..answered.min(all));
    }
    all
}

#[cfg(test)]
mod tests;
