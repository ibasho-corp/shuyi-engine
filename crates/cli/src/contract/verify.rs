//! `verify`: the game's play guide, `play.ron` at its root (beside
//! `shuyi.ron`), played and judged by the engine. The file
//! says what the game is (`about`), what holds once it is won (`win`) and
//! once it is lost (`lose`), and its **scenarios**: each a name, the game's
//! start options, a script of steps, and the expectations
//! ([`crate::expect`]) that must hold of the `run` answer's `result` once
//! the steps have played (`/top_screen`, `/scene/data/length`, `/events`,
//! `/frame`, `/log`).
//!
//! ```ron
//! (
//!     about: "Eat food, grow, don't hit a wall or yourself.",
//!     win: [],
//!     lose: [Is("/scene/data/over", "true")],
//!     scenarios: [
//!         (name: "starts at three cells", steps: [act("Confirm")],
//!          expect: [Is("/scene/data/length", "3"), Is("/top_screen", "stage")]),
//!     ],
//! )
//! ```
//!
//! Each scenario plays in a fresh game ([`GameTools::session`]), and the
//! answer passes only when every one does; a failed one names its first
//! expectation that didn't hold, the value found there, and the frame as
//! text. So whether the game does what it must is the engine's verdict,
//! which CI runs again, never an agent's word.
//!
//! A file the engine refused while a scenario played fails it too, whatever
//! its expectations say and whatever the game did with the error
//! ([`refused::recording`]): a game that falls back to a plain look still
//! plays without its art. A file the scenario itself drops on the game is
//! the player's, not the game's, and may be refused.
//!
//! With `guide`, it answers the guide as text instead: `about`, the
//! controls by screen from the game's keymap ([`GameTools::controls`],
//! never written in the file, so they never drift), how it is won and
//! lost, and the scenarios in words. An agent reads it first.
//!
//! A game with no `play.ron` passes with a limit saying so; one that
//! doesn't read fails with its file and line, and `check` fails on it too
//! ([`problems`]). A scenario's `until`, a condition to play on until,
//! isn't played yet: such a scenario fails, saying so ([`NEEDS_UNTIL`]).
//!
//! With `complete`, it checks the game against its ship bar too, the
//! file's `ship:` ([`ship`]): every part a finished game has, each read
//! through the game's tools, each failure with its problem code.

pub mod ship;

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use shuyi_assets::ContentError;
use shuyi_assets::error::codes::PARSE;
use shuyi_assets::refused;
use shuyi_assets::ron::parse_ron_implicit_some;
use shuyi_platform::dropped::{DROPPED_LAYER, DroppedFile};
use shuyi_ui::input::fit::ScreenKeys;

pub use self::ship::{Levels, Ship, ShipVerdict, Waived};
use super::export::ExportInput;
use super::replay::{PanicAt, caught};
use super::run::{self, check_actions, run_output};
use super::{Answer, Op, Problem, codes};
use crate::expect::{Expect, holds};
use crate::frame_png::{self, Script, Step};
use crate::game::{GameArg, GameTools, check_start, is_unsupported};
use crate::progress;

/// The play guide's file, at the project's root.
pub const FILE: &str = "play.ron";

/// The limit of a game with no [`FILE`].
pub const NO_FILE: &str =
    "no play.ron at the game's root: no scenarios to play (`verify --guide` says how to write one)";

/// What a scenario with `until` fails with.
pub const NEEDS_UNTIL: &str =
    "needs 3469's until step, which isn't played yet: wait with a `wait(<seconds>)` step instead";

/// A game's play guide, [`FILE`], as written.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
// Read from the file only, never built: it grows with the file (ADR-0039).
#[non_exhaustive]
pub struct PlayFile {
    /// What the game is and how it is played, in a sentence or two.
    pub about: String,
    /// What holds once the game is won; empty if it is never won.
    #[serde(default)]
    pub win: Vec<Expect>,
    /// What holds once the game is lost; empty if it is never lost.
    #[serde(default)]
    pub lose: Vec<Expect>,
    /// The scenarios `verify` plays, in order.
    #[serde(default)]
    pub scenarios: Vec<Scenario>,
    /// The bar `verify --complete` checks the game at ([`ship`]); the
    /// engine's defaults if left out.
    #[serde(default)]
    pub ship: Option<Ship>,
}

