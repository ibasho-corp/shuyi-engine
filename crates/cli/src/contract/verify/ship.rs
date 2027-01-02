//! `verify --complete`: the bar a game ships at, `play.ron`'s `ship:`,
//! each part checked through the game's tools, never its
//! code. The engine fixes what each part means; `ship:` gives only the
//! game's own facts (the steps into play, its screens' names, the HUD's
//! values, where the scene counts the levels), each with the engine's
//! default where it has one, so a file without `ship:` still reads:
//!
//! ```ron
//! ship: (
//!     play: [act("Confirm")],
//!     hud: ["/scene/data/score"],
//!     levels: (at: "/scene/data/levels", min: 3),
//! ),
//! ```
//!
//! A game with no win, loss, restart, levels or key bindings names each
//! in [`Ship::not_ours`], with why: the part is waived, not checked
//! (`rebinding` waives only the key bindings half of `settings`, and only
//! in a game played with the pointer alone, `GameData::is_pointer_only`).
//!
//! ```ron
//! ship: (not_ours: { win: "it never ends" }),
//! ```
//!
//! | Part | Code | Holds when |
//! | ---- | ---- | ---------- |
//! | `title` | `SH2201` | a fresh game's top screen is [`Ship::title`] |
//! | `menus` | `SH2202` | [`Ship::play`], actions and clicks, with a Confirm or a click, leaves the title |
//! | `pause` | `SH2203` | after `play`, [`Ship::pause`] opens [`Ship::pause_screen`], or [`Ship::pause_at`] is `true` |
//! | `settings` | `SH2204` | the game's screens include [`Ship::settings`] and [`Ship::rebinding`] |
//! | `hud` | `SH2205` | after `play`, each of [`Ship::hud`]'s pointers has a value |
//! | `win` | `SH2206` | the file's `win` is written, and a scenario ends won |
//! | `lose` | `SH2207` | the file's `lose` is written, and a scenario ends lost |
//! | `restart` | `SH2208` | after a scenario that ends, [`Ship::restart`] starts a new run |
//! | `levels` | `SH2209` | after `play`, [`Ship::levels`] counts at least its `min` |
//! | `audio` | `SH2210` | [`Ship::audio_file`] names a music cue and a sound cue |
//! | `credits` | `SH2211` | the game's screens include [`Ship::credits`] |
//! | `placeholder` | `SH2212` | no text of the game, nor `about`, holds `{{` or `TODO` |
//! | `web` | `SH2213` | `export web` builds, `--release` with [`Ship::web_release`] |

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use shuyi_assets::ContentError;
use shuyi_assets::error::codes::PARSE;
use shuyi_assets::ron::parse_ron_implicit_some;

use super::{
    FILE, PlayFile, Scenario, ScenarioVerdict, heard, leaves_the_game, panicked, refused_text,
};
use crate::contract::codes::{self, Code};
use crate::contract::export::{self, ExportInput};
use crate::contract::replay::caught;
use crate::contract::run::{check_actions, run_output};
use crate::expect::{Expect, holds};
use crate::frame_png::{self, Script, Step};
use crate::game::GameTools;
use crate::progress;
use crate::project::Project;

/// Where the web export goes, from the game's folder: under `target/`,
/// which git ignores.
pub const WEB_OUT: &str = "target/shuyi/verify/web";

/// What a text that is still a placeholder holds.
pub const PLACEHOLDERS: [&str; 2] = ["{{", "TODO"];

/// How many placeholders a failure names before it counts the rest.
const SHOWN: usize = 5;

/// The parts a game may waive in [`Ship::not_ours`].
const WAIVABLE: [&str; 5] = ["win", "lose", "restart", "levels", "rebinding"];

/// The parts every game has, which none may waive.
const EVERY_GAMES: [&str; 9] = [
    "title",
    "menus",
    "pause",
    "settings",
    "hud",
    "audio",
    "credits",
    "placeholder",
    "web",
];

