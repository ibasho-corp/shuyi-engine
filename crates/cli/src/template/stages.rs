//! The Rust and Markdown `shuyi new` writes from a game's stages (ADR-0042
//! §2, ADR-0186): the flow's list of stages, `crates/game/src/stages.rs`
//! ([`stages_rs`]); the moves between them ([`crossings`]); the test that
//! crosses each ([`moves_rs`]); and the README's section that lists them.
//! The text is laid out as rustfmt lays it out, so each game's
//! `cargo fmt --check` passes.

use std::fmt::Write as _;

/// The module of stage `stage`: its id with `_` for `-`.
pub(super) fn module_of(stage: &str) -> String {
    stage.replace('-', "_")
}

/// One move of a game's flow: from a stage to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Crossing {
    /// The stage it leaves.
    pub from: String,
    /// The stage it goes to.
    pub to: String,
    /// The part that declares it ([`crate::template::Move`]), or `None`
    /// for a door: the action `Travel` takes it.
    pub by: Option<String>,
}

impl Crossing {
    /// Its module, if a part declares it: `<from>_to_<to>`, each with `_`
    /// for `-`, in `crates/game/src/stages/moves/`.
    pub fn module(&self) -> String {
        format!("{}_to_{}", module_of(&self.from), module_of(&self.to))
    }

    /// The file of its steps in the game's test, if a part declares it:
    /// `crates/game/tests/moves/<from>-to-<to>.rs`.
    pub fn steps_file(&self) -> String {
        format!("{MOVES_STEPS}/{}-to-{}.rs", self.from, self.to)
    }

    /// The file of its module, if a part declares it.
    pub(super) fn module_file(&self) -> String {
        format!("crates/game/src/stages/moves/{}.rs", self.module())
    }
}

/// The moves of a game whose stages are `stages`, in order: from each to
/// the next, and from the last back to the first; none with fewer than
/// two stages. Each is a door until a part declares it.
pub fn crossings(stages: &[String]) -> Vec<Crossing> {
    if stages.len() < 2 {
        return Vec::new();
    }
    stages
        .iter()
        .zip(stages.iter().cycle().skip(1))
        .map(|(from, to)| Crossing {
            from: from.clone(),
            to: to.clone(),
            by: None,
        })
        .collect()
}

/// The game's test that crosses every move, which `shuyi new` writes for a
/// game with two stages or more.
pub const GENERATED_MOVES_TEST: &str = "crates/game/tests/moves.rs";

/// The folder of a declared move's steps in the game's test.
pub(super) const MOVES_STEPS: &str = "crates/game/tests/moves";

/// The door's module, which a part's `door` writes.
pub(super) const DOOR: &str = "crates/game/src/stages/door.rs";

/// The flow's module, which a part's `flow` writes.
pub(super) const FLOW: &str = "crates/game/src/stages/flow.rs";

/// `items`, each a line `    <item>` under `head`, then `}`.
fn block(head: &str, items: &[String]) -> String {
    let mut out = format!("{head} {{\n");
    for item in items {
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "    {item}");
    }
    out.push_str("}\n");
    out
}

/// The text of `Own { a, b }`, as rustfmt lays it out at the indent of 4
/// spaces under a `return Ok(`: on one line while its fields take 18
/// characters at most (rustfmt's `struct_lit_width` at a width of 100),
/// else one field a line.
fn own_literal(fields: &[String], indent: &str) -> String {
    let one_line = fields.join(", ");
    if one_line.len() <= 18 {
        return format!("Own {{ {one_line} }}");
    }
    let mut out = "Own {\n".to_owned();
    for field in fields {
        let _ = writeln!(out, "{indent}    {field},");
    }
    out.push_str(indent);
    out.push('}');
    out
}