impl PlayFile {
    /// What a game with no [`FILE`] is checked as by `verify --complete`:
    /// no `about`, no ends, no scenarios, the bar's defaults.
    fn none() -> Self {
        Self {
            about: String::new(),
            win: Vec::new(),
            lose: Vec::new(),
            scenarios: Vec::new(),
            ship: None,
        }
    }
}

/// One scenario of a [`PlayFile`].
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
// Read from the file only, never built: it grows with the file (ADR-0039).
#[non_exhaustive]
pub struct Scenario {
    /// Its name, unique in the file: what a failure and `--scenario` name.
    pub name: String,
    /// The game's start options (`(flag: "--stage")`), in order.
    #[serde(default)]
    pub start: Vec<GameArg>,
    /// The steps played, as the contract's script writes them in RON:
    /// `act("Confirm")`, `keys("Enter Up")`, `wait(0.5)`.
    #[serde(default)]
    pub steps: Vec<Step>,
    /// A condition to play on until: read as any value until it has its
    /// shape, and refused ([`NEEDS_UNTIL`]). Private: its type is RON's,
    /// which the public API doesn't name ([`has_until`](Self::has_until)).
    #[serde(default)]
    until: Option<ron::Value>,
    /// What must hold of the `run` answer's `result` after the steps.
    #[serde(default)]
    pub expect: Vec<Expect>,
}

impl Scenario {
    /// Whether it has an `until`, which isn't played yet ([`NEEDS_UNTIL`]).
    pub fn has_until(&self) -> bool {
        self.until.is_some()
    }
}

/// What `verify` plays.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct VerifyInput {
    /// Only these scenarios; every one if empty.
    pub scenarios: Vec<String>,
    /// The guide as text, playing nothing.
    pub guide: bool,
    /// The ship bar too, `play.ron`'s `ship:`.
    pub complete: bool,
}

/// What `verify` found.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct VerifyOutput {
    /// Each scenario played, in the file's order; none with `guide`.
    pub scenarios: Vec<ScenarioVerdict>,
    /// With `guide`, the guide as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<String>,
    /// With `complete`, each part of the ship bar, in order; each that
    /// fails with its problem code.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ship: Vec<ShipVerdict>,
}

/// How one scenario went.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct ScenarioVerdict {
    /// Its name.
    pub name: String,
    /// Whether every expectation held.
    pub passed: bool,
    /// `won` when the file's `win` held at its end, `lost` when its `lose`
    /// did; left out when neither (or the scenario didn't play).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// Why it failed, if it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<Failure>,
    /// What its run couldn't show, as `run`'s limits say it: the frames
    /// after the game asked to quit, the log's dropped lines, no scene.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub limits: Vec<String>,
}

/// Why a scenario failed: its first expectation that didn't hold, or what
/// stopped it before its expectations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Failure {
    /// The expectation, as the file writes it (`Is("/scene/data/length",
    /// "4")`); left out when the scenario didn't play to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expectation: Option<String>,
    /// What didn't hold, or what stopped it.
    pub why: String,
    /// The value at the expectation's pointer, if there was one (`null`
    /// too: a present `null` reads back as `Some`).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub found: Option<Value>,
    /// The last frame, as text (its characters, without the colours).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
}

/// Any value that is there, `null` too, as `Some`: an absent field is
/// `None` by its `default`.
fn present<'de, D: serde::Deserializer<'de>>(value: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(value).map(Some)
}

/// The play guide of the project at `root`: `None` if it has no [`FILE`],
/// else the file read and checked, or its first problem, with its line
/// where it has one.
///
/// # Errors
/// The file doesn't read as RON of a [`PlayFile`] (an unknown field, a
/// step or an expectation misspelled), names a scenario twice or none, or
/// has a step that can't play ([`Script::check`]).
pub fn read(root: &Path) -> Result<Option<PlayFile>, ContentError> {
    let path = root.join(FILE);
    let failed = |message: String| ContentError::new(FILE, message).with_code(PARSE);
    // Only no entry at all is no guide: a link to nothing is a broken one.
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(failed(e.to_string())),
        Ok(_) => {}
    }
    match fs::metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(failed(
                "play.ron is a link to nothing: point it at the guide, or remove it".to_owned(),
            ));
        }
        Err(e) => return Err(failed(e.to_string())),
        Ok(found) if !found.is_file() => {
            return Err(failed(
                "play.ron is no file: a folder or another kind".to_owned(),
            ));
        }
        Ok(_) => {}
    }
    if !frame_png::inside(root, &path) {
        return Err(failed(
            "play.ron is a link to a file outside the game's folder: keep the guide in it"
                .to_owned(),
        ));
    }
    let text = fs::read_to_string(&path).map_err(|e| failed(e.to_string()))?;
    parse(&text).map(Some)
}

