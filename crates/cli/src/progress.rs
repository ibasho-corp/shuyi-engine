//! How far a long tool has got while it runs (ticket 3785): the tool says
//! what it is doing in a [`Step`], and whoever runs it hears it. A tool
//! reports with [`report`]; the one running it listens with [`reporting`],
//! on the same thread. Nobody listens on the command line, so there a
//! report costs nothing.
//!
//! The MCP server shows a task's last step as its `statusMessage`, with
//! the time it has run, and sends it as `notifications/progress` to a
//! call that carries a `progressToken` (`docs/contract.md`, *Tasks*).
//! A step is never part of a tool's answer: its words and counts are about
//! the run, and the time is added beside them, never into a game's result
//! (ADR-0002).

use std::cell::RefCell;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// What a long tool is doing, and how far it has got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
// A message between a tool and the server: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Step {
    /// What it is doing, in words: `evaluation 14/100, best distance 3`.
    pub message: String,
    /// How much of it is done, in the unit the words count.
    #[serde(default)]
    pub done: u64,
    /// How much there is to do, when it is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
}

impl Step {
    /// A step that says `message`, nothing counted yet.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            done: 0,
            total: None,
        }
    }

    /// The step with `done` of it done.
    #[must_use]
    pub fn with_done(mut self, done: u64) -> Self {
        self.done = done;
        self
    }

    /// The step with `total` to do.
    #[must_use]
    pub fn with_total(mut self, total: u64) -> Self {
        self.total = Some(total);
        self
    }

    /// Its message with the time it has run, as a task's `statusMessage`
    /// says it: `building: 212 units done, 3m10s`.
    pub fn status(&self, ran: Duration) -> String {
        format!("{}, {}", self.message, elapsed(ran))
    }
}

/// How long a build took, and whether it was cold: it compiled crates
/// that aren't the game's own (a fresh checkout), not only what changed.
#[derive(Debug, Clone, Copy, PartialEq)]
// What the server reads of a build: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Built {
    /// How long it took.
    pub took: Duration,
    /// Whether it compiled crates that aren't the game's own.
    pub cold: bool,
}

impl Built {
    /// A build that `took` so long, cold if `cold`.
    pub fn new(took: Duration, cold: bool) -> Self {
        Self { took, cold }
    }
}

/// `ran` in words, to the second: `41s`, `3m10s`, `1h02m`.
pub fn elapsed(ran: Duration) -> String {
    let secs = ran.as_secs();
    match (secs / 3600, secs / 60 % 60, secs % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, s) => format!("{m}m{s:02}s"),
        (h, m, _) => format!("{h}h{m:02}m"),
    }
}

/// Who hears a thread's reports, if anyone.
type Listener = Option<Box<dyn FnMut(&Step)>>;

thread_local! {
    /// Who hears this thread's reports, if anyone.
    static LISTENER: RefCell<Listener> = const { RefCell::new(None) };
}

/// Says how far the tool running on this thread has got: heard by whoever
/// runs it in [`reporting`], by nobody otherwise.
pub fn report(step: &Step) {
    LISTENER.with(|listener| {
        if let Ok(mut listener) = listener.try_borrow_mut()
            && let Some(hear) = listener.as_mut()
        {
            hear(step);
        }
    });
}

/// Says a tool of stages is at stage `at` (counted from 1) of `of`,
/// `words`: `bake: writing the pack (3/5)`.
pub fn stage(at: u64, of: u64, words: &str) {
    let step = Step::new(format!("{words} ({at}/{of})"))
        .with_done(at.saturating_sub(1))
        .with_total(of);
    report(&step);
}

/// `f`'s result, `hear` hearing each step it [`report`]s on this thread.
/// Whoever listened before listens again after, even if `f` panics.
pub fn reporting<R>(hear: impl FnMut(&Step) + 'static, f: impl FnOnce() -> R) -> R {
    /// Puts back the listener there was when dropped.
    struct Restore(Listener);
    impl Drop for Restore {
        fn drop(&mut self) {
            let before = self.0.take();
            LISTENER.with(|listener| *listener.borrow_mut() = before);
        }
    }
    let before = LISTENER.with(|listener| listener.borrow_mut().replace(Box::new(hear)));
    let _restore = Restore(before);
    f()
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;

    #[test]
    fn a_report_is_heard_only_while_someone_listens() {
        report(&Step::new("nobody hears this"));
        let heard = Rc::new(RefCell::new(Vec::new()));
        let into = Rc::clone(&heard);
        let answer = reporting(
            move |step| into.borrow_mut().push(step.clone()),
            || {
                report(&Step::new("scenario 1/2").with_done(1).with_total(2));
                report(&Step::new("scenario 2/2").with_done(2).with_total(2));
                7
            },
        );
        assert_eq!(answer, 7);
        report(&Step::new("nor this"));
        let heard = heard.borrow();
        assert_eq!(heard.len(), 2);
        assert_eq!(heard[1].message, "scenario 2/2");
        assert_eq!((heard[1].done, heard[1].total), (2, Some(2)));
    }

    #[test]
    fn a_listener_inside_another_hears_its_own_and_the_outer_one_listens_again() {
        let heard = Rc::new(RefCell::new(Vec::<String>::new()));
        let (outer, inner) = (Rc::clone(&heard), Rc::clone(&heard));
        reporting(
            move |step| outer.borrow_mut().push(format!("outer {}", step.message)),
            || {
                reporting(
                    move |step| inner.borrow_mut().push(format!("inner {}", step.message)),
                    || report(&Step::new("a")),
                );
                report(&Step::new("b"));
            },
        );
        assert_eq!(*heard.borrow(), ["inner a", "outer b"]);
    }

    #[test]
    fn the_listener_before_is_put_back_after_a_panic() {
        let heard = Rc::new(RefCell::new(0));
        let into = Rc::clone(&heard);
        reporting(
            move |_| *into.borrow_mut() += 1,
            || {
                let panicked = std::panic::catch_unwind(|| {
                    reporting(|_| {}, || panic!("the tool failed"));
                });
                assert!(panicked.is_err());
                report(&Step::new("after"));
            },
        );
        assert_eq!(*heard.borrow(), 1);
    }

    #[test]
    fn a_status_is_the_message_and_the_time_it_ran() {
        let step = Step::new("building: 212 units done").with_done(212);
        assert_eq!(
            step.status(Duration::from_secs(190)),
            "building: 212 units done, 3m10s"
        );
        assert_eq!(elapsed(Duration::from_millis(41_900)), "41s");
        assert_eq!(elapsed(Duration::from_secs(3_725)), "1h02m");
    }

    #[test]
    fn a_step_reads_back_from_its_line() {
        let step = Step::new("evaluation 14/100, best distance 3")
            .with_done(14)
            .with_total(100);
        let line = serde_json::to_string(&step).unwrap();
        assert_eq!(serde_json::from_str::<Step>(&line).unwrap(), step);
        let bare: Step = serde_json::from_str(r#"{"message":"packaging"}"#).unwrap();
        assert_eq!(bare, Step::new("packaging"));
    }
}