/// The flow's list of stages ([`GENERATED_STAGES`](super::GENERATED_STAGES)) for `stages`, in the
/// order picked, and their `moves` ([`crossings`], each with the part that
/// declares it, if one does). Each stage is a module `stages/<id with
/// _>.rs` of the game crate that gives its `Own` part of the game's data
/// and its `own` reader, its `first` screen, its `screens`, its
/// `crash_record`, its `Tools` and the `tools` that makes them of the game.
/// With two stages or more, the flow's module `stages/flow.rs` moves
/// between them, which the title starts; each
/// declared move is a module `stages/moves/<from>_to_<to>.rs` that gives
/// `leaves`; a door, the module `stages/door.rs`, which gives the game's
/// `Action`s with `Travel`. With no stage, the title is the game's one
/// screen and its tools are `BasicTools`; with no door, the game's actions
/// are the engine's `UiAction`.
pub fn stages_rs(stages: &[String], moves: &[Crossing]) -> String {
    let modules: Vec<String> = stages.iter().map(|s| module_of(s)).collect();
    let doors: Vec<usize> = moves
        .iter()
        .enumerate()
        .filter(|(_, m)| m.by.is_none())
        .map(|(i, _)| i)
        .collect();
    let declared: Vec<(usize, &Crossing)> = moves
        .iter()
        .enumerate()
        .filter(|(_, m)| m.by.is_some())
        .collect();
    let mut out = head_rs(&modules, !moves.is_empty(), &doors, &declared);
    let names: Vec<String> = stages.iter().map(|s| format!("\"{s}\"")).collect();
    // Writing to a `String` can't fail.
    let _ = write!(
        out,
        "/// The stages' ids, in the order picked{}.\n\
         // One line, however many: the ids are the parts' own.\n\
         #[rustfmt::skip]\n\
         pub fn names() -> &'static [&'static str] {{\n    &[{}]\n}}\n\n",
        if stages.is_empty() { ": none yet" } else { "" },
        names.join(", ")
    );
    out.push_str(&own_rs(stages, &modules));
    out.push_str(&start_rs(&modules));
    out.push_str(&screens_rs(&modules));
    out.push_str(&crash_record_rs(&modules));
    if !moves.is_empty() {
        out.push_str(&moves_fns_rs(&doors, &declared));
    }
    out.push_str(&tools_rs(stages, &modules));
    out
}

/// `stages.rs`' head: its doc, the modules of the stages, the door, the
/// flow (if `flows`) and the declared moves, its imports and `Action`.
fn head_rs(
    modules: &[String],
    flows: bool,
    doors: &[usize],
    declared: &[(usize, &Crossing)],
) -> String {
    let mut out = if flows {
        "//! The game's stages, in the order its template's answers picked them.\n\
         //! `shuyi new` wrote this file from the parts it was made with: the title\n\
         //! starts the flow ([`flow`]) in the first ([`start`]), a stage's own part\n\
         //! of the game's data is its field of [`Own`], and the flow moves from each\n\
         //! stage to the next: by a door ([`door`]) or by a move a part declares\n\
         //! ([`leaves`]).\n\n"
    } else {
        "//! The game's stages, in the order its template's answers picked them.\n\
         //! `shuyi new` wrote this file from the parts it was made with: the title\n\
         //! starts the first ([`start`]), and a stage's own part of the game's data\n\
         //! is its field of [`Own`].\n\n"
    }
    .to_owned();
    // In name order, as rustfmt sorts them.
    let mut names: Vec<&str> = modules.iter().map(String::as_str).collect();
    if !doors.is_empty() {
        names.push("door");
    }
    if flows {
        names.push("flow");
    }
    names.sort_unstable();
    // Writing to a `String` can't fail.
    for name in names {
        let _ = writeln!(out, "pub mod {name};");
    }
    if !declared.is_empty() {
        out.push_str(
            "\n/// The moves the template's parts declare, each a module.\npub mod moves {\n",
        );
        for (i, (_, crossing)) in declared.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let _ = writeln!(
                out,
                "    /// `{}` to `{}`, declared by the part `{}`.\n    pub mod {};",
                crossing.from,
                crossing.to,
                crossing.by.as_deref().unwrap_or_default(),
                crossing.module()
            );
        }
        out.push_str("}\n");
    }
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str("use shuyi::prelude::*;\n\n");
    if doors.is_empty() {
        out.push_str(
            "/// The game's actions: the engine's six moves.\n\
             pub use shuyi::prelude::UiAction as Action;\n\n",
        );
    } else {
        out.push_str(
            "/// The game's actions: the engine's six moves and `Travel`, which takes\n\
             /// a door.\n\
             pub use door::Action;\n\n",
        );
    }
    out.push_str("use crate::Data;\n\n");
    out
}

