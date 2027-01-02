//! Where the server is: [`address`] picks it from what the launch, a file
//! read at run time and the game's own files say. Pure: [`launch`] reads
//! them.
//!
//! [`launch`]: super::launch

use serde::Deserialize;
use shuyi::assets::format::AssetKind;

/// A file that names a server: the game's own `files/online.ron`, and the
/// `server.ron` found at run time, `(server: "wss://play.example.com/play")`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerFile {
    /// The server's address, `ws://` or `wss://`.
    pub server: String,
}

impl AssetKind for ServerFile {
    // check-text: not player text, the kind's name
    const NAME: &'static str = "server";
}

/// What names a server, the first that reads winning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sources<'a> {
    /// The launch's own: `--server <url>`, or the page's `?server=<url>`.
    pub launch: Option<&'a str>,
    /// The text of the `server.ron` found at run time.
    pub file: Option<&'a str>,
    /// The game's own, `files/online.ron`'s.
    pub default: &'a str,
}

/// The address is a plain `ws://` one, which a browser opens from no page
/// served over `https://`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insecure;

/// What the log calls the launch's server.
// check-text: not player text, a line of the log
const LAUNCH: &str = "the launch's server";
/// What the log calls the run-time file's.
// check-text: not player text, a line of the log
const FILE: &str = "server.ron";

/// The longest address read, in bytes, as the page's `?server=` is.
const MAX_BYTES: usize = 256;

/// The server to ride on: the launch's, else the run-time file's, else the
/// game's own. One that is malformed is passed over, and `passed` gets why,
/// a line for the log. From a page served over `https://` (`secure_page`),
/// a `ws://` address is refused, never passed over: the player asked for
/// it, or there is no other.
pub fn address(
    sources: Sources<'_>,
    secure_page: bool,
    passed: &mut Vec<String>,
) -> Result<String, Insecure> {
    let launch = sources.launch.map(|url| (LAUNCH, Ok(url.to_owned())));
    let file = sources.file.map(|text| {
        let read = ron::from_str::<ServerFile>(text);
        (FILE, read.map(|f| f.server).map_err(|e| e.to_string()))
    });
    let found = [launch, file]
        .into_iter()
        .flatten()
        .find_map(|(from, url)| {
            let url = url.and_then(|url| check(&url).map(|()| url));
            // check-text: not player text, a line of the log
            url.map_err(|why| passed.push(format!("{from} is passed over: {why}")))
                .ok()
        });
    let url = found.unwrap_or_else(|| sources.default.to_owned());
    if secure_page && !url.starts_with("wss://") {
        return Err(Insecure);
    }
    Ok(url)
}

/// Whether `url` reads as a WebSocket's: its scheme, a host, and no space.
/// The transport reads the rest as it connects.
pub fn check(url: &str) -> Result<(), String> {
    let host = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"));
    match host {
        // check-text: not player text, a line of the log
        None => Err("it starts with neither ws:// nor wss://".to_owned()),
        // check-text: not player text, a line of the log
        Some(rest) if rest.is_empty() || rest.starts_with('/') => {
            Err("it names no host".to_owned())
        }
        Some(_) if url.len() > MAX_BYTES => {
            // check-text: not player text, a line of the log
            Err(format!("it is over {MAX_BYTES} bytes"))
        }
        Some(_) if url.contains(|c: char| c.is_whitespace() || c.is_control()) => {
            // check-text: not player text, a line of the log
            Err("it holds a space or a control character".to_owned())
        }
        Some(_) => Ok(()),
    }
}

/// The server a command line names: `--server <url>` or `--server=<url>`,
/// the first. Anything else on it is not the game's to read.
pub fn named_by(args: impl IntoIterator<Item = String>) -> Option<String> {
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--server" {
            return args.next();
        }
        if let Some(url) = arg.strip_prefix("--server=") {
            return Some(url.to_owned());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: &str = "ws://127.0.0.1:7777/play";
    const LIVE: &str = r#"(server: "wss://play.example.com/play")"#;

    fn pick(launch: Option<&str>, file: Option<&str>, secure: bool) -> Result<String, Insecure> {
        let sources = Sources {
            launch,
            file,
            default: DEFAULT,
        };
        address(sources, secure, &mut Vec::new())
    }

    #[test]
    fn the_launch_comes_first_then_the_file_then_the_default() {
        let here = Some("ws://127.0.0.1:9/play");
        assert_eq!(
            pick(here, Some(LIVE), false).as_deref(),
            Ok("ws://127.0.0.1:9/play")
        );
        assert_eq!(
            pick(None, Some(LIVE), false).as_deref(),
            Ok("wss://play.example.com/play")
        );
        assert_eq!(pick(None, None, false).as_deref(), Ok(DEFAULT));
    }

    #[test]
    fn a_malformed_one_is_passed_over() {
        let long = format!("ws://h/{}", "a".repeat(MAX_BYTES));
        for bad in [
            "http://h/play",
            "play",
            "ws://",
            "wss:///play",
            "ws://a b",
            &long,
        ] {
            let picked = pick(Some(bad), Some(LIVE), false);
            assert_eq!(
                picked.as_deref(),
                Ok("wss://play.example.com/play"),
                "{bad}"
            );
            let file = format!("(server: {bad:?})");
            assert_eq!(
                pick(None, Some(&file), false).as_deref(),
                Ok(DEFAULT),
                "{bad}"
            );
        }
        // A page's 404, and a server's own settings of the same name.
        for text in ["<!DOCTYPE html>", r#"(listen: "127.0.0.1:7777")"#, ""] {
            assert_eq!(
                pick(None, Some(text), false).as_deref(),
                Ok(DEFAULT),
                "{text}"
            );
        }
    }

    #[test]
    fn the_longest_address_is_taken_and_one_byte_more_is_not() {
        let of = |bytes: usize| format!("ws://h/{}", "a".repeat(bytes - 7));
        assert_eq!(check(&of(MAX_BYTES)), Ok(()));
        assert!(check(&of(MAX_BYTES + 1)).is_err());
    }

    #[test]
    fn what_is_passed_over_is_told() {
        let sources = Sources {
            launch: Some("play"),
            file: Some(r#"(server: "ws://")"#),
            default: DEFAULT,
        };
        let mut passed = Vec::new();
        assert_eq!(address(sources, false, &mut passed).as_deref(), Ok(DEFAULT));
        assert_eq!(
            passed,
            [
                "the launch's server is passed over: it starts with neither ws:// nor wss://",
                "server.ron is passed over: it names no host",
            ]
        );
    }

    #[test]
    fn a_page_over_https_takes_wss_alone() {
        assert_eq!(pick(None, None, true), Err(Insecure));
        assert_eq!(pick(Some("ws://h/play"), Some(LIVE), true), Err(Insecure));
        assert_eq!(
            pick(None, Some(LIVE), true).as_deref(),
            Ok("wss://play.example.com/play")
        );
        assert_eq!(pick(Some("wss://h"), None, true).as_deref(), Ok("wss://h"));
    }

    #[test]
    fn the_command_line_names_a_server_either_way() {
        let named = |line: &str| named_by(line.split_whitespace().map(str::to_owned));
        assert_eq!(named("--server ws://h").as_deref(), Some("ws://h"));
        assert_eq!(
            named("-x --server=ws://h --server ws://i").as_deref(),
            Some("ws://h")
        );
        assert_eq!(named("--server"), None);
        assert_eq!(named("--servers ws://h"), None);
    }
}
