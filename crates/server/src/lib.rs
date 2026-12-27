//! Shuyi Engine's headless server backend (ADR-0155 §5): a
//! [`Director`]'s rooms of a fixed-tick game, served over WebSocket on one
//! port. The rooms and the director are `shuyi-net`'s, pure; this crate is
//! the sockets and the clock around them. It never holds a rule.
//!
//! A game's own server binary reads its settings and calls [`run`], which
//! blocks until a SIGTERM or a Ctrl-C:
//!
//! ```no_run
//! use shuyi_net::room::testing::Dots;
//! use shuyi_server::{ServerConfig, run};
//!
//! let config = ServerConfig::from_ron(r#"(listen: "0.0.0.0:7777", per_ip: 2)"#)?;
//! run(config, Dots)?;
//! # Ok::<(), shuyi_server::ServerError>(())
//! ```
//!
//! # One port
//!
//! Each request's head is read first (at most 4 KiB, within 5 seconds):
//!
//! - `GET /play` with a WebSocket upgrade is a player. Each binary
//!   message is a `ClientMsg` of `shuyi_net::room::wire`, each one sent a
//!   `Frame`; a text message, or one longer than
//!   [`max_msg_bytes`](ServerConfig::max_msg_bytes), closes the link.
//! - `GET /healthz` answers `200` with the body `ok`, or `503` with
//!   `shutting-down` while the server stops.
//! - `GET /stats` answers `200` with a JSON object of the counts below.
//! - Anything else answers `404`, and every answer but the upgrade
//!   closes the connection.
//!
//! # `/stats`
//!
//! These field names are a contract: a watcher (2619) reads them.
//!
//! | Field | What |
//! | ----- | ---- |
//! | `engine` | The engine's version |
//! | `made.engine`, `made.game`, `made.content` | The game's build stamp (`Made`), which every client must match; `content` in 16 hex digits |
//! | `uptime_s` | Seconds since the server started |
//! | `connections` | Open sockets, players and requests alike: what [`max_conns`](ServerConfig::max_conns) caps |
//! | `skipped_steps` | Steps the loop skipped because it woke too late to run them (at most 3 run on one wake) |
//! | `queue_cuts` | Players cut because their queue of frames was full: they stopped reading |
//! | `bytes_sent` | The bytes of the frames sent since the start, without the WebSocket's, TLS's and TCP's own |
//! | `director.rooms` | Open rooms |
//! | `director.humans`, `director.bots`, `director.watchers` | Seats ridden by players, seats ridden by bots, and players waiting for a seat, in every room |
//! | `director.peers` | Players the director serves, in a room or not |
//! | `director.refused.other_build`, `.busy`, `.protocol` | Clients refused for another build, for every room being full, and for another protocol or no `Hello` first |
//! | `director.refused.flood` | Players cut for sending past the messages a second |
//! | `director.refused.desynced` | Players let go for asking past their catch-ups in a round |
//! | `director.refused.too_often` | `Play`s refused because the player had no catch-up left in its allowance |
//!
//! # The limits
//!
//! The server is reached by a raw address, so its own limits are its
//! defence ([`ServerConfig`]): at most [`max_conns`](ServerConfig::max_conns)
//! sockets, [`per_ip`](ServerConfig::per_ip) from one address (an IPv6
//! address's /64), [`max_msg_bytes`](ServerConfig::max_msg_bytes) a
//! message, the director's messages a second, and
//! [`queue_max`](ServerConfig::queue_max) frames waiting for a player
//! that stopped reading. A socket past a cap is closed at once.
//!
//! What a client can make the server send again is bounded too. Each
//! catch-up holds a round's whole history, so the director gives each link
//! an allowance of them
//! ([`director`](shuyi_net::director), *Starting over is bounded*). And an
//! address may open `2 * per_ip` player's links at once, and gains `per_ip`
//! more each 40 seconds (with the default 4, one each 10 seconds); past
//! that, a link is answered `429`.
//!
//! A server may face the open internet from 0.1.1. 0.1.0's may not: a
//! client that leaves and joins again, over and over, can make it send a
//! round's whole history each step.
//!
//! Behind a proxy every visitor comes from the proxy's one address, so
//! `per_ip` 4 would let four players in all: set
//! [`behind_proxy`](ServerConfig::with_behind_proxy) to the proxy's own
//! addresses and its header, and the address the proxy wrote counts
//! instead. Addresses are kept in memory for the counts only, never
//! logged or written: while a socket of one is open, and after its last new
//! link until its allowance is full again (80 seconds at most), plus up to a
//! minute until the server next forgets the full ones.
//!
//! # Its log
//!
//! A line on stdout (journald) at the start and the stop, and a count line
//! a minute: connections, rooms, humans and bytes. Never an address, never
//! a message's content. The lines go through the `log` facade; `run`
//! installs a small stdout logger when the binary set none.
//!
//! # Not here
//!
//! A game's binary and its rules (trails' is `trails-server`, in
//! `examples/trails`), its deployment (2618), TLS and the monthly cost
//! guard (2640), a relay (1141) and a referee (1146).
//!
//! [`Director`]: shuyi_net::director::Director
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
// No floats: steps are counted in whole nanoseconds.
#![cfg_attr(not(test), deny(clippy::float_arithmetic))]