/// `text`, a [`FILE`], read and checked as [`read`] does.
///
/// # Errors
/// As [`read`]'s.
pub fn parse(text: &str) -> Result<PlayFile, ContentError> {
    let file: PlayFile = parse_ron_implicit_some(FILE, text)?;
    let declared = names_declared(text);
    let mut seen: Vec<&str> = Vec::new();
    for (i, scenario) in file.scenarios.iter().enumerate() {
        let name = scenario.name.as_str();
        let at = |message: String| {
            let error = ContentError::new(FILE, message).with_code(PARSE);
            match declared.get(i) {
                Some(&line) => error.at(line, None),
                None => error,
            }
        };
        if name.trim().is_empty() {
            return Err(at("a scenario has no name".to_owned()));
        }
        if seen.contains(&name) {
            return Err(at(format!("scenario {name:?} is named twice")));
        }
        seen.push(name);
        Script::new(scenario.steps.clone())
            .check()
            .map_err(|e| at(format!("scenario {name:?}: {e}")))?;
        for (n, step) in scenario.steps.iter().enumerate() {
            if let Step::Drop(path) = step
                && leaves_the_game(path)
            {
                let step = n + 1;
                return Err(at(format!(
                    "scenario {name:?}: step {step}: drop: {path} leaves the game's folder: a \
                     play guide drops only the game's own files"
                )));
            }
        }
    }
    if let Some(bar) = &file.ship {
        ship::check(bar)?;
    }
    Ok(file)
}

/// The 1-based line of each scenario's `name:` in `text`, in order: the
/// lines whose code (before a `//` comment) has a `name` field. A file
/// that reads names every scenario this way, and `about` and the other
/// fields have other names, so the `n`th is the `n`th scenario's.
fn names_declared(text: &str) -> Vec<u32> {
    let mut lines = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or_default();
        let mut rest = code;
        while let Some(at) = rest.find("name") {
            let before = rest.get(..at).and_then(|b| b.chars().next_back());
            let after = rest.get(at + "name".len()..).unwrap_or_default();
            let field = before.is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
                && after.trim_start().starts_with(':');
            if field && let Ok(line) = u32::try_from(i + 1) {
                lines.push(line);
            }
            rest = after;
        }
    }
    lines
}

/// `check`'s problems with the project at `root`'s [`FILE`]: none if it
/// reads, or has none.
pub fn problems(root: &Path) -> Vec<ContentError> {
    read(root).err().into_iter().collect()
}

/// `verify`: plays the scenarios of the play guide of the project at
/// `root` in `game` and judges them, or with `guide`, answers the guide.
/// With `complete`, it checks the ship bar too, its web export built by
/// `export web`, `--release` with [`ship::Ship::web_release`].
pub fn verify(game: &dyn GameTools, root: &Path, input: &VerifyInput) -> Answer<VerifyOutput> {
    verify_with(game, root, input, &|web| ship::exported(game, root, web))
}