/// `play.ron`'s `ship:`: the game's own facts the bar is checked with.
/// Every field has a default, the engine's where it has one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
// Read from the file only, never built: it grows with the file (ADR-0039).
#[non_exhaustive]
pub struct Ship {
    /// The screen a fresh game opens on: `"title"`.
    pub title: String,
    /// The steps from the title into play, by the menus: actions and
    /// clicks, with a Confirm or a click. None by default: a stage's part
    /// writes them.
    pub play: Vec<Step>,
    /// The steps that pause in play: `[act("Cancel")]`.
    pub pause: Vec<Step>,
    /// The screen they open: the engine's pause menu, `"pause"`.
    pub pause_screen: String,
    /// Where the scene says play is paused, for a game whose pause is a
    /// mode of the screen in play, not a screen of its own: a pointer into
    /// what `run` answers (`/scene/data/paused`) that is `true` once
    /// [`Ship::pause`] has played. The pause holds by it or by
    /// [`Ship::pause_screen`]. None by default.
    pub pause_at: Option<String>,
    /// The settings screen: the engine's, `"options"`.
    pub settings: String,
    /// The screen that rebinds the keys: the engine's, `"key_bindings"`.
    pub rebinding: String,
    /// The values the HUD shows, as pointers into what `run` answers
    /// once in play (`/scene/data/score`). None by default.
    pub hud: Vec<String>,
    /// The steps that start a new run once a scenario has ended it:
    /// `[act("Confirm")]`, the engine's end of a run's Play again.
    pub restart: Vec<Step>,
    /// Where the scene in play counts the levels, and the fewest the game
    /// ships with. None by default.
    pub levels: Option<Levels>,
    /// The credits' screen: `"credits"`.
    pub credits: String,
    /// The parts the game has none of, each with why:
    /// `{ win: "it never ends" }`. Only `win`, `lose`, `restart`, `levels`
    /// and `rebinding` (the key bindings screen) may be named. None by
    /// default.
    #[serde(deserialize_with = "by_bare_names")]
    pub not_ours: BTreeMap<String, String>,
    /// The audio manifest's path in the game's files: `"audio.ron"`.
    pub audio_file: String,
    /// Whether the web export is built with `--release`, for a game whose
    /// debug build may not leave the machine. It needs `wasm-opt`.
    pub web_release: bool,
}

/// A part's name as a map's key, written bare, as a field is.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct PartName(String);

impl<'de> Deserialize<'de> for PartName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Name;
        impl serde::de::Visitor<'_> for Name {
            type Value = PartName;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a part's name")
            }

            fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<PartName, E> {
                Ok(PartName(name.to_owned()))
            }
        }
        deserializer.deserialize_identifier(Name)
    }
}

/// [`Ship::not_ours`], its keys bare names.
fn by_bare_names<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, String>, D::Error> {
    let parts = BTreeMap::<PartName, String>::deserialize(deserializer)?;
    Ok(parts.into_iter().map(|(name, why)| (name.0, why)).collect())
}

impl Default for Ship {
    fn default() -> Self {
        Self {
            title: "title".to_owned(),
            play: Vec::new(),
            pause: vec![Step::Act("Cancel".to_owned())],
            pause_screen: "pause".to_owned(),
            pause_at: None,
            settings: "options".to_owned(),
            rebinding: "key_bindings".to_owned(),
            hud: Vec::new(),
            restart: vec![Step::Act("Confirm".to_owned())],
            levels: None,
            credits: "credits".to_owned(),
            not_ours: BTreeMap::new(),
            audio_file: shuyi_ui::basic::AUDIO_RON.to_owned(),
            web_release: false,
        }
    }
}

/// Where the scene counts the levels ([`Ship::levels`]).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
// Read from the file only, never built: it grows with the file (ADR-0039).
#[non_exhaustive]
pub struct Levels {
    /// A pointer into what `run` answers once in play: a number, or a
    /// list with an item a level.
    pub at: String,
    /// The fewest levels the game ships with.
    pub min: u64,
}