use std::net::SocketAddr;
use std::sync::Arc;

use shuyi_net::room::RoomGame;
use tokio::sync::watch;

mod config;
mod conn;
mod http;
mod hub;
mod limits;
mod logger;
mod serve;

pub use config::{Proxy, ProxyHeader, ServerConfig};

/// Why the server couldn't start.
///
/// ```
/// use shuyi_server::{ServerConfig, ServerError};
///
/// let error = ServerConfig::from_ron("(rooms: 3)").unwrap_err();
/// assert!(matches!(error, ServerError::Config(_)));
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ServerError {
    /// The settings don't read: the RON's error, with its line.
    #[error("the server's settings don't read: {0}")]
    Config(String),
    /// The address to listen on couldn't be taken.
    #[error("can't listen on {addr}: {error}")]
    Bind {
        /// The address.
        addr: SocketAddr,
        /// The system's error.
        error: std::io::Error,
    },
    /// The runtime or its listener couldn't start.
    #[error("the server's runtime didn't start: {0}")]
    Runtime(std::io::Error),
}

/// Serves `game`'s rooms as `config` says, until a SIGTERM or a Ctrl-C:
/// then it sends each player the room's `Closing` frame and closes its
/// link, waits up to 2 seconds for them to go, and returns. A player
/// still linked after the 2 seconds, or whose queue of frames is full, is
/// cut without it.
///
/// It is [`Server::bind`] then [`Server::run`].
pub fn run<G: RoomGame + Clone>(config: ServerConfig, game: G) -> Result<(), ServerError> {
    Server::bind(config, game)?.run()
}

/// A server with its port taken, not yet serving: [`run`] in two halves,
/// so the caller learns the port first (`listen` on port 0 picks one) and
/// can stop it without a signal.
///
/// ```no_run
/// use shuyi_net::room::testing::Dots;
/// use shuyi_server::{Server, ServerConfig};
///
/// let config = ServerConfig::new().with_listen("127.0.0.1:0".parse().unwrap());
/// let server = Server::bind(config, Dots)?;
/// let addr = server.local_addr();
/// let stop = server.handle();
/// let serving = std::thread::spawn(move || server.run());
/// // … clients play on `ws://{addr}/play` …
/// stop.shutdown();
/// serving.join().unwrap()?;
/// # Ok::<(), shuyi_server::ServerError>(())
/// ```
pub struct Server<G> {
    config: ServerConfig,
    game: G,
    listener: std::net::TcpListener,
    addr: SocketAddr,
    stop: Arc<watch::Sender<bool>>,
}

/// Stops a [`Server`] from another thread, as a SIGTERM does.
#[derive(Debug, Clone)]
pub struct Handle(Arc<watch::Sender<bool>>);

impl Handle {
    /// Starts the server's stop, as [`run`] says: `Closing` to each player,
    /// then [`Server::run`] returns within about 2 seconds.
    pub fn shutdown(&self) {
        self.0.send_replace(true);
    }
}

impl<G: RoomGame + Clone> Server<G> {
    /// Takes `config`'s [`listen`](ServerConfig::listen) address for
    /// `game`'s rooms.
    pub fn bind(config: ServerConfig, game: G) -> Result<Self, ServerError> {
        let addr = config.listen();
        let bound = std::net::TcpListener::bind(addr)
            .and_then(|listener| {
                listener.set_nonblocking(true)?;
                let addr = listener.local_addr()?;
                Ok((listener, addr))
            })
            .map_err(|error| ServerError::Bind { addr, error });
        let (listener, addr) = bound?;
        let (stop, _) = watch::channel(false);
        Ok(Self {
            config,
            game,
            listener,
            addr,
            stop: Arc::new(stop),
        })
    }

    /// The address it listens on, its port picked when `listen`'s was 0.
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// What stops it from another thread.
    pub fn handle(&self) -> Handle {
        Handle(Arc::clone(&self.stop))
    }

    /// Serves until a SIGTERM, a Ctrl-C or the [`Handle`]'s
    /// [`shutdown`](Handle::shutdown), on a runtime of one thread.
    pub fn run(self) -> Result<(), ServerError> {
        logger::install();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(ServerError::Runtime)?;
        runtime.block_on(serve::serve(
            self.config,
            self.game,
            self.listener,
            self.addr,
            self.stop,
        ))
    }
}