/// As [`verify`], with `web` to build the export the bar asks for.
pub(crate) fn verify_with(
    game: &dyn GameTools,
    root: &Path,
    input: &VerifyInput,
    web: &dyn Fn(&ExportInput) -> Result<(), String>,
) -> Answer<VerifyOutput> {
    if input.complete && (input.guide || !input.scenarios.is_empty()) {
        return Answer::failed(
            Op::Verify,
            codes::WRONG_ARGUMENTS,
            "--complete plays every scenario and plays no guide: leave out --scenario and \
             --guide",
        );
    }
    let file = match read(root) {
        Ok(file) => file,
        Err(e) => {
            let code = e.code.unwrap_or(PARSE);
            return Answer::failed(Op::Verify, code, Problem::from(&e).to_string());
        }
    };
    if input.guide {
        let (guide, limits) = guide(game, file.as_ref());
        let output = VerifyOutput {
            scenarios: Vec::new(),
            guide: Some(guide),
            ship: Vec::new(),
        };
        return Answer::new(Op::Verify, true, output, limits);
    }
    let mut limits = Vec::new();
    let file = match file {
        Some(file) => file,
        None if input.complete => {
            limits.push(NO_FILE.to_owned());
            PlayFile::none()
        }
        None => {
            return Answer::new(
                Op::Verify,
                true,
                VerifyOutput::default(),
                vec![NO_FILE.to_owned()],
            );
        }
    };
    let unknown: Vec<&str> = (input.scenarios.iter())
        .filter(|name| !file.scenarios.iter().any(|s| &s.name == *name))
        .map(String::as_str)
        .collect();
    if !unknown.is_empty() {
        let names: Vec<&str> = file.scenarios.iter().map(|s| s.name.as_str()).collect();
        let error = format!(
            "no scenario {} in play.ron; its scenarios are {}",
            quoted(&unknown),
            quoted(&names)
        );
        return Answer::failed(Op::Verify, codes::WRONG_ARGUMENTS, error);
    }
    let mut verdicts = Vec::new();
    let chosen: Vec<&Scenario> = (file.scenarios.iter())
        .filter(|s| input.scenarios.is_empty() || input.scenarios.contains(&s.name))
        .collect();
    let total = u64::try_from(chosen.len()).unwrap_or(u64::MAX);
    for (at, scenario) in (1..).zip(chosen) {
        let step = progress::Step::new(format!("scenario {at}/{total}: {}", scenario.name))
            .with_done(at - 1)
            .with_total(total);
        progress::report(&step);
        match play(game, root, &file, scenario) {
            Ok(verdict) => verdicts.push(verdict),
            Err(e) => return Answer::failed(Op::Verify, codes::NOT_OFFERED, e),
        }
    }
    if file.scenarios.is_empty() && !limits.iter().any(|l| l == NO_FILE) {
        limits.push("play.ron has no scenarios: nothing was played".to_owned());
    }
    let bar = if input.complete {
        let asked = ship::web_input(file.ship.as_ref());
        ship::bar(game, root, &file, &verdicts, &|| web(&asked))
    } else {
        Vec::new()
    };
    let ok = verdicts.iter().all(|v| v.passed) && bar.iter().all(|v| v.passed);
    let output = VerifyOutput {
        scenarios: verdicts,
        guide: None,
        ship: bar,
    };
    Answer::new(Op::Verify, ok, output, limits)
}

/// `names`, each quoted, joined with commas.
fn quoted(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
    quoted.join(", ")
}

/// What `play` gives, and each file of the game the engine refused while it
/// ran ([`refused::recording`]). A file that `steps` drop on the game is
/// left out, by its name or in the layer the game made of it
/// ([`DroppedFile::layer`]).
fn heard<'a, T>(
    steps: impl IntoIterator<Item = &'a Step>,
    play: impl FnOnce() -> T,
) -> (T, Vec<ContentError>) {
    let (value, mut refused) = refused::recording(play);
    if !refused.is_empty() {
        for step in steps {
            let Step::Drop(path) = step else { continue };
            let dropped = DroppedFile::new(path, Vec::new());
            let layered = format!("{DROPPED_LAYER}/{}", dropped.name());
            refused.retain(|e| e.file != dropped.name() && e.file != layered);
        }
    }
    (value, refused)
}

/// What a play fails with for the files `refused`, each with its place,
/// code and message, then `other`, what else failed it, if anything did;
/// left out when it only says the same (a game that didn't start for such a
/// file).
fn refused_text(refused: &[ContentError], other: &str) -> String {
    let files: Vec<String> = refused
        .iter()
        .map(|e| Problem::from(e).to_string())
        .collect();
    let mut why = format!("the engine refused a file: {}", files.join("; "));
    let same = refused.iter().all(|e| other.contains(&e.to_string()));
    if !other.is_empty() && !same {
        // Writing to a `String` can't fail.
        let _ = write!(why, "; and {other}");
    }
    why
}