/// How one part of the bar went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct ShipVerdict {
    /// The part: `title`, `menus`, `pause`, `settings`, `hud`, `win`,
    /// `lose`, `restart`, `levels`, `audio`, `credits`, `placeholder` or
    /// `web`.
    pub item: String,
    /// Whether it holds.
    pub passed: bool,
    /// Its problem code when it doesn't (`SH2203`): `shuyi explain` says
    /// how to fix it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Why it doesn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// What of it the game waived ([`Ship::not_ours`]): the part itself,
    /// which then isn't checked, or `rebinding` on `settings`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waived: Vec<Waived>,
}

/// A part, or half of one, the game says it has none of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Waived {
    /// Its name in `ship.not_ours`: `win`, `rebinding`.
    pub part: String,
    /// Why, in the game's words.
    pub reason: String,
}

impl ShipVerdict {
    /// `item` held.
    fn passed(item: &str) -> Self {
        Self {
            item: item.to_owned(),
            passed: true,
            code: None,
            why: None,
            waived: Vec::new(),
        }
    }

    /// `item` didn't hold, with `code`, for `why`.
    fn failed(item: &str, code: Code, why: String) -> Self {
        Self {
            item: item.to_owned(),
            passed: false,
            code: Some(code.0.to_owned()),
            why: Some(why),
            waived: Vec::new(),
        }
    }

    /// `item` held if `why` is `Ok`, else failed with `code`.
    fn of(item: &str, code: Code, why: Result<(), String>) -> Self {
        match why {
            Ok(()) => Self::passed(item),
            Err(why) => Self::failed(item, code, why),
        }
    }

    /// The verdict with `waived`, if the game waived it.
    fn waiving(mut self, waived: Option<Waived>) -> Self {
        self.waived.extend(waived);
        self
    }
}

/// `ship`'s problems, as [`super::parse`] reports them: a step that can't
/// play, a drop out of the game's folder, a pointer that isn't one.
///
/// # Errors
/// The first problem.
pub fn check(ship: &Ship) -> Result<(), ContentError> {
    let failed = |message: String| Err(ContentError::new(FILE, message).with_code(PARSE));
    for (field, steps) in [
        ("play", &ship.play),
        ("pause", &ship.pause),
        ("restart", &ship.restart),
    ] {
        if let Err(e) = Script::new(steps.clone()).check() {
            return failed(format!("ship.{field}: {e}"));
        }
        if steps
            .iter()
            .any(|step| matches!(step, Step::Drop(path) if leaves_the_game(path)))
        {
            return failed(format!(
                "ship.{field}: a drop leaves the game's folder: a play guide drops only the \
                 game's own files"
            ));
        }
    }
    let pointers = ship.hud.iter().map(|p| ("hud", p));
    let levels = ship.levels.iter().map(|l| ("levels.at", &l.at));
    let paused = ship.pause_at.iter().map(|p| ("pause_at", p));
    for (field, pointer) in pointers.chain(levels).chain(paused) {
        if !pointer.starts_with('/') {
            return failed(format!(
                "ship.{field}: {pointer:?} is no JSON pointer: start it with / \
                 (/scene/data/score)"
            ));
        }
    }
    not_ours(ship)
}

/// [`Ship::not_ours`]'s problems: a name that can't be waived, no reason,
/// or `rebinding` waived by a game that names its own screen for it.
fn not_ours(ship: &Ship) -> Result<(), ContentError> {
    let failed =
        |message: String| Err(ContentError::new(FILE, message).with_code(codes::SHIP_NOT_OURS));
    let may = WAIVABLE.join(", ");
    for (part, reason) in &ship.not_ours {
        if EVERY_GAMES.contains(&part.as_str()) {
            return failed(format!(
                "ship.not_ours: every game has {part}: only {may} can be waived"
            ));
        }
        if !WAIVABLE.contains(&part.as_str()) {
            return failed(format!(
                "ship.not_ours: there is no part named {part:?}: only {may} can be waived"
            ));
        }
        if reason.trim().is_empty() {
            return failed(format!(
                "ship.not_ours: {part} has no reason: say in a few words why the game has none"
            ));
        }
    }
    if ship.not_ours.contains_key("rebinding") && ship.rebinding != Ship::default().rebinding {
        return failed(format!(
            "ship.not_ours waives rebinding, but ship.rebinding names the game's screen for it, \
             {:?}: keep one",
            ship.rebinding
        ));
    }
    Ok(())
}

