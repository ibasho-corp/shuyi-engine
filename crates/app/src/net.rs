//! A WebSocket client for a game's online play (ADR-0155),
//! behind the `net` feature: [`WsClient`] talks to a server over `ws://`
//! or `wss://` in binary messages, and knows nothing of `shuyi-net`. The
//! front door `shuyi` adapts it to `shuyi_net::Transport` (`shuyi::net::connect`).
//!
//! On a desktop, the client runs `tungstenite` on a thread of its own,
//! joined to the game's by channels: [`WsClient::connect`] returns at once,
//! and the game reads what happened with [`WsClient::poll`], once a frame.
//! `wss://` is TLS by rustls, with the system's trusted roots. On the web
//! it is the browser's own WebSocket, through the engine's `net.js` plugin,
//! read once a frame by [`WsClient::poll`]; `wss://` trusts the browser's
//! roots. The game's code is the same on both.
//!
//! [`page_server`] reads a server's address from the page's `?server=` on
//! the web ([`server_param`] on any query).
//!
//! ```no_run
//! use shuyi_app::net::{WsClient, WsEvent, WsOptions};
//!
//! let mut client = WsClient::connect("ws://127.0.0.1:7000/play", WsOptions::new())?;
//! client.send(b"hello")?; // waits for the link to open, then goes
//! for event in client.poll() {
//!     match event {
//!         WsEvent::Open => {}
//!         WsEvent::Binary(bytes) => assert!(!bytes.is_empty()),
//!         WsEvent::Closed(why) => eprintln!("closed: {why}"),
//!         _ => {}
//!     }
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use core::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
use native as imp;
#[cfg(any(test, target_arch = "wasm32"))]
mod web;
#[cfg(target_arch = "wasm32")]
use web as imp;

/// How a [`WsClient`] connects (ADR-0039: a new option is a new `with_`).
///
/// ```
/// use std::time::Duration;
/// use shuyi_app::net::WsOptions;
///
/// let options = WsOptions::new().with_connect_timeout(Duration::from_secs(2));
/// assert_eq!(options.connect_timeout(), Duration::from_secs(2));
/// assert_eq!(options.outbound_cap(), WsOptions::DEFAULT_OUTBOUND_CAP);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WsOptions {
    connect_timeout: Duration,
    outbound_cap: usize,
    test_roots: Vec<Vec<u8>>,
    ping_every: Duration,
    silent_timeout: Duration,
}

impl WsOptions {
    /// The connect timeout of [`WsOptions::new`]: 5 seconds.
    pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
    /// The outbound cap of [`WsOptions::new`]: 1 MiB.
    pub const DEFAULT_OUTBOUND_CAP: usize = 1 << 20;
    /// Between two pings of [`WsOptions::new`]: 2 seconds.
    pub const DEFAULT_PING_EVERY: Duration = Duration::from_secs(2);
    /// The silent timeout of [`WsOptions::new`]: 10 seconds.
    pub const DEFAULT_SILENT_TIMEOUT: Duration = Duration::from_secs(10);

    /// The defaults: a connect timeout of 5 seconds, an outbound cap of
    /// 1 MiB, only the system's trusted roots, a ping every 2 seconds, and
    /// a silent timeout of 10 seconds.
    #[must_use]
    pub fn new() -> Self {
        Self {
            connect_timeout: Self::DEFAULT_CONNECT_TIMEOUT,
            outbound_cap: Self::DEFAULT_OUTBOUND_CAP,
            test_roots: Vec::new(),
            ping_every: Self::DEFAULT_PING_EVERY,
            silent_timeout: Self::DEFAULT_SILENT_TIMEOUT,
        }
    }