/// `verdict`, failed for the files `refused` while it played, if any. A
/// failure it had already stays, after them ([`refused_text`]).
fn with_refused(mut verdict: ScenarioVerdict, refused: &[ContentError]) -> ScenarioVerdict {
    if refused.is_empty() {
        return verdict;
    }
    verdict.passed = false;
    let mut failure = verdict.failure.take().unwrap_or(Failure {
        expectation: None,
        why: String::new(),
        found: None,
        frame: None,
    });
    failure.why = refused_text(refused, &failure.why);
    verdict.failure = Some(failure);
    verdict
}

/// `scenario` of `file` played as [`play_through`] says, and failed for each
/// file of the game the engine refused meanwhile.
fn play(
    game: &dyn GameTools,
    root: &Path,
    file: &PlayFile,
    scenario: &Scenario,
) -> Result<ScenarioVerdict, String> {
    let (played, refused) = heard(&scenario.steps, || play_through(game, root, file, scenario));
    played.map(|verdict| with_refused(verdict, &refused))
}

/// `scenario` of `file` played in a fresh game of `game`, from the
/// project's folder `root`, and judged; an error if the game's tools don't
/// offer a game to play ([`GameTools::session`]). A step that can't play
/// as it comes (a file it drops that can't be read, an action a layout it
/// switched to doesn't bind) fails the scenario with the step and the
/// frame it stopped on, and a game that panics fails it with the panic.
fn play_through(
    game: &dyn GameTools,
    root: &Path,
    file: &PlayFile,
    scenario: &Scenario,
) -> Result<ScenarioVerdict, String> {
    let stopped = |why: String| ScenarioVerdict {
        name: scenario.name.clone(),
        passed: false,
        outcome: None,
        failure: Some(Failure {
            expectation: None,
            why,
            found: None,
            frame: None,
        }),
        limits: Vec::new(),
    };
    if scenario.has_until() {
        return Ok(stopped(format!("until: {NEEDS_UNTIL}")));
    }
    if let Err(e) = check_start(game.frame_options(), &scenario.start) {
        return Ok(stopped(format!("start: {e}")));
    }
    let script = match frame_png::check_at(&Script::new(scenario.steps.clone()), root) {
        Ok(script) => script,
        Err(e) => return Ok(stopped(e)),
    };
    let mut session = match caught(|| game.session(&scenario.start)) {
        Ok(Ok(session)) => session,
        Ok(Err(e)) if is_unsupported(&e) => return Err(e),
        Ok(Err(e)) => return Ok(stopped(e)),
        Err(panic) => return Ok(stopped(panicked(panic))),
    };
    // A step that can't play is the play's error; `caught` is for the
    // game's own panics.
    let played = caught(|| {
        check_actions(&*session, &script)?;
        session.play(&script).map_err(|e| {
            let frame = session.frame_count();
            format!("{e} ({})", run::stopped_on(frame))
        })?;
        Ok(run_output(&*session))
    });
    let (output, limits) = match played {
        Ok(Ok(played)) => played,
        Ok(Err(e)) => return Ok(stopped(e)),
        Err(panic) => return Ok(stopped(panicked(panic))),
    };
    let frame = characters(&output.frame);
    // A struct of strings, numbers and lists: serializing can't fail.
    let answer = serde_json::to_value(&output).unwrap_or_default();
    let all = |expects: &[Expect]| {
        !expects.is_empty() && expects.iter().all(|e| holds(&answer, e).is_ok())
    };
    let outcome = if all(&file.win) {
        Some("won".to_owned())
    } else if all(&file.lose) {
        Some("lost".to_owned())
    } else {
        None
    };
    let failure = scenario.expect.iter().find_map(|expect| {
        holds(&answer, expect).err().map(|why| Failure {
            expectation: Some(expect.to_string()),
            why,
            found: answer.pointer(expect.pointer()).cloned(),
            frame: Some(frame.clone()),
        })
    });
    // A game that quit before the steps ended passes only a scenario about
    // quitting: one that reads `/quit`.
    let about_quitting = scenario
        .expect
        .iter()
        .any(|e| e.pointer().starts_with("/quit"));
    let failure = failure.or_else(|| {
        let frame_quit = output.quit.filter(|_| !about_quitting)?;
        Some(Failure {
            expectation: None,
            why: format!(
                "the game asked to quit on frame {frame_quit}, and no expectation reads /quit: \
                 expect Has(\"/quit\") if it should"
            ),
            found: None,
            frame: Some(frame.clone()),
        })
    });
    Ok(ScenarioVerdict {
        name: scenario.name.clone(),
        passed: failure.is_none(),
        outcome,
        failure,
        limits,
    })
}