/// The bar of `file` on `game`, from the project's folder `root`: each
/// part, in the table's order. `verdicts` are its scenarios' (win and
/// lose read their outcomes); `web` builds the web export, or says why it
/// didn't.
pub fn bar(
    game: &dyn GameTools,
    root: &Path,
    file: &PlayFile,
    verdicts: &[ScenarioVerdict],
    web: &dyn Fn() -> Result<(), String>,
) -> Vec<ShipVerdict> {
    let default = Ship::default();
    let ship = file.ship.as_ref().unwrap_or(&default);
    let step = |at: u64, words: &str| {
        progress::report(
            &progress::Step::new(format!("ship bar: {words}"))
                .with_done(at)
                .with_total(3),
        );
    };
    step(0, "playing the game");
    let fresh = played(game, root, &[], &[]);
    let in_play = menus(ship, &fresh).and_then(|()| played(game, root, &[], &[&ship.play]));
    let waived = |part: &str| {
        ship.not_ours.get(part).map(|reason| Waived {
            part: part.to_owned(),
            reason: reason.clone(),
        })
    };
    // A waived part skips its check, whatever the game has.
    let unless_waived =
        |item: &str, code: Code, check: &dyn Fn() -> Result<(), String>| match waived(item) {
            Some(waived) => ShipVerdict::passed(item).waiving(Some(waived)),
            None => ShipVerdict::of(item, code, check()),
        };
    let left_the_title = match &in_play {
        Err(e) => Err(e.clone()),
        Ok(answer) if top(answer) == ship.title => Err(format!(
            "after ship.play the title {:?} is still on top: the steps don't leave it",
            ship.title
        )),
        Ok(_) => Ok(()),
    };
    let mut out = vec![
        ShipVerdict::of("title", codes::SHIP_TITLE, title(ship, &fresh)),
        ShipVerdict::of("menus", codes::SHIP_MENUS, left_the_title),
        ShipVerdict::of(
            "pause",
            codes::SHIP_PAUSE,
            pause(game, root, ship, &in_play),
        ),
        match rebinding_waived(game, ship) {
            Ok(()) => ShipVerdict::of("settings", codes::SHIP_SETTINGS, settings(game, ship))
                .waiving(waived("rebinding")),
            Err(why) => ShipVerdict::failed("settings", codes::SHIP_NOT_OURS, why),
        },
        ShipVerdict::of("hud", codes::SHIP_HUD, hud(ship, &in_play)),
        unless_waived("win", codes::SHIP_WIN, &|| {
            ends(&file.win, "win", "won", verdicts)
        }),
        unless_waived("lose", codes::SHIP_LOSE, &|| {
            ends(&file.lose, "lose", "lost", verdicts)
        }),
        unless_waived("restart", codes::SHIP_RESTART, &|| {
            restart(game, root, file, ship, verdicts)
        }),
        unless_waived("levels", codes::SHIP_LEVELS, &|| levels(ship, &in_play)),
    ];
    step(1, "reading the game's files");
    let credits = screen(game, "credits", &ship.credits);
    out.extend([
        ShipVerdict::of("audio", codes::SHIP_AUDIO, audio(game, ship)),
        ShipVerdict::of("credits", codes::SHIP_CREDITS, credits),
        ShipVerdict::of(
            "placeholder",
            codes::SHIP_PLACEHOLDER,
            placeholders(game, file),
        ),
    ]);
    step(2, "building the web export");
    out.push(ShipVerdict::of("web", codes::SHIP_WEB, web()));
    out
}

