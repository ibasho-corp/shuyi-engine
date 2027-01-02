//! Playing online (feature `online`): "Play online" on the title rides in a
//! room of a server (`trails-server`), among its bots and its other
//! players.
//!
//! - [`address`] picks the server's address, pure.
//! - [`Link`] is the way to a room: it finds the address, opens the link
//!   and hands it to the engine's [`RoomSession`], which greets the server,
//!   asks for a room and follows it. Its [`At`] says how far it is.
//! - [`screen::Arena`] draws it and sends it the player's turns.
//!
//! What a machine gives it is its [`Host`]: the window's (`launch`) opens a
//! WebSocket, a test's an in-memory network. Without one, no server is
//! reached.

pub mod address;
#[cfg(feature = "window")]
pub mod launch;
pub mod screen;

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use shuyi::assets::format::Formats;
use shuyi::assets::ron::Ron;
use shuyi::core::prelude::SeatInput;
use shuyi::net::Transport;
use shuyi::net::room::{RoomSession, SessionState};
use shuyi::prelude::{Bundle, ContentError};
use shuyi::ui::log::LogLevel;

use crate::room::Trails;
use address::{Insecure, ServerFile, Sources};

/// The server the game rides on by default, in its files.
// check-text: not player text, a file name
pub const ONLINE: &str = "online.ron";

/// The text of a file read as the game runs, once it is there: none when
/// there is no such file, or why it can't be read.
pub type Reading = Pin<Box<dyn Future<Output = Result<Option<String>, String>>>>;

/// A link to the server at an address, or why there can't be one.
pub type Connect = dyn Fn(&str) -> Result<Box<dyn Transport>, String>;

/// How a machine reaches a server.
#[derive(Clone)]
pub struct Host {
    /// The server its launch names.
    pub launch: Option<String>,
    /// Whether the game runs in a page served over `https://`.
    pub secure_page: bool,
    /// Reads the `server.ron` beside the game.
    pub file: Rc<dyn Fn() -> Reading>,
    /// Opens a link to the server at an address.
    pub connect: Rc<Connect>,
}

impl Default for Host {
    /// A machine with no network: the tools' and the tests'.
    fn default() -> Self {
        Self {
            launch: None,
            secure_page: false,
            file: Rc::new(|| Box::pin(std::future::ready(Ok(None)))),
            // check-text: not player text, a line of the log
            connect: Rc::new(|_| Err("there is no network here".to_owned())),
        }
    }
}

impl fmt::Debug for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, a type's name
        f.debug_struct("Host")
            .field("launch", &self.launch)
            .field("secure_page", &self.secure_page)
            .finish_non_exhaustive()
    }
}

/// The game's part for online play.
#[derive(Debug, Clone)]
pub struct Online {
    /// The server the game's own files name.
    pub server: String,
    /// How this machine reaches one.
    pub host: Host,
}

impl Online {
    /// Online play as the game's files say, on no machine yet
    /// ([`Host::default`]). What is wrong with them is added to `errors`.
    pub(crate) fn load(bundle: &Bundle, errors: &mut Vec<ContentError>) -> Self {
        let mut formats = Formats::standard();
        // The standard registry has no such kind: it isn't refused.
        let _ = formats.register(Ron::<ServerFile>::new());
        let server = match formats.load::<ServerFile>(bundle, ONLINE) {
            Ok(file) => {
                if let Err(why) = address::check(&file.server) {
                    errors.push(ContentError::new(ONLINE, why));
                }
                file.server
            }
            Err(found) => {
                errors.extend(found);
                String::new()
            }
        };
        Self {
            server,
            host: Host::default(),
        }
    }
}

/// How far a [`Link`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At<'a> {
    /// The server's address is being read.
    Looking,
    /// What the session says.
    Session(&'a SessionState),
    /// The page needs a `wss://` server, and the address is a `ws://` one.
    Insecure,
    /// No link could be opened.
    NoLink,
}

/// The way from the title to a room, and the room.
pub struct Link {
    online: Online,
    step: Step,
    /// Lines for the log, not taken yet.
    log: Vec<(LogLevel, String)>,
}

/// What a [`Link`] holds at each [`At`].
enum Step {
    Looking(Reading, Box<Trails>),
    Open(Box<dyn Transport>, Box<RoomSession<Trails>>),
    Insecure,
    NoLink,
}