/// What a scenario whose game panicked fails with: the panic and its place.
fn panicked(panic: PanicAt) -> String {
    let place = panic.location.map_or_default(|at| format!(" at {at}"));
    format!("the game panicked{place}: {}", panic.message)
}

/// Whether a `drop` step's `path` leaves the game's folder: from a root
/// (`/` or `\`), from a drive (`C:`), or with a `..`, read the same on
/// every system, as a play guide is shared between them. A play guide
/// drops only the game's own files, so running `verify` never hands the
/// game a file elsewhere on the machine.
fn leaves_the_game(path: &str) -> bool {
    let mut parts = path.split(['/', '\\']);
    path.starts_with(['/', '\\'])
        || parts
            .clone()
            .next()
            .is_some_and(|first| first.contains(':'))
        || parts.any(|part| part == "..")
}

/// A frame's snapshot text without its colours and legend: its
/// characters alone. The colours have a line for each line of
/// characters, so the colours' header is the one whose lines after it
/// end, as many later, at the legend's header or the text's end: a row of
/// the frame that reads `--- colours ---` is never taken for it.
fn characters(snapshot: &str) -> String {
    let lines: Vec<&str> = snapshot.lines().collect();
    let header = (0..lines.len()).find(|&rows| {
        lines[rows] == "--- colours ---"
            && lines
                .get(2 * rows + 1)
                .is_none_or(|line| *line == "--- legend ---")
    });
    match header {
        Some(rows) => lines[..rows].join("\n"),
        None => snapshot.to_owned(),
    }
}

/// The guide to `game` and its play guide `file`, as text, with what it
/// couldn't say.
pub fn guide(game: &dyn GameTools, file: Option<&PlayFile>) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut limits = Vec::new();
    // Writing to a `String` can't fail.
    if let Some(file) = file {
        let _ = writeln!(out, "about: {}", file.about);
    } else {
        let _ = writeln!(out, "about: (no play.ron: write one at the game's root)");
        limits.push(NO_FILE.to_owned());
    }
    let _ = writeln!(
        out,
        "\ncontrols, by screen (the keymap file's default keys):"
    );
    match game.controls() {
        Some(Ok(controls)) => {
            let listed = controls.listed();
            if listed.is_empty() {
                let _ = writeln!(out, "  (the game's controls list no keys)");
            }
            out.push_str(&controls_text(&listed));
        }
        Some(Err(e)) => {
            let _ = writeln!(out, "  (the keymap didn't load: {e})");
            limits.push(format!("the controls aren't listed: {e}"));
        }
        None => {
            let _ = writeln!(out, "  (the game's tools don't list them)");
            limits.push(
                "the controls aren't listed: the game's tools don't offer them \
                 (GameTools::controls)"
                    .to_owned(),
            );
        }
    }
    let Some(file) = file else {
        return (out, limits);
    };
    let ends = |expects: &[Expect], never: &str| {
        if expects.is_empty() {
            never.to_owned()
        } else {
            let words: Vec<String> = expects.iter().map(Expect::words).collect();
            words.join(" and ")
        }
    };
    let _ = writeln!(out, "\nwon when: {}", ends(&file.win, "never (no win)"));
    let _ = writeln!(out, "lost when: {}", ends(&file.lose, "never (no loss)"));
    if let Some(ship) = file.ship.as_ref().filter(|ship| !ship.not_ours.is_empty()) {
        let _ = writeln!(out, "\nwaived in the ship bar (ship.not_ours):");
        for (part, reason) in &ship.not_ours {
            let _ = writeln!(out, "  - {part}: waived: {reason}");
        }
    }
    let _ = writeln!(
        out,
        "\nscenarios (`verify` plays each in a fresh game and judges it):"
    );
    if file.scenarios.is_empty() {
        let _ = writeln!(out, "  (none yet: add one for each thing the game must do)");
    }
    for scenario in &file.scenarios {
        let _ = writeln!(out, "  - {}: {}", scenario.name, scenario_words(scenario));
    }
    if let Some(bar) = &file.ship {
        out.push_str(&ship_facts(bar));
    }
    (out, limits)
}