/// What `run` answers after `parts`, each a list of steps played in
/// turn, in a fresh game started with `start`: the answer after each
/// part, the fresh game's first when `parts` is empty. A step that can't
/// play, a game that panics or won't start, a file of the game the engine
/// refused meanwhile, is the error.
fn played(
    game: &dyn GameTools,
    root: &Path,
    start: &[crate::game::GameArg],
    parts: &[&[Step]],
) -> Result<Value, String> {
    played_each(game, root, start, parts).map(|mut answers| answers.pop().unwrap_or_default())
}

/// As [`played`], every part's answer, in order.
fn played_each(
    game: &dyn GameTools,
    root: &Path,
    start: &[crate::game::GameArg],
    parts: &[&[Step]],
) -> Result<Vec<Value>, String> {
    let scripts = (parts.iter())
        .map(|steps| frame_png::check_at(&Script::new(steps.to_vec()), root))
        .collect::<Result<Vec<_>, _>>()?;
    let play = || {
        let mut session = game.session(start)?;
        let mut answers = Vec::new();
        let answer = |session: &dyn crate::contract::session::Session| {
            // A struct of strings, numbers and lists: serializing can't fail.
            serde_json::to_value(run_output(session).0).unwrap_or_default()
        };
        if scripts.is_empty() {
            answers.push(answer(&*session));
        }
        for script in &scripts {
            check_actions(&*session, script)?;
            session.play(script)?;
            answers.push(answer(&*session));
        }
        Ok(answers)
    };
    let (run, refused) = heard(parts.iter().copied().flatten(), || caught(play));
    let run = run.unwrap_or_else(|panic| Err(panicked(panic)));
    if refused.is_empty() {
        return run;
    }
    Err(refused_text(&refused, &run.err().unwrap_or_default()))
}

/// The top screen of `answer`, `run`'s.
fn top(answer: &Value) -> &str {
    answer
        .get("top_screen")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// `title`: the fresh game's top screen is the title.
fn title(ship: &Ship, fresh: &Result<Value, String>) -> Result<(), String> {
    let fresh = fresh
        .as_ref()
        .map_err(|e| format!("a fresh game failed: {e}"))?;
    match top(fresh) {
        shown if shown == ship.title => Ok(()),
        shown => Err(format!(
            "a fresh game opens on {shown:?}, not on the title {:?} (ship.title)",
            ship.title
        )),
    }
}

/// `menus`, before the steps play: they are there, actions and clicks
/// only, with a Confirm or a click, and the fresh game starts.
fn menus(ship: &Ship, fresh: &Result<Value, String>) -> Result<(), String> {
    if ship.play.is_empty() {
        return Err(
            "ship.play is empty: write the steps from the title into play, the menus' \
             act(\"Confirm\") and the moves between their rows"
                .to_owned(),
        );
    }
    let click = |s: &Step| {
        matches!(
            s,
            Step::Click { .. } | Step::ClickText { .. } | Step::ClickHit { .. }
        )
    };
    if let Some((n, step)) = (1..)
        .zip(&ship.play)
        .find(|(_, s)| !matches!(s, Step::Act(_) | Step::Wait(_)) && !click(s))
    {
        return Err(format!(
            "ship.play's step {n} is {step:?}: the menus are worked with the player's actions \
             (act(\"Confirm\")) or clicks, never their keys"
        ));
    }
    if !ship
        .play
        .iter()
        .any(|s| click(s) || matches!(s, Step::Act(a) if a == "Confirm"))
    {
        return Err(
            "ship.play has no act(\"Confirm\") and no click: a menu is chosen by one".to_owned(),
        );
    }
    fresh
        .as_ref()
        .map(drop)
        .map_err(|e| format!("a fresh game failed: {e}"))
}

/// `play`'s answer, or why play wasn't reached: steps that can't play,
/// or the title still on top.
fn reached<'a>(ship: &Ship, in_play: &'a Result<Value, String>) -> Result<&'a Value, String> {
    let answer = in_play
        .as_ref()
        .map_err(|e| format!("play wasn't reached (menus): {e}"))?;
    if top(answer) == ship.title {
        return Err(format!(
            "play wasn't reached: after ship.play the title {:?} is still on top",
            ship.title
        ));
    }
    Ok(answer)
}