/// `stages.rs`' `play`, `start` and, with several stages, `first`, for
/// the stages of the modules `modules`.
fn start_rs(modules: &[String]) -> String {
    let mut out = String::new();
    // Writing to a `String` can't fail.
    match modules {
        [] => out.push_str(
            "/// The title's line that says how to play: none, with no stage.\n\
             pub fn play(_: &Ctx<Data>) -> Option<shuyi::prelude::text::StyledText> {\n    None\n}\n\n\
             /// The screen the title starts: none.\n\
             pub fn start(_: &mut Ctx<Data>) -> Option<Box<dyn Screen<Data>>> {\n    \
             None\n}\n\n",
        ),
        [module] => {
            let _ = write!(
                out,
                "/// The title's line that says how to play.\n\
                 pub fn play(ctx: &Ctx<Data>) -> Option<shuyi::prelude::text::StyledText> {{\n    \
                 Some(ctx.text_styled(\"title.play\", &[]))\n}}\n\n\
                 /// The screen the title starts: its stage's first.\n\
                 pub fn start(ctx: &mut Ctx<Data>) -> Option<Box<dyn Screen<Data>>> {{\n    \
                 Some({module}::first(ctx))\n}}\n\n"
            );
        }
        _ => {
            out.push_str(
                "/// The title's line that says how to play, with the stages in order.\n\
                 pub fn play(ctx: &Ctx<Data>) -> Option<shuyi::prelude::text::StyledText> {\n    \
                 let stages = names().join(\", \");\n    \
                 Some(ctx.text_styled(\"title.play.stages\", &[(\"stages\", &stages)]))\n}\n\n\
                 /// The screen the title starts: the flow, in the first stage.\n\
                 pub fn start(ctx: &mut Ctx<Data>) -> Option<Box<dyn Screen<Data>>> {\n    \
                 let flow = flow::Flow::start(ctx)?;\n    \
                 Some(Box::new(flow))\n}\n\n",
            );
            let mut arms: Vec<String> = modules
                .iter()
                .enumerate()
                .map(|(i, m)| format!("{i} => Some({m}::first(ctx)),"))
                .collect();
            arms.push("_ => None,".to_owned());
            out.push_str(
                "/// The first screen of the stage `stage`, its place in [`names`], which\n\
                 /// the flow starts it with.\n",
            );
            out.push_str(&block(
                "pub fn first(ctx: &mut Ctx<Data>, stage: usize) -> Option<Box<dyn Screen<Data>>>",
                &[block("match stage", &arms)
                    .trim_end()
                    .replace('\n', "\n    ")],
            ));
            out.push('\n');
        }
    }
    out
}

/// `stages.rs`' `screens`: every stage's, in order, after the flow in each
/// when there is one.
fn screens_rs(modules: &[String]) -> String {
    let mut out = "/// Every screen the stages can show, for the check that the game's\n\
                   /// controls fit each target"
        .to_owned();
    let signature = "pub fn screens(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>>";
    match modules {
        [] => out.push_str(
            ": none.\n\
             pub fn screens(_: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {\n    \
             Vec::new()\n}\n\n",
        ),
        [module] => {
            out.push_str(".\n");
            out.push_str(&block(signature, &[format!("{module}::screens(ctx)")]));
            out.push('\n');
        }
        _ => {
            let mut lines = vec!["let mut screens = flow::Flow::every(ctx);".to_owned()];
            lines.extend(
                modules
                    .iter()
                    .map(|m| format!("screens.extend({m}::screens(ctx));")),
            );
            lines.push("screens".to_owned());
            out.push_str(
                ": the flow in each stage, with\n/// `Travel` where a door leads out, then each stage's.\n",
            );
            out.push_str(&block(signature, &lines));
            out.push('\n');
        }
    }
    out
}