    /// How long the connect may take, from the name's lookup to the
    /// WebSocket's handshake; past it the client closes with
    /// [`WsClose::TimedOut`]. On the web it is read at each
    /// [`WsClient::poll`].
    #[must_use]
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// The most bytes of messages sent and not yet written to the socket;
    /// a send past it is [`WsError::Full`], and a message longer than it
    /// [`WsError::TooLarge`].
    #[must_use]
    pub fn with_outbound_cap(mut self, bytes: usize) -> Self {
        self.outbound_cap = bytes;
        self
    }

    /// Trusts one more root certificate, in DER, beside the system's: for
    /// tests against a server with a certificate of their own. A shipped
    /// game trusts the system's roots alone. On the web it does nothing:
    /// a browser trusts its own roots.
    #[must_use]
    pub fn with_test_root(mut self, der: Vec<u8>) -> Self {
        self.test_roots.push(der);
        self
    }

    /// How often the client pings the server once the link is open, to
    /// time the round trip ([`WsStats::round_trip`]). On the web it does
    /// nothing: a page's WebSocket can't send a ping.
    #[must_use]
    pub fn with_ping_every(mut self, every: Duration) -> Self {
        self.ping_every = every;
        self
    }

    /// How long an open link may be silent while the server owes an answer:
    /// past it the client closes with [`WsClose::TimedOut`]. A ping that
    /// waits for its pong starts the count, or a send the socket doesn't
    /// take, and any byte from the server starts it afresh. A live server
    /// answers each ping, so with the defaults a dead link closes 10 to 12
    /// seconds after the last byte.
    ///
    /// Keep it well above the slowest round trip and the time the largest
    /// send takes to leave. [`Duration::MAX`] never closes. On the web it
    /// does nothing, as a page can't ping: there a room's client notices a
    /// silent room (`shuyi_net::room::Advance::Silent`).
    #[must_use]
    pub fn with_silent_timeout(mut self, timeout: Duration) -> Self {
        self.silent_timeout = timeout;
        self
    }

    /// How long the connect may take.
    pub fn connect_timeout(&self) -> Duration {
        self.connect_timeout
    }

    /// The most bytes waiting to go out.
    pub fn outbound_cap(&self) -> usize {
        self.outbound_cap
    }

    /// The roots trusted beside the system's, in DER.
    pub fn test_roots(&self) -> &[Vec<u8>] {
        &self.test_roots
    }

    /// Between two pings.
    pub fn ping_every(&self) -> Duration {
        self.ping_every
    }

    /// How long an open link may be silent.
    pub fn silent_timeout(&self) -> Duration {
        self.silent_timeout
    }
}

impl Default for WsOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// What a [`WsClient`] saw since the last [`WsClient::poll`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WsEvent {
    /// The link is open: the handshake is done, and sends go out.
    Open,
    /// A message from the server. A text message comes as its UTF-8 bytes.
    Binary(Vec<u8>),
    /// The link is gone, and nothing more comes: the last event.
    Closed(WsClose),
}

/// Why a [`WsClient`]'s link is gone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WsClose {
    /// Either end closed it, or the client was dropped.
    Normal,
    /// The server refused the connection, or its WebSocket upgrade. On the
    /// web, any connect that fails before it opens: the browser doesn't say
    /// why.
    Refused,
    /// The server didn't answer in time: the connect took longer than
    /// [`WsOptions::connect_timeout`], or an open link was silent for
    /// [`WsOptions::silent_timeout`].
    TimedOut,
    /// The network or the TLS failed, in its own words.
    Error(String),
}

impl fmt::Display for WsClose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normal => f.write_str("closed"),
            Self::Refused => f.write_str("the server refused the connection"),
            Self::TimedOut => f.write_str("the server didn't answer in time"),
            Self::Error(error) => f.write_str(error),
        }
    }
}

