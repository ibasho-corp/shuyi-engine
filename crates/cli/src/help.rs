//! `--help` and `-h` of every command, answered in one place before the
//! command's own parser runs: the usage its `SH0001` carries,
//! and exit 0, writing nothing.

use crate::contract::{self, Op};
use crate::game::{GameOption, GameTools};
use crate::project::Project;

/// Whether `args` ask for help: `--help` or `-h` among them. Not the value
/// of one of `bench`'s options, which is a folder or a name.
fn asks(name: &str, args: &[String]) -> bool {
    if name == "bench" {
        return crate::bench::asks_help(args);
    }
    args.iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h"))
}

/// The commands whose help lists the game's own options, which only the
/// game's tool program knows.
fn lists_the_games_options(name: &str) -> bool {
    matches!(
        name,
        "run" | "scene" | "clip" | "compare" | "playtest" | "autobalance" | "frame-png" | "preview"
    )
}

/// The exit code if `args` of command `name` asked for help, which was
/// printed (or printed by the game's tool program, for the game's options);
/// `None` if they didn't, or `name` is no command.
pub(crate) fn answer(
    name: &str,
    args: &[String],
    project: Option<&Project>,
    game: Option<&dyn GameTools>,
) -> Option<u8> {
    if !asks(name, args) || !(Op::named(name).is_some() || crate::COMMANDS.contains(&name)) {
        return None;
    }
    if game.is_none()
        && lists_the_games_options(name)
        && let Some(project) = project.filter(|p| p.config.game.is_some())
    {
        return Some(crate::game::run_in_game_program(project, name, args));
    }
    println!("{}", text(name, args, project, game));
    Some(0)
}

/// The usage of command `name`, with the game's options where it has them
/// and `args` to tell `mcp`'s, `voice`'s and `attach`'s apart.
fn text(
    name: &str,
    args: &[String],
    project: Option<&Project>,
    game: Option<&dyn GameTools>,
) -> String {
    let command = project.map_or("shuyi", |p| p.config.command());
    let options: &[GameOption] = game.map_or(&[], |game| game.frame_options());
    if let Some(op) = Op::named(name) {
        return contract::cli::usage_of(op, command, options, args);
    }
    let part = |line: &str| format!("usage: {command} {line}");
    match name {
        "setup" => contract::doctor::setup::usage(command),
        "schema" => part("schema [<name> | --out <dir>]"),
        "mcp" => crate::mcp::usage(command),
        "mcp-host" => format!(
            "{}\nThe game's side of `mcp`: JSON lines on stdin and stdout.",
            part("mcp-host")
        ),
        "check-keys" => part("check-keys"),
        "check-text" => part("check-text"),
        "check-leaks" => part("check-leaks"),
        "check-skills" => part("check-skills [<dir>] [--tickets <dir>]"),
        "skills" => part("skills [--check]"),
        "lang-status" => part("lang-status <code> [--only ui|data|dialogue] [--file <dlg>]"),
        "font-atlas" => part(crate::FONT_ATLAS_ARGS),
        "text-font" => part(crate::TEXT_FONT_ARGS),
        "app-info" => part("app-info [--check]"),
        "glyph-tiles" => part("glyph-tiles"),
        "corners" => part_of_corners(command),
        "frame-png" => {
            crate::frame_png::usage(command, options, game.map_or("", |game| game.frame_notes()))
        }
        "web" => project.and_then(|p| p.config.web.as_ref()).map_or_else(
            || part("web [--release] [--<feature>...]"),
            |rules| crate::web::usage(rules, command),
        ),
        "private-assets" => project
            .and_then(|p| p.config.private_assets.as_ref())
            .map_or_else(
                || {
                    part(&format!(
                        "private-assets [--library | --pin{}]",
                        crate::private_assets::PIN_FLAGS
                    ))
                },
                |rules| crate::private_assets::usage(rules, command),
            ),
        "repos" => crate::repos::help(command),
        "reveal" => crate::reveal::help(command),
        "bench" => crate::bench::usage(command),
        "bench-play" => part("bench-play [--long] <file> [--target <id>] --out <file>"),
        "preview" => crate::preview::usage(command),
        "preview-worker" => part("preview-worker [--frames N] [--scale N] [game options]"),
        "try-package" => crate::export::try_package::usage(command),
        "trim-targets" => crate::worktrees::command::trim_help(command),
        "seed-target" => crate::worktrees::command::seed_help(command),
        _ => crate::usage(command),
    }
}

/// `corners`' usage, which only a build with its feature knows whole.
fn part_of_corners(command: &str) -> String {
    #[cfg(feature = "corners")]
    {
        crate::corners::usage(command)
    }
    #[cfg(not(feature = "corners"))]
    {
        format!("usage: {command} corners [--check] <recipe.corners.ron>...")
    }
}

#[cfg(test)]
mod tests;