/// `stages.rs`' `tools`: the first stage's, or the engine's.
fn tools_rs(stages: &[String], modules: &[String]) -> String {
    let Some(module) = modules.first() else {
        return "/// The game's tools: the engine's, for a game on the short path. A\n\
                /// stage adds what it has with `BasicTools`' builder: its scene\n\
                /// (`with_scene`), its events (`with_events`), a `--seed` (`with_seed`),\n\
                /// the replay of its `TickRecord` (`with_replay`) or its turn record\n\
                /// (`with_turn_replay`), a check of its own (`with_check`) and its look\n\
                /// on a one-bit screen (`with_one_bit`).\n\
                #[cfg(feature = \"tools\")]\n\
                pub fn tools() -> shuyi_cli::BasicTools<Action, Own> {\n    \
                shuyi_cli::BasicTools::new(crate::game())\n}\n"
            .to_owned();
    };
    let whose = if modules.len() == 1 {
        "its stage's".to_owned()
    } else {
        format!("the first stage's, `{}`", stages[0])
    };
    format!(
        "/// The game's tools: {whose}, on top of the engine's.\n\
         #[cfg(feature = \"tools\")]\n\
         pub fn tools() -> {module}::Tools {{\n    \
         {module}::tools(crate::game())\n}}\n"
    )
}

/// `stages.rs`' `Own` and `own` for `stages`, of the modules `modules`.
fn own_rs(stages: &[String], modules: &[String]) -> String {
    let mut out = String::new();
    // Writing to a `String` can't fail.
    match modules {
        [] => out.push_str(
            "/// The stages' own parts of the game's data: none.\n\
             pub type Own = ();\n\n\
             /// Reads the stages' own parts from the game's files.\n\
             pub fn own(_: &Bundle) -> Result<Own, Vec<ContentError>> {\n    Ok(())\n}\n\n",
        ),
        [module] => {
            let _ = write!(
                out,
                "/// The stages' own parts of the game's data, each stage's its field.\n\
                 #[derive(Debug)]\n\
                 pub struct Own {{\n    \
                 /// The stage `{stage}`'s.\n    \
                 pub {module}: {module}::Own,\n}}\n\n\
                 /// Reads the stages' own parts from the game's files.\n\
                 pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {{\n    \
                 Ok({literal})\n}}\n\n",
                stage = stages[0],
                literal = own_literal(&[format!("{module}: {module}::own(bundle)?")], "    "),
            );
        }
        _ => {
            out.push_str(
                "/// The stages' own parts of the game's data, each stage's its field.\n\
                 #[derive(Debug)]\npub struct Own {\n",
            );
            for (stage, module) in stages.iter().zip(modules) {
                let _ = writeln!(
                    out,
                    "    /// The stage `{stage}`'s.\n    pub {module}: {module}::Own,"
                );
            }
            out.push_str(
                "}\n\n\
                 /// Reads the stages' own parts from the game's files: every stage's\n\
                 /// errors, if one has any.\n\
                 pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {\n    \
                 let mut errors = Vec::new();\n",
            );
            // Each stage's part in a local of its place, `own_0`, `own_1`…: a
            // stage's name never shadows `bundle` or `errors`, nor another's.
            for (i, module) in modules.iter().enumerate() {
                let _ = writeln!(
                    out,
                    "    let own_{i} = {module}::own(bundle).map_err(|e| errors.extend(e));"
                );
            }
            out.push_str("    if let Ok(own_0) = own_0\n");
            for i in 1..modules.len() {
                let _ = writeln!(out, "        && let Ok(own_{i}) = own_{i}");
            }
            let fields: Vec<String> = modules
                .iter()
                .enumerate()
                .map(|(i, module)| format!("{module}: own_{i}"))
                .collect();
            let _ = write!(
                out,
                "    {{\n        return Ok({});\n    }}\n    Err(errors)\n}}\n\n",
                own_literal(&fields, "        ")
            );
        }
    }
    out
}