/// Why [`WsClient::send`] sent nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WsError {
    /// The link is closed, or [`WsClient::close`] was called.
    Closed,
    /// The message doesn't fit in what [`WsOptions::outbound_cap`] leaves:
    /// the socket hasn't taken what was sent before.
    Full {
        /// The message's length, in bytes.
        len: usize,
        /// The bytes left under the cap.
        room: usize,
    },
    /// The message is longer than [`WsOptions::outbound_cap`]: it never
    /// fits.
    TooLarge {
        /// The message's length, in bytes.
        len: usize,
        /// The cap, in bytes.
        max: usize,
    },
}

impl fmt::Display for WsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("the link is closed"),
            Self::Full { len, room } => write!(
                f,
                "a message of {len} bytes is over the {room} bytes of room left to send"
            ),
            Self::TooLarge { len, max } => {
                write!(f, "a message of {len} bytes is over the cap of {max} bytes")
            }
        }
    }
}

impl std::error::Error for WsError {}

/// Why [`WsClient::connect`] made no client. A server that refuses or
/// doesn't answer is a [`WsEvent::Closed`] later, not this.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConnectError {
    /// This platform has no WebSocket client. Every target the backend
    /// builds for has one today; a later one might not.
    Unsupported,
    /// The URL isn't a `ws://` or `wss://` URL with a host (or the browser
    /// refused it), in its own words.
    InvalidUrl(String),
    /// The system wouldn't start the client's thread (on a desktop).
    Thread(String),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("this platform has no WebSocket client"),
            Self::InvalidUrl(why) => write!(f, "not a WebSocket URL: {why}"),
            Self::Thread(why) => write!(f, "the client's thread didn't start: {why}"),
        }
    }
}

impl std::error::Error for ConnectError {}

/// What a [`WsClient`] has carried, counted from its start: what was
/// handed to [`WsClient::send`], and what [`WsClient::poll`] handed back;
/// and the last round trip it timed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct WsStats {
    bytes_out: u64,
    bytes_in: u64,
    messages_out: u64,
    messages_in: u64,
    round_trip: Option<Duration>,
}

impl WsStats {
    /// The bytes of the messages sent.
    pub const fn bytes_out(&self) -> u64 {
        self.bytes_out
    }

    /// The bytes of the messages received.
    pub const fn bytes_in(&self) -> u64 {
        self.bytes_in
    }

    /// How many messages were sent.
    pub const fn messages_out(&self) -> u64 {
        self.messages_out
    }

    /// How many messages were received.
    pub const fn messages_in(&self) -> u64 {
        self.messages_in
    }

    /// The last round trip timed, from a ping to the server's pong
    /// ([`WsOptions::with_ping_every`]): none before the first pong, and
    /// none on the web, where a page can't ping.
    pub const fn round_trip(&self) -> Option<Duration> {
        self.round_trip
    }
}