/// `pause`: in play, the pause steps open the pause screen, or the scene
/// says play is paused at `pause_at`.
fn pause(
    game: &dyn GameTools,
    root: &Path,
    ship: &Ship,
    in_play: &Result<Value, String>,
) -> Result<(), String> {
    reached(ship, in_play)?;
    if ship.pause.is_empty() {
        return Err("ship.pause is empty: write the steps that pause in play".to_owned());
    }
    let paused = played(game, root, &[], &[&ship.play, &ship.pause])?;
    let shown = top(&paused);
    if shown == ship.pause_screen {
        return Ok(());
    }
    let Some(at) = &ship.pause_at else {
        return Err(format!(
            "in play, ship.pause opens {shown:?}, not the pause screen {:?} (ship.pause_screen)",
            ship.pause_screen
        ));
    };
    match paused.pointer(at) {
        Some(Value::Bool(true)) => Ok(()),
        found => Err(format!(
            "in play, ship.pause opens {shown:?}, not the pause screen {:?} \
             (ship.pause_screen), and {at} (ship.pause_at) is {}, not true",
            ship.pause_screen,
            found.map_or_else(|| "missing".to_owned(), Value::to_string)
        )),
    }
}

/// The names of the screens `game` can show, from its controls.
fn screens(game: &dyn GameTools) -> Result<Vec<String>, String> {
    match game.controls() {
        None => Err(
            "the game's tools don't list its screens (GameTools::controls): offer them".to_owned(),
        ),
        Some(Err(e)) => Err(format!("the game's controls didn't load: {e}")),
        Some(Ok(controls)) => Ok((controls.listed().iter())
            .map(|screen| screen.screen.to_owned())
            .collect()),
    }
}

/// The game has a screen `name`, the bar's `field`.
fn screen(game: &dyn GameTools, field: &str, name: &str) -> Result<(), String> {
    let screens = screens(game)?;
    if screens.iter().any(|s| s == name) {
        return Ok(());
    }
    Err(format!(
        "the game has no screen {name:?} (ship.{field}); its screens are {}",
        listed(&screens)
    ))
}

/// `names`, quoted and joined, or `none`.
fn listed(names: &[String]) -> String {
    if names.is_empty() {
        return "none".to_owned();
    }
    let quoted: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
    quoted.join(", ")
}

/// Whether `ship` may waive `rebinding`, if it does: only a game played
/// with the pointer alone ([`Controls::is_pointer_only`]) has no keys to
/// rebind. Controls that aren't offered or don't load are [`settings`]'s
/// to report.
fn rebinding_waived(game: &dyn GameTools, ship: &Ship) -> Result<(), String> {
    match game.controls() {
        Some(Ok(controls))
            if ship.not_ours.contains_key("rebinding") && !controls.is_pointer_only() =>
        {
            Err(
                "ship.not_ours waives rebinding, but the game doesn't say it is played with the \
                 pointer alone (BasicGame::pointer_only, GameData::is_pointer_only): say it, or \
                 give the game its key bindings screen"
                    .to_owned(),
            )
        }
        _ => Ok(()),
    }
}

/// `settings`: a settings screen and one that rebinds the keys.
fn settings(game: &dyn GameTools, ship: &Ship) -> Result<(), String> {
    let screens = screens(game)?;
    let rebinding =
        (!ship.not_ours.contains_key("rebinding")).then_some(("rebinding", &ship.rebinding));
    let missing: Vec<String> = std::iter::once(("settings", &ship.settings))
        .chain(rebinding)
        .filter(|(_, name)| !screens.contains(name))
        .map(|(field, name)| format!("{name:?} (ship.{field})"))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "the game has no screen {}; its screens are {}",
        missing.join(" nor "),
        listed(&screens)
    ))
}