/// `stages.rs`' `crash_record` for the stages of the modules `modules`:
/// the first stage's record that has one.
fn crash_record_rs(modules: &[String]) -> String {
    let mut out = String::new();
    // Writing to a `String` can't fail.
    match modules {
        [] => out.push_str(
            "/// The game's record of its play for a crash report: none.\n\
             pub fn crash_record() -> Option<shuyi::platform::CrashRecord<Data>> {\n    \
             None\n}\n\n",
        ),
        [module] => {
            let _ = write!(
                out,
                "/// The game's record of its play for a crash report: its stage's.\n\
                 pub fn crash_record() -> Option<shuyi::platform::CrashRecord<Data>> {{\n    \
                 Some({module}::crash_record)\n}}\n\n"
            );
        }
        [rest @ .., last] => {
            out.push_str(
                "/// The game's record of its play for a crash report: the open stage's.\n\
                 pub fn crash_record() -> Option<shuyi::platform::CrashRecord<Data>> {\n    \
                 Some(open_stages_record)\n}\n\n\
                 /// The record of the first stage that has one: the open one's.\n\
                 fn open_stages_record(game: &Game<Data>) -> Option<String> {\n",
            );
            for module in rest {
                let _ = writeln!(
                    out,
                    "    if let Some(record) = {module}::crash_record(game) {{\n        \
                     return Some(record);\n    }}"
                );
            }
            let _ = write!(out, "    {last}::crash_record(game)\n}}\n\n");
        }
    }
    out
}

/// `stages.rs`' `door` and `leaves` for a flow whose moves out of the
/// stages at `doors` are doors, and `declared` the others.
fn moves_fns_rs(doors: &[usize], declared: &[(usize, &Crossing)]) -> String {
    let mut out = "/// The action that takes the door out of the stage `stage`, if one leads\n\
                   /// out of it: a move no part declares, which this game's README lists."
        .to_owned();
    if doors.is_empty() {
        out.push_str(
            " No\n/// door leads out of any.\n\
             pub fn door(_: usize) -> Option<Action> {\n    None\n}\n\n",
        );
    } else {
        let places: Vec<String> = doors.iter().map(ToString::to_string).collect();
        // Writing to a `String` can't fail.
        let _ = write!(
            out,
            "\npub fn door(stage: usize) -> Option<Action> {{\n    \
             matches!(stage, {}).then_some(Action::Travel)\n}}\n\n",
            places.join(" | ")
        );
    }
    out.push_str(
        "/// Whether the move a part declares out of the stage `stage` is taken\n\
         /// now: `screen` is the stage's top screen, just updated.",
    );
    if declared.is_empty() {
        out.push_str(
            " No part\n/// declares one.\n\
             pub fn leaves(_: usize, _: &dyn Screen<Data>, _: &Ctx<Data>) -> bool {\n    \
             false\n}\n\n",
        );
    } else {
        let mut arms: Vec<String> = declared
            .iter()
            .map(|(i, m)| format!("{i} => moves::{}::leaves(screen, ctx),", m.module()))
            .collect();
        arms.push("_ => false,".to_owned());
        out.push('\n');
        out.push_str(&block(
            "pub fn leaves(stage: usize, screen: &dyn Screen<Data>, ctx: &Ctx<Data>) -> bool",
            &[block("match stage", &arms)
                .trim_end()
                .replace('\n', "\n    ")],
        ));
        out.push('\n');
    }
    out
}