/// A length as a count: `usize` is at most 64 bits on every target.
fn widen(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// A WebSocket client: one link to a server, carrying binary messages.
///
/// It lives on the game's thread; on a desktop the socket is on a thread
/// of the client's own, which ends with the link. Dropping the client
/// closes the socket and joins that thread, except while the connect still
/// waits on the network: then the thread ends on its own, by the connect
/// timeout, and the drop doesn't wait for it. On the web the socket is the
/// browser's, read at each poll, and dropping the client closes it.
#[derive(Debug)]
pub struct WsClient {
    inner: imp::Client,
    stats: WsStats,
    /// Closed, or [`WsClient::close`] called: sends are refused.
    ended: bool,
}

impl WsClient {
    /// Starts a connect to `url`, `ws://` or `wss://`, and returns at once:
    /// [`WsEvent::Open`] comes when the link is open, or
    /// [`WsEvent::Closed`] with why it failed, within
    /// [`WsOptions::connect_timeout`].
    pub fn connect(url: &str, options: WsOptions) -> Result<Self, ConnectError> {
        Ok(Self {
            inner: imp::Client::connect(url, options)?,
            stats: WsStats::default(),
            ended: false,
        })
    }

    /// Sends `bytes` as one binary message. Before the link opens it
    /// waits, and goes once it does. Nothing is sent on an error.
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), WsError> {
        if self.ended {
            return Err(WsError::Closed);
        }
        self.inner.send(bytes)?;
        self.stats.messages_out += 1;
        self.stats.bytes_out += widen(bytes.len());
        Ok(())
    }

    /// What happened since the last poll, oldest first. After
    /// [`WsEvent::Closed`], nothing more.
    pub fn poll(&mut self) -> Vec<WsEvent> {
        let events = self.inner.poll();
        for event in &events {
            match event {
                WsEvent::Binary(bytes) => {
                    self.stats.messages_in += 1;
                    self.stats.bytes_in += widen(bytes.len());
                }
                WsEvent::Closed(_) => self.ended = true,
                WsEvent::Open => {}
            }
        }
        events
    }

    /// Closes the link: what was sent before goes first, then the close.
    /// [`WsEvent::Closed`] with [`WsClose::Normal`] follows once the server
    /// answers, or within 2 seconds when it doesn't (or takes nothing more),
    /// and sends from now on are [`WsError::Closed`]. Before the link opens
    /// the connect is given up and its sends dropped: the next poll is
    /// [`WsEvent::Closed`]. On the web the next poll is
    /// [`WsEvent::Closed`] either way, and what came and wasn't polled yet
    /// is dropped.
    pub fn close(&mut self) {
        if !self.ended {
            self.ended = true;
            self.inner.close();
        }
    }

    /// What this client has carried, and its last round trip.
    pub fn stats(&self) -> WsStats {
        WsStats {
            round_trip: self.inner.round_trip(),
            ..self.stats
        }
    }
}

/// Checks that `url` is a `ws://` or `wss://` URL with a host, no fragment
/// (a WebSocket URL may not have one: the browser refuses it) and nothing a
/// URL can't hold (a space, a control character); why not, if it isn't.
fn check_url(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"))
        .ok_or_else(|| format!("{url} starts with neither ws:// nor wss://"))?;
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!("{url} holds a space or a control character"));
    }
    if url.contains('#') {
        return Err(format!(
            "{url} has a fragment (#), which a WebSocket URL may not"
        ));
    }
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    // A user before an `@`, then the host, and a port after the host's
    // last `:` (an IPv6 address is in brackets, with `:`s of its own).
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let (host, port) = match host_port.rfind(':') {
        Some(colon) if !host_port[colon..].contains(']') => {
            (&host_port[..colon], Some(&host_port[colon + 1..]))
        }
        _ => (host_port, None),
    };
    if host.is_empty() || host == "[]" {
        return Err(format!("{url} names no host"));
    }
    // An empty port means the scheme's own, as a URL may write it.
    if let Some(port) = port.filter(|port| !port.is_empty())
        && (!port.bytes().all(|b| b.is_ascii_digit()) || port.parse::<u16>().is_err())
    {
        return Err(format!(
            "{url} has a port that isn't a number from 0 to 65535"
        ));
    }
    Ok(())
}

/// The longest server address [`server_param`] takes, in bytes.
pub const MAX_SERVER_PARAM: usize = 256;

/// Why [`server_param`] passed over a page's `server` parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ignored {
    /// `?server=` with nothing after it.
    Empty,
    /// A `%` not followed by two hexadecimal digits, or bytes that aren't
    /// UTF-8 once decoded.
    Malformed,
    /// Longer than [`MAX_SERVER_PARAM`] bytes, decoded.
    TooLong(usize),
    /// Not a WebSocket URL, in [`check_url`]'s words.
    NotWebSocket(String),
}

impl fmt::Display for Ignored {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("it is empty"),
            Self::Malformed => f.write_str("its percent-encoding is malformed"),
            Self::TooLong(len) => write!(
                f,
                "it is {len} bytes long, over the {MAX_SERVER_PARAM} bytes a server's address may be"
            ),
            Self::NotWebSocket(why) => f.write_str(why),
        }
    }
}