/// The guide's lines for what `bar` sets beside the engine's defaults in
/// what the ship bar reads and builds.
fn ship_facts(bar: &ship::Ship) -> String {
    let mut out = String::new();
    // Writing to a `String` can't fail.
    if bar.audio_file != ship::Ship::default().audio_file {
        let _ = writeln!(out, "audio manifest (ship.audio_file): {}", bar.audio_file);
    }
    if bar.web_release {
        let _ = writeln!(
            out,
            "web export (ship.web_release): a release build, which needs wasm-opt"
        );
    }
    out
}

/// Each screen of `listed` with its actions' keys and buttons, a line an
/// action.
fn controls_text(listed: &[ScreenKeys]) -> String {
    let mut out = String::new();
    for screen in listed {
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "  {}:", screen.screen);
        for action in &screen.actions {
            let keys = if action.keys.is_empty() {
                "no key".to_owned()
            } else {
                action.keys.join(", ")
            };
            let _ = write!(out, "    {}: {keys}", action.action);
            if !action.buttons.is_empty() {
                let _ = write!(out, "; pad {}", action.buttons.join(", "));
            }
            out.push('\n');
        }
    }
    out
}

/// What `scenario` plays and expects, in words.
fn scenario_words(scenario: &Scenario) -> String {
    let mut parts = Vec::new();
    if !scenario.start.is_empty() {
        let options: Vec<String> = (scenario.start.iter())
            .map(|arg| match &arg.value {
                Some(value) => format!("{} {value}", arg.flag),
                None => arg.flag.clone(),
            })
            .collect();
        parts.push(format!("start with {}", options.join(" ")));
    }
    if scenario.steps.is_empty() {
        parts.push("play nothing".to_owned());
    } else {
        let steps: Vec<String> = scenario.steps.iter().map(step_words).collect();
        parts.push(steps.join(", "));
    }
    if scenario.has_until() {
        parts.push("until a condition (not played yet)".to_owned());
    }
    if scenario.expect.is_empty() {
        parts.push("expect nothing".to_owned());
    } else {
        let expects: Vec<String> = scenario.expect.iter().map(Expect::words).collect();
        parts.push(format!("then {}", expects.join(" and ")));
    }
    parts.join("; ")
}

/// What a click is called.
fn click_words(right: bool, double: bool) -> &'static str {
    match (right, double) {
        (false, false) => "click",
        (true, false) => "right-click",
        (false, true) => "double-click",
        (true, true) => "double right-click",
    }
}

/// `step` in words: `press Confirm`, `wait 0.5 s`.
fn step_words(step: &Step) -> String {
    match step {
        Step::Keys(keys) => format!("keys {keys}"),
        Step::Pad(buttons) => format!("pad {buttons}"),
        Step::Act(action) => format!("press {action}"),
        Step::Wait(seconds) => format!("wait {seconds} s"),
        Step::Crank(degrees) => format!("crank {degrees} degrees"),
        Step::Debug(channels) => format!("debug {channels}"),
        Step::Drop(file) => format!("drop {file}"),
        Step::Down(keys) => format!("hold down {keys}"),
        Step::Up(keys) => format!("let go of {keys}"),
        Step::PadDown(buttons) => format!("hold down pad {buttons}"),
        Step::PadUp(buttons) => format!("let go of pad {buttons}"),
        Step::ActDown(action) => format!("hold down {action}"),
        Step::ActUp(action) => format!("let go of {action}"),
        Step::Hold {
            keys,
            pad,
            act,
            seconds,
        } => format!("hold {keys}{pad}{act} {seconds} s"),
        Step::Point { x, y } => format!("point at {x},{y}"),
        Step::Click {
            x,
            y,
            right,
            double,
        } => format!("{} {x},{y}", click_words(*right, *double)),
        Step::ClickText {
            text,
            right,
            double,
        } => format!("{} \"{text}\"", click_words(*right, *double)),
        Step::ClickHit {
            widget,
            item,
            right,
            double,
        } => format!("{} item {widget}:{item}", click_words(*right, *double)),
        Step::Wheel(notches) => format!("wheel {notches}"),
        Step::LeavePointer => "the pointer leaves".to_owned(),
        Step::PointerDown => "press the pointer".to_owned(),
        Step::PointerUp => "let the pointer go".to_owned(),
        other => format!("{other:?}"),
    }
}