impl fmt::Debug for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, a type's name
        f.debug_struct("Link").field("at", &self.at()).finish()
    }
}

impl Link {
    /// Starts towards a room of `trails` on the server `online` names: no
    /// link when the game's files make no room, such as a tuning whose
    /// riders move at another pace than the server's.
    pub fn new(online: Online, trails: Result<Trails, String>) -> Self {
        let mut log = Vec::new();
        let step = match trails {
            Ok(trails) => Step::Looking((online.host.file)(), Box::new(trails)),
            Err(why) => {
                // check-text: not player text, a line of the log
                log.push((LogLevel::Warn, format!("no room to ride in: {why}")));
                Step::NoLink
            }
        };
        Self { online, step, log }
    }

    /// The lines it has for the log since the last call.
    pub fn take_log(&mut self) -> Vec<(LogLevel, String)> {
        std::mem::take(&mut self.log)
    }

    /// Opens the link once the server's address is known. Call it once a
    /// frame: the file it waits for needs no waking.
    pub fn open(&mut self) {
        let Step::Looking(reading, trails) = &mut self.step else {
            return;
        };
        let Poll::Ready(file) = reading
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        else {
            return;
        };
        let mut passed = Vec::new();
        let file = file.unwrap_or_else(|why| {
            passed.push(why);
            None
        });
        let host = &self.online.host;
        let sources = Sources {
            launch: host.launch.as_deref(),
            file: file.as_deref(),
            default: &self.online.server,
        };
        let found = address::address(sources, host.secure_page, &mut passed);
        self.log
            .extend(passed.into_iter().map(|line| (LogLevel::Warn, line)));
        // check-text: not player text, lines of the log
        self.step = match found {
            Err(Insecure) => Step::Insecure,
            Ok(url) => match (host.connect)(&url) {
                Ok(transport) => {
                    self.log
                        .push((LogLevel::Info, format!("the server is {url}")));
                    let session = RoomSession::new((**trails).clone());
                    Step::Open(transport, Box::new(session))
                }
                Err(why) => {
                    let line = format!("no link to {url}: {why}");
                    self.log.push((LogLevel::Warn, line));
                    Step::NoLink
                }
            },
        };
    }

    /// One step of the room, `input` being the player's.
    pub fn step(&mut self, input: &SeatInput) {
        if let Step::Open(transport, session) = &mut self.step {
            let was_over = session.state().is_over();
            session.update(&mut **transport, input);
            if let Some(warning) = session.warning() {
                // check-text: not player text, a line of the log
                let line = format!("the room: {warning:?}");
                self.log.push((LogLevel::Warn, line));
            }
            if !was_over && session.state().is_over() {
                // check-text: not player text, a line of the log
                let line = format!("the room is over: {:?}", session.state());
                let level = match session.state() {
                    SessionState::Lost(_) => LogLevel::Warn,
                    _ => LogLevel::Info,
                };
                self.log.push((level, line));
            }
        }
    }

    /// Gives the seat back to its bot.
    pub fn leave(&mut self) {
        if let Step::Open(transport, session) = &mut self.step {
            session.leave(&mut **transport);
        }
    }

    /// How far it is.
    pub fn at(&self) -> At<'_> {
        match &self.step {
            Step::Looking(..) => At::Looking,
            Step::Open(_, session) => At::Session(session.state()),
            Step::Insecure => At::Insecure,
            Step::NoLink => At::NoLink,
        }
    }

    /// The session, once the link is opened.
    pub fn session(&self) -> Option<&RoomSession<Trails>> {
        match &self.step {
            Step::Open(_, session) => Some(session),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use shuyi::prelude::Layer;

    use super::*;

    #[test]
    fn the_games_own_server_is_read_and_a_malformed_one_is_told() {
        let load = |text: &str| {
            let files = [(ONLINE.to_owned(), text.into())].into_iter().collect();
            let layer = Layer::owned("files".to_owned(), files).unwrap_or_else(|e| panic!("{e}"));
            let mut errors = Vec::new();
            let online = Online::load(&Bundle::new(vec![layer]), &mut errors);
            (online.server, errors.len())
        };
        let good = r#"(server: "ws://h/play")"#;
        assert_eq!(load(good), ("ws://h/play".to_owned(), 0));
        for bad in [r#"(server: "h/play")"#, r#"(server: "")"#, "(", "()"] {
            assert_eq!(load(bad).1, 1, "{bad}");
        }
    }
}