/// `text` with its `%XX` escapes decoded, and each `+` read as a space, as
/// a browser reads a query's values; `None` when an escape is malformed or
/// the bytes aren't UTF-8.
fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        rest = tail;
        match byte {
            b'%' => {
                let digits = core::str::from_utf8(rest.get(..2)?).ok()?;
                bytes.push(u8::from_str_radix(digits, 16).ok()?);
                rest = &rest[2..];
            }
            b'+' => bytes.push(b' '),
            byte => bytes.push(byte),
        }
    }
    String::from_utf8(bytes).ok()
}

/// The first `server` parameter of `query`, checked: `Ok(None)` without
/// one.
fn read_server(query: &str) -> Result<Option<String>, Ignored> {
    let query = query.strip_prefix('?').unwrap_or(query);
    let Some(raw) = query.split('&').find_map(|pair| match pair {
        "server" => Some(""),
        pair => pair.strip_prefix("server="),
    }) else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Err(Ignored::Empty);
    }
    let url = percent_decode(raw).ok_or(Ignored::Malformed)?;
    if url.len() > MAX_SERVER_PARAM {
        return Err(Ignored::TooLong(url.len()));
    }
    check_url(&url).map_err(Ignored::NotWebSocket)?;
    Ok(Some(url))
}

/// Whether [`server_param`] has logged a parameter it passed over.
static LOGGED: AtomicBool = AtomicBool::new(false);

/// The server's address a page's query names, as `?server=<url>`: the
/// `server` parameter, percent-decoded, when it is a `ws://` or `wss://`
/// URL of at most [`MAX_SERVER_PARAM`] bytes. Anything else is passed over
/// (`None`), and the first one passed over is logged as a warning. `query`
/// is the page's `location.search`, with or without its `?`.
///
/// ```
/// use shuyi_app::net::server_param;
///
/// let server = server_param("?server=wss%3A%2F%2Fplay.example.com%2Frooms&lang=fr");
/// assert_eq!(server.as_deref(), Some("wss://play.example.com/rooms"));
/// assert_eq!(server_param("?server=http://play.example.com"), None);
/// assert_eq!(server_param("?lang=fr"), None);
/// ```
#[must_use]
pub fn server_param(query: &str) -> Option<String> {
    match read_server(query) {
        Ok(server) => server,
        Err(why) => {
            if !LOGGED.swap(true, Ordering::Relaxed) {
                log::warn!(target: "net", "the page's ?server= is passed over: {why}");
            }
            None
        }
    }
}