/// `hud`: each of the HUD's values is in play's answer.
fn hud(ship: &Ship, in_play: &Result<Value, String>) -> Result<(), String> {
    if ship.hud.is_empty() {
        return Err(
            "ship.hud lists no value: write the pointers of the values the HUD shows \
             (/scene/data/score)"
                .to_owned(),
        );
    }
    let answer = reached(ship, in_play)?;
    let missing: Vec<&str> = (ship.hud.iter())
        .filter(|pointer| answer.pointer(pointer).is_none_or(Value::is_null))
        .map(String::as_str)
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "in play, the scene has no value at {}: put the HUD's values in the scene's data",
        missing.join(", ")
    ))
}

/// `win` or `lose` (`side`): the file writes `expects`, and a scenario
/// ends `outcome`.
fn ends(
    expects: &[Expect],
    side: &str,
    outcome: &str,
    verdicts: &[ScenarioVerdict],
) -> Result<(), String> {
    if expects.is_empty() {
        return Err(format!(
            "play.ron's {side} is empty: write what holds once the game is {outcome}"
        ));
    }
    if verdicts
        .iter()
        .any(|v| v.outcome.as_deref() == Some(outcome))
    {
        return Ok(());
    }
    Err(format!(
        "no scenario of play.ron ends {outcome}: add one that plays to it"
    ))
}

/// `restart`: after the first scenario that ends (lost first, then won),
/// the restart steps start a new run.
fn restart(
    game: &dyn GameTools,
    root: &Path,
    file: &PlayFile,
    ship: &Ship,
    verdicts: &[ScenarioVerdict],
) -> Result<(), String> {
    if ship.restart.is_empty() {
        return Err("ship.restart is empty: write the steps that start a new run".to_owned());
    }
    let ended = |outcome: &str| {
        verdicts
            .iter()
            .find(|v| v.outcome.as_deref() == Some(outcome))
    };
    let Some(verdict) = ended("lost").or_else(|| ended("won")) else {
        return Err(
            "no scenario of play.ron ends won or lost, to start again after: add one".to_owned(),
        );
    };
    let Some(scenario) = file.scenarios.iter().find(|s| s.name == verdict.name) else {
        return Err(format!("no scenario {:?} in play.ron", verdict.name));
    };
    let answers = after(game, root, scenario, &ship.restart)?;
    let Some(again) = answers.last() else {
        return Err("the restart steps answered nothing".to_owned());
    };
    let holds_all =
        |expects: &[Expect]| !expects.is_empty() && expects.iter().all(|e| holds(again, e).is_ok());
    let name = &scenario.name;
    if holds_all(&file.win) || holds_all(&file.lose) {
        return Err(format!(
            "after scenario {name:?} ended, ship.restart left the run ended: win or lose still \
             holds"
        ));
    }
    if top(again) == ship.title {
        return Err(format!(
            "after scenario {name:?} ended, ship.restart went back to the title, not into a \
             new run"
        ));
    }
    Ok(())
}

/// The answers of `scenario`'s steps, then of `steps`, in a fresh game
/// started as the scenario says.
fn after(
    game: &dyn GameTools,
    root: &Path,
    scenario: &Scenario,
    steps: &[Step],
) -> Result<Vec<Value>, String> {
    played_each(game, root, &scenario.start, &[&scenario.steps, steps])
}

/// `levels`: the scene in play counts at least the bar's levels.
fn levels(ship: &Ship, in_play: &Result<Value, String>) -> Result<(), String> {
    let Some(levels) = &ship.levels else {
        return Err(
            "ship.levels isn't written: say where the scene in play counts the levels and the \
             fewest, levels: (at: \"/scene/data/levels\", min: 3)"
                .to_owned(),
        );
    };
    let answer = reached(ship, in_play)?;
    let at = &levels.at;
    let count = match answer.pointer(at) {
        Some(Value::Array(items)) => u64::try_from(items.len()).unwrap_or(u64::MAX),
        Some(Value::Number(n)) if n.as_u64().is_some() => n.as_u64().unwrap_or_default(),
        Some(other) => {
            return Err(format!(
                "in play, {at} is {other}: a whole number or a list, of the levels"
            ));
        }
        None => return Err(format!("in play, the scene has no value at {at}")),
    };
    if count >= levels.min {
        return Ok(());
    }
    Err(format!(
        "in play, {at} counts {count} level(s), fewer than ship.levels.min, {}",
        levels.min
    ))
}