/// The game's test that crosses every move of `moves` in order, from the
/// title ([`GENERATED_MOVES_TEST`]): a door with `Travel`, a declared move
/// with the steps of its file in `tests/moves/` (its `cross`). After each
/// it checks the top screen is the next stage's first.
pub fn moves_rs(stages: &[String], moves: &[Crossing]) -> String {
    let mut out = "//! Every move of the game's flow, crossed in order from the title and\n\
                   //! back to the first stage. `shuyi new` wrote this test from the stages\n\
                   //! and the moves it made the game with (the README's \"Stages and\n\
                   //! moves\"): a door is crossed with the action `Travel`, a move a part\n\
                   //! declares with the steps of its file in `tests/moves/`.\n\n"
        .to_owned();
    let declared: Vec<&Crossing> = moves.iter().filter(|m| m.by.is_some()).collect();
    // Writing to a `String` can't fail.
    for crossing in &declared {
        let _ = writeln!(
            out,
            "#[path = \"moves/{}-to-{}.rs\"]\nmod {};",
            crossing.from,
            crossing.to,
            crossing.module()
        );
    }
    if !declared.is_empty() {
        out.push('\n');
    }
    out.push_str(
        "use game::stages::{self, Action};\n\n\
         /// The name of each stage's first screen, in order, from a game of its\n\
         /// own: what the top screen is called once a move reaches it.\n\
         fn first_screens() -> Vec<&'static str> {\n    \
         let game = game::game();\n    \
         let mut ctx = game.ctx().unwrap_or_else(|e| panic!(\"{e}\"));\n    \
         (0..stages::names().len())\n        \
         .map(|stage| {\n            \
         let screen = stages::first(&mut ctx, stage);\n            \
         screen.map_or(\"\", |s| s.name())\n        \
         })\n        \
         .collect()\n}\n\n\
         #[test]\n\
         fn every_move_is_crossed_in_order_and_back_to_the_first_stage() {\n    \
         let first = first_screens();\n    \
         let mut h = game::game().harness();\n    \
         h.act(Action::Confirm);\n    \
         assert_eq!(h.top_screen(), first[0], \"the title starts the first stage\");\n",
    );
    for crossing in moves {
        let to = stages.iter().position(|s| *s == crossing.to).unwrap_or(0);
        let _ = writeln!(out, "    // `{}` to `{}`.", crossing.from, crossing.to);
        match crossing.by {
            Some(_) => {
                let _ = writeln!(out, "    {}::cross(&mut h);", crossing.module());
            }
            None => out.push_str("    h.act(Action::Travel);\n"),
        }
        let _ = writeln!(
            out,
            "    assert_eq!(h.top_screen(), first[{to}], \"{} to {}\");",
            crossing.from, crossing.to
        );
    }
    out.push_str("}\n");
    out
}

/// The section of the game's README that lists its stages and each move
/// between them, a door's with a link to the engine's guides.
pub(super) fn readme_section(stages: &[String], moves: &[Crossing]) -> String {
    let guides = format!(
        "{}/blob/main/docs/guides/README.md",
        crate::contract::new::ENGINE_GIT
    );
    let listed: Vec<String> = stages.iter().map(|s| format!("`{s}`")).collect();
    let mut out = format!(
        "## Stages and moves\n\n\
         `shuyi new` made this game with {} stages, in this order: {}. Each is a\n\
         module of `crates/game/src/stages/`, and its own part of the game's data is\n\
         its field of `stages::Own`. The title starts the flow\n\
         (`crates/game/src/stages/flow.rs`) in the first; the flow moves from each stage to\n\
         the next, and from the last back to the first, and keeps what crosses\n\
         between them (`Carry`). `crates/game/tests/moves.rs` crosses every move.\n\n",
        stages.len(),
        listed.join(", ")
    );
    for crossing in moves {
        // Writing to a `String` can't fail.
        let _ = match &crossing.by {
            Some(part) => writeln!(
                out,
                "- `{}` to `{}`: the move of the part `{part}`\n  \
                 (`crates/game/src/stages/moves/{}.rs`).",
                crossing.from,
                crossing.to,
                crossing.module()
            ),
            None => writeln!(
                out,
                "- `{}` to `{}`: a door, which the action `Travel` takes (its keys are in\n  \
                 `crates/game/files/keymap.ron`). This move has no guide yet: the\n  \
                 [engine's guides]({guides}) list the moves that have one.",
                crossing.from, crossing.to
            ),
        };
    }
    out
}