/// `verify`'s answer for people: the guide, or a line a scenario and why
/// each failed one did, then how many passed.
pub fn text(output: &VerifyOutput) -> String {
    if let Some(guide) = &output.guide {
        return guide.clone();
    }
    let mut out = String::new();
    for verdict in &output.scenarios {
        let mark = if verdict.passed { "pass" } else { "FAIL" };
        // Writing to a `String` can't fail.
        let _ = write!(out, "{mark}  {}", verdict.name);
        if let Some(outcome) = &verdict.outcome {
            let _ = write!(out, " ({outcome})");
        }
        out.push('\n');
        if let Some(failure) = &verdict.failure {
            if let Some(expectation) = &failure.expectation {
                let _ = writeln!(out, "      expected {expectation}");
            }
            let _ = writeln!(out, "      {}", failure.why);
            if let Some(frame) = &failure.frame {
                let _ = writeln!(out, "      the frame:");
                for line in frame.lines() {
                    let _ = writeln!(out, "      | {line}");
                }
            }
        }
        for limit in &verdict.limits {
            let _ = writeln!(out, "      limit: {limit}");
        }
    }
    let passed = output.scenarios.iter().filter(|v| v.passed).count();
    let _ = writeln!(
        out,
        "{passed} of {} scenario(s) passed",
        output.scenarios.len()
    );
    if output.ship.is_empty() {
        return out;
    }
    let _ = writeln!(out, "\nthe ship bar (play.ron's ship:):");
    for verdict in &output.ship {
        let mark = if verdict.waived.iter().any(|w| w.part == verdict.item) {
            "waived"
        } else if verdict.passed {
            "pass"
        } else {
            "FAIL"
        };
        let _ = write!(out, "{mark}  {}", verdict.item);
        if let Some(code) = &verdict.code {
            let _ = write!(out, " [{code}]");
        }
        out.push('\n');
        for waived in &verdict.waived {
            let _ = writeln!(out, "      waived {}: {}", waived.part, waived.reason);
        }
        if let Some(why) = &verdict.why {
            let _ = writeln!(out, "      {why}");
        }
        if let Some(code) = &verdict.code {
            let _ = writeln!(out, "      see: shuyi explain {code}");
        }
    }
    let held = output.ship.iter().filter(|v| v.passed).count();
    let _ = writeln!(
        out,
        "{held} of {} part(s) of the bar held",
        output.ship.len()
    );
    out
}

/// `verify`'s input from `args` (without `--json`): `--scenario <name>`,
/// any number of times, and `--guide`.
///
/// # Errors
/// An argument it doesn't take, or `--scenario` with no name.
pub fn parse_args(args: &[String]) -> Result<VerifyInput, String> {
    let mut input = VerifyInput::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--guide" => input.guide = true,
            "--complete" => input.complete = true,
            "--scenario" => match args.next() {
                Some(name) => input.scenarios.push(name.clone()),
                None => return Err("--scenario needs a scenario's name".to_owned()),
            },
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(input)
}

/// `verify`'s usage, run as `command`.
pub fn usage(command: &str) -> String {
    format!(
        "usage: {command} verify [--scenario <name>]... [--guide] [--complete] [--json]\n\
         plays each scenario of the game's play.ron in a fresh game and judges its \
         expectations; ok only when every one holds.\n\
         --scenario <name>  only this scenario (any number of times)\n\
         --guide            the guide as text instead: what the game is, its controls by \
         screen from its keymap, how it is won and lost, the scenarios in words\n\
         --complete         and the ship bar, play.ron's ship: (title, menus, pause, settings, \
         HUD, win, lose, restart, levels, audio, credits, no placeholder, the web export), \
         each failure with its problem code"
    )
}

#[cfg(test)]
mod tests;