/// The cues of an `audio.ron`, counted: its other fields are `check`'s.
#[derive(Deserialize)]
struct Cues {
    /// Its sound cues.
    #[serde(default)]
    sounds: Vec<ron::Value>,
    /// Its music cues.
    #[serde(default)]
    music: Vec<ron::Value>,
}

/// `audio`: the game's audio manifest, [`Ship::audio_file`], names a
/// music cue and a sound cue.
fn audio(game: &dyn GameTools, ship: &Ship) -> Result<(), String> {
    let file = ship.audio_file.as_str();
    let baked = game
        .bake(None)
        .map_err(|e| format!("the game's files couldn't be read: {e}"))?;
    let Some(text) = baked.bundle.file(file) else {
        return Err(format!(
            "the game's files have no {file} (ship.audio_file): write its music and sound \
             cues there, or name your manifest as ship.audio_file"
        ));
    };
    let cues: Cues = parse_ron_implicit_some(file, &text).map_err(|e| e.to_string())?;
    let missing: Vec<&str> = [
        ("music", cues.music.is_empty()),
        ("sound", cues.sounds.is_empty()),
    ]
    .into_iter()
    .filter(|&(_, none)| none)
    .map(|(kind, _)| kind)
    .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{file} names no {} cue: add one, and play it",
        missing.join(" nor ")
    ))
}

/// `placeholder`: no text of the game's languages, nor the file's
/// `about`, holds one of [`PLACEHOLDERS`].
fn placeholders(game: &dyn GameTools, file: &PlayFile) -> Result<(), String> {
    let lang = game
        .lang()
        .map_err(|e| format!("the game's text didn't load: {e}"))?;
    let is_placeholder = |text: &str| PLACEHOLDERS.iter().any(|p| text.contains(p));
    let mut found: Vec<String> = Vec::new();
    if is_placeholder(&file.about) {
        found.push(format!("{FILE}'s about"));
    }
    for (at, text) in lang.lang.texts() {
        if is_placeholder(text) {
            found.push(format!("{} {:?}", at.path(), at.key));
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let more = found.len().saturating_sub(SHOWN);
    found.truncate(SHOWN);
    let mut places = found.join(", ");
    if more > 0 {
        // Writing to a `String` can't fail.
        let _ = write!(places, " and {more} more");
    }
    Err(format!(
        "a placeholder ({}) is still in {places}: write the real text",
        PLACEHOLDERS.join(" or ")
    ))
}

/// What the bar exports for its `web` part: into [`WEB_OUT`], a release
/// build with [`Ship::web_release`].
pub(crate) fn web_input(ship: Option<&Ship>) -> ExportInput {
    ExportInput {
        target: "web".to_owned(),
        out: Some(WEB_OUT.to_owned()),
        release: ship.is_some_and(|ship| ship.web_release),
        ..ExportInput::default()
    }
}

/// The web export of the game at `root`, a debug build in [`WEB_OUT`].
///
/// # Errors
/// The project doesn't load, or the export's error.
pub fn web(game: &dyn GameTools, root: &Path) -> Result<(), String> {
    exported(game, root, &web_input(None))
}

/// The export `input` asks of the game at `root`.
///
/// # Errors
/// As [`web`]'s.
pub(crate) fn exported(
    game: &dyn GameTools,
    root: &Path,
    input: &ExportInput,
) -> Result<(), String> {
    let project = Project::load(root)?;
    let answer = export::export(&project, input, Some(game));
    if answer.ok {
        return Ok(());
    }
    let code = answer.code.map_or_default(|code| format!("[{code}] "));
    Err(format!(
        "export web failed: {code}{}",
        answer.error.unwrap_or_else(|| "it found errors".to_owned())
    ))
}

#[cfg(test)]
mod tests;
