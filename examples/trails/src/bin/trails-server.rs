//! `trails-server`: trails' rooms over WebSocket, headless (2789). It
//! builds [`Trails`] from the game's embedded files and serves a quick-play
//! director's rooms of it with `shuyi-server`, until a SIGTERM or a
//! Ctrl-C.
//!
//! ```text
//! trails-server [--config <server.ron>]
//! trails-server --version
//! ```
//!
//! With no `--config`, the dev default: `127.0.0.1:7777`, plain WebSocket,
//! the server's default limits and the director's default caps
//! (`examples/trails/server.ron` writes the same, field by field).
//! `--version` prints the build's stamp (`Made`), which every client must
//! match.

use std::io::Write as _;
use std::process::ExitCode;

use shuyi::net::room::RoomGame;
use shuyi_server::ServerConfig;
use trails::room::Trails;

/// How to run it.
// check-text: not player text, the command line's usage
const USAGE: &str = "usage: trails-server [--config <server.ron>] | --version";

/// What the command line asks.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    /// Serve, with the settings of this file, or the dev default.
    Serve(Option<String>),
    /// Print the build's stamp.
    Version,
    /// Print how to run it.
    Help,
}

/// The command `args` (without the program's name) ask for.
fn command(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut config = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" => return Ok(Command::Version),
            "--help" => return Ok(Command::Help),
            "--config" => match args.next() {
                Some(path) if config.is_none() => config = Some(path),
                // check-text: not player text, a command-line error
                Some(_) => return Err("--config is given twice".to_owned()),
                // check-text: not player text, a command-line error
                None => return Err("--config needs a file".to_owned()),
            },
            _ => match arg.strip_prefix("--config=") {
                Some(path) if config.is_none() => config = Some(path.to_owned()),
                // check-text: not player text, a command-line error
                Some(_) => return Err("--config is given twice".to_owned()),
                // check-text: not player text, a command-line error
                None => return Err(format!("unknown argument {arg:?}")),
            },
        }
    }
    Ok(Command::Serve(config))
}

/// The settings `path` holds, or the dev default.
fn config(path: Option<&str>) -> Result<ServerConfig, String> {
    let Some(path) = path else {
        return Ok(ServerConfig::new());
    };
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    ServerConfig::from_ron(&text).map_err(|e| format!("{path}: {e}"))
}

/// Serves until stopped, or says why it couldn't start.
fn serve(path: Option<&str>) -> Result<(), String> {
    let config = config(path)?;
    // check-text: not player text, an error in the game's files for its author
    let trails = Trails::load().map_err(|e| format!("the game's files: {e}"))?;
    shuyi_server::run(config, trails).map_err(|e| e.to_string())
}

/// Writes `line` on stdout.
fn say(line: &str) {
    // A closed stdout leaves nothing to tell.
    let _ = writeln!(std::io::stdout().lock(), "{line}");
}

fn main() -> ExitCode {
    let done = command(std::env::args().skip(1)).and_then(|command| match command {
        Command::Version => {
            // The stamp alone: `Made`'s own words, from the game's files.
            let made = Trails::load().map(|t| t.made())?;
            // check-text: not player text, the build's stamp
            say(&format!("trails-server {made}"));
            Ok(())
        }
        Command::Help => {
            say(USAGE);
            Ok(())
        }
        Command::Serve(path) => serve(path.as_deref()),
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("trails-server: {why}");
            if why.starts_with("unknown") || why.starts_with("--config") {
                eprintln!("{USAGE}");
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Command, String> {
        command(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn the_command_line_reads() {
        assert_eq!(args(""), Ok(Command::Serve(None)));
        assert_eq!(
            args("--config server.ron"),
            Ok(Command::Serve(Some("server.ron".to_owned())))
        );
        assert_eq!(
            args("--config=prod.ron"),
            Ok(Command::Serve(Some("prod.ron".to_owned())))
        );
        assert_eq!(args("--version"), Ok(Command::Version));
        assert_eq!(args("--config a.ron --version"), Ok(Command::Version));
        assert_eq!(args("--help"), Ok(Command::Help));
        assert!(args("--config").is_err());
        assert!(args("--config a.ron --config b.ron").is_err());
        assert!(args("--port 7777").is_err());
    }

    #[test]
    fn no_config_is_the_dev_default() {
        assert_eq!(config(None), Ok(ServerConfig::new()));
        assert!(config(Some("no such file.ron")).is_err());
    }
}