/// The server's address the page's own query names on the web, as
/// `?server=<url>` ([`server_param`] of its `location.search`): a `ws://`
/// or `wss://` URL of at most 256 bytes, percent-decoded. `None` without
/// one, with one that isn't such a URL (the first is logged as a
/// warning), and on a desktop, which has no page: a game falls back to its
/// own address then.
///
/// ```no_run
/// use shuyi_app::net::{WsClient, WsOptions, page_server};
///
/// let url = page_server().unwrap_or_else(|| "wss://play.example.com/rooms".to_owned());
/// let client = WsClient::connect(&url, WsOptions::new())?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn page_server() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        server_param(&crate::web_socket::page_query())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_param_reads_an_encoded_address() {
        assert_eq!(
            server_param("?server=wss%3A%2F%2F1.2.3.4%2Fplay").as_deref(),
            Some("wss://1.2.3.4/play")
        );
        assert_eq!(
            server_param("server=ws://127.0.0.1:7000").as_deref(),
            Some("ws://127.0.0.1:7000")
        );
        assert_eq!(
            server_param("?lang=fr&server=ws%3a%2f%2f%5B%3A%3A1%5D%3A9&server=ws://second")
                .as_deref(),
            Some("ws://[::1]:9"),
            "the first, with lower-case escapes"
        );
    }

    #[test]
    fn server_param_is_none_without_one() {
        assert_eq!(read_server(""), Ok(None));
        assert_eq!(read_server("?"), Ok(None));
        assert_eq!(read_server("?servers=ws://x&my_server=ws://y"), Ok(None));
        assert_eq!(server_param("?join=abc"), None);
        assert_eq!(page_server(), None, "a desktop has no page");
    }

    #[test]
    fn server_param_passes_over_what_isn_t_a_websocket_address() {
        assert_eq!(
            read_server("?server=http://x"),
            Err(Ignored::NotWebSocket(
                "http://x starts with neither ws:// nor wss://".to_owned()
            ))
        );
        assert_eq!(read_server("?server="), Err(Ignored::Empty));
        assert_eq!(read_server("?server"), Err(Ignored::Empty));
        assert_eq!(
            read_server("?server=ws%3A%2F%2Fx%2"),
            Err(Ignored::Malformed)
        );
        assert_eq!(read_server("?server=ws://x/%zz"), Err(Ignored::Malformed));
        assert_eq!(read_server("?server=ws://x/%FF"), Err(Ignored::Malformed));
        assert_eq!(
            read_server("?server=ws://"),
            Err(Ignored::NotWebSocket("ws:// names no host".to_owned()))
        );
        assert_eq!(
            read_server("?server=wss%3A%2F%2Fh%2F%23room"),
            Err(Ignored::NotWebSocket(
                "wss://h/#room has a fragment (#), which a WebSocket URL may not".to_owned()
            ))
        );
        assert_eq!(
            read_server("?server=wss%3A%2F%2Fh%2Froom%2523one"),
            Ok(Some("wss://h/room%23one".to_owned())),
            "a # escaped in the path is path data"
        );
        assert_eq!(
            read_server("?server=ws://a+b"),
            Err(Ignored::NotWebSocket(
                "ws://a b holds a space or a control character".to_owned()
            ))
        );
        for query in ["?server=http://x", "?server=", "?server=%"] {
            assert_eq!(server_param(query), None, "{query}");
        }
        assert!(
            LOGGED.load(Ordering::Relaxed),
            "a passed-over one is logged"
        );
    }

    #[test]
    fn server_param_takes_256_bytes_and_no_more() {
        let at_most = format!("ws://h/{}", "a".repeat(MAX_SERVER_PARAM - 7));
        assert_eq!(at_most.len(), MAX_SERVER_PARAM);
        assert_eq!(
            read_server(&format!("?server={at_most}")),
            Ok(Some(at_most.clone()))
        );
        let over = format!("{at_most}a");
        assert_eq!(
            read_server(&format!("?server={over}")),
            Err(Ignored::TooLong(MAX_SERVER_PARAM + 1))
        );
        assert_eq!(server_param(&format!("?server={over}")), None);
        // Counted decoded: 3 bytes of escape are 1 byte of address.
        let encoded = format!("ws://h/{}", "%61".repeat(MAX_SERVER_PARAM - 7));
        assert_eq!(
            read_server(&format!("?server={encoded}")),
            Ok(Some(at_most))
        );
    }

    #[test]
    fn a_websocket_url_names_a_host() {
        for url in [
            "ws://h",
            "wss://h:443/a?b",
            "ws://h/room%23one",
            "ws://u@h",
            "ws://[::1]",
            "ws://[::1]:80/",
            "ws://h:65535",
            "ws://h:/",
            "ws://[::1]:7000",
        ] {
            assert_eq!(check_url(url), Ok(()), "{url}");
        }
        for url in [
            "ws://:80",
            "wss:///path",
            "ws://u@",
            "ws://[]:1",
            "WS://h",
            "h",
            "wss://h/#room",
            "ws://h#",
            "ws://h:65536",
            "ws://h:bad",
            "ws://h:+80",
            "ws://[::1]:99999",
        ] {
            assert!(check_url(url).is_err(), "{url}");
        }
    }
}
