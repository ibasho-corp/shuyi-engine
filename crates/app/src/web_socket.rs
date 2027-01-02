//! A WebSocket on the web: the browser's own, through the `shuyi_net`
//! miniquad plugin in `crates/cli/web/net.js` (our own code, loaded by
//! `crates/cli/web/index.html`). A page can't listen on a socket, only dial
//! out. The live link's page dials out on it to `shuyi attach --serve`
//! (ADR-0190), with text messages; a game's online play
//! ([`crate::net::WsClient`]) with binary ones.
//!
//! The plugin keeps each socket's received messages, text and binary, in
//! one queue, up to 64 MiB of both together, and closes the socket past it.
//! Nothing here waits: a frame reads what came and sends what it has.
//!
//! The socket itself is wasm32's alone; what it reads out of the plugin's
//! numbers ([`Message`], [`Closed`]) is plain code, tested on every target.

/// The plugin's version, which the JS loader compares with the `VERSION`
/// in `crates/cli/web/net.js` (a `shuyi-cli` test keeps them equal). Bump
/// both when the functions below change.
#[cfg(target_arch = "wasm32")]
const PLUGIN_VERSION: u32 = 3;

/// The plugin's kind of a text message (`shuyi_net_next_kind`).
const TEXT: i32 = 0;
/// The plugin's kind of a binary message.
const BINARY: i32 = 1;

/// The plugin's close code while the socket hasn't closed.
#[cfg(feature = "net")]
const NOT_CLOSED: i32 = -1;
/// The plugin's close code of a socket that closed before it opened.
#[cfg(feature = "net")]
const NEVER_OPENED: i32 = 0;

/// A message received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Message {
    /// A text message (UTF-8 the browser checked).
    Text(String),
    /// A binary message.
    Binary(Vec<u8>),
}

impl Message {
    /// The message of the plugin's `kind` with `bytes`: `None` for a kind
    /// it doesn't have.
    fn of_kind(kind: i32, bytes: Vec<u8>) -> Option<Self> {
        match kind {
            TEXT => Some(Self::Text(String::from_utf8_lossy(&bytes).into_owned())),
            BINARY => Some(Self::Binary(bytes)),
            _ => None,
        }
    }

    /// Its bytes: a text message's are its UTF-8.
    #[cfg(feature = "net")]
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        match self {
            Self::Text(text) => text.into_bytes(),
            Self::Binary(bytes) => bytes,
        }
    }
}

/// How a socket closed, once it has.
#[cfg(feature = "net")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Closed {
    /// Before it ever opened: the connect was refused, or failed on the
    /// way (the browser says no more than that).
    NeverOpened,
    /// After it opened, with the close's code (1000 normal, 1001 going
    /// away, 1006 lost, 1009 over the plugin's queue) and reason.
    Opened {
        /// The close code.
        code: u16,
        /// The reason the other end gave, often empty.
        reason: String,
    },
}

#[cfg(feature = "net")]
impl Closed {
    /// The plugin's `code` and `reason` read: `None` while it hasn't
    /// closed.
    fn read(code: i32, reason: &[u8]) -> Option<Self> {
        match code {
            NOT_CLOSED => None,
            NEVER_OPENED => Some(Self::NeverOpened),
            code => Some(Self::Opened {
                code: u16::try_from(code).unwrap_or(u16::MAX),
                reason: String::from_utf8_lossy(reason).into_owned(),
            }),
        }
    }
}

// Declaring the functions `crates/cli/web/net.js` provides. Those that
// take only numbers are safe: the JS answers "closed" or "none" for an
// id that isn't open. Those that take a pointer read or write the wasm
// memory there, so they are `unsafe`, each called only by the safe
// function below it. A build imports only those it calls.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
unsafe extern "C" {
    /// Opens a socket to the URL of `url_len` bytes of UTF-8 at `url`:
    /// its id, or -1 where the browser refuses the URL.
    unsafe fn shuyi_net_open(url: *const u8, url_len: u32) -> i32;
    /// 0 connecting, 1 open, 2 closed (or closing, or no such socket).
    safe fn shuyi_net_state(id: i32) -> i32;
    /// Sends the `len` bytes of UTF-8 at `text` as one text message: 0
    /// once the browser has it, -1 when the socket isn't open.
    #[cfg(feature = "link")]
    unsafe fn shuyi_net_send(id: i32, text: *const u8, len: u32) -> i32;
    /// Sends the `len` bytes at `bytes` as one binary message: 0 once
    /// the browser has a copy, -1 when the socket isn't open.
    #[cfg(feature = "net")]
    unsafe fn shuyi_net_send_bytes(id: i32, bytes: *const u8, len: u32) -> i32;
    /// The bytes sent and not yet handed to the network.
    #[cfg(feature = "net")]
    safe fn shuyi_net_buffered(id: i32) -> i32;
    /// The next received message's length in bytes, or -1 when none
    /// waits.
    safe fn shuyi_net_next_len(id: i32) -> i32;
    /// The next received message's kind (0 text, 1 binary), or -1 when
    /// none waits.
    safe fn shuyi_net_next_kind(id: i32) -> i32;
    /// Copies the next received message into the `capacity` bytes at
    /// `buffer` and drops it from the queue: its length, or -1 when
    /// none waits or it doesn't fit (then it stays).
    unsafe fn shuyi_net_take(id: i32, buffer: *mut u8, capacity: u32) -> i32;
    /// -1 while the socket hasn't closed, 0 when it closed before it
    /// opened, else the close's code.
    #[cfg(feature = "net")]
    safe fn shuyi_net_close_code(id: i32) -> i32;
    /// Writes the close's reason, UTF-8, into the `capacity` bytes at
    /// `buffer` if it fits: its length either way.
    #[cfg(feature = "net")]
    unsafe fn shuyi_net_close_reason(id: i32, buffer: *mut u8, capacity: u32) -> u32;
    /// Closes the socket and forgets it.
    safe fn shuyi_net_close(id: i32);
    /// The length in bytes of the page's `location.hash`, as UTF-8.
    #[cfg(feature = "link")]
    safe fn shuyi_net_hash_len() -> u32;
    /// Writes the page's `location.hash` into the `capacity` bytes at
    /// `buffer` if it fits: its length either way.
    #[cfg(feature = "link")]
    unsafe fn shuyi_net_hash(buffer: *mut u8, capacity: u32) -> u32;
    /// The length in bytes of the page's `location.search`, as UTF-8.
    #[cfg(feature = "net")]
    safe fn shuyi_net_query_len() -> u32;
    /// Writes the page's `location.search` into the `capacity` bytes at
    /// `buffer` if it fits: its length either way.
    #[cfg(feature = "net")]
    unsafe fn shuyi_net_query(buffer: *mut u8, capacity: u32) -> u32;
    /// 1 when the page was served over `https://`, else 0.
    #[cfg(feature = "net")]
    safe fn shuyi_net_page_secure() -> i32;
}

/// What the JS loader calls to check the plugin's version.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn shuyi_net_crate_version() -> u32 {
    PLUGIN_VERSION
}

/// A slice's length for the plugin: a wasm32 slice is never longer than
/// `u32::MAX` bytes.
#[cfg(target_arch = "wasm32")]
fn length(bytes: &[u8]) -> u32 {
    u32::try_from(bytes.len()).unwrap_or(u32::MAX)
}

/// [`shuyi_net_open`] on `url`.
#[cfg(target_arch = "wasm32")]
fn open(url: &[u8]) -> i32 {
    // SAFETY: the JS reads `url`'s bytes before it returns and keeps
    // none.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_open(url.as_ptr(), length(url))
    }
}

/// [`shuyi_net_send`] of `text`.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "link")]
fn send(id: i32, text: &[u8]) -> i32 {
    // SAFETY: the JS reads `text`'s bytes before it returns and keeps
    // none.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_send(id, text.as_ptr(), length(text))
    }
}

/// [`shuyi_net_send_bytes`] of `bytes`.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "net")]
fn send_bytes(id: i32, bytes: &[u8]) -> i32 {
    // SAFETY: the JS copies `bytes` before it returns and keeps no
    // pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_send_bytes(id, bytes.as_ptr(), length(bytes))
    }
}

/// [`shuyi_net_take`] into `buffer`.
#[cfg(target_arch = "wasm32")]
fn take(id: i32, buffer: &mut [u8]) -> i32 {
    // SAFETY: the JS writes at most `buffer.len()` bytes at its start
    // before it returns, and keeps no pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_take(id, buffer.as_mut_ptr(), length(buffer))
    }
}

/// [`shuyi_net_close_reason`] into `buffer`.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "net")]
fn close_reason(id: i32, buffer: &mut [u8]) -> u32 {
    // SAFETY: the JS writes at most `buffer.len()` bytes at its start
    // before it returns, and keeps no pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_close_reason(id, buffer.as_mut_ptr(), length(buffer))
    }
}

/// [`shuyi_net_hash`] into `buffer`.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "link")]
fn hash(buffer: &mut [u8]) -> u32 {
    // SAFETY: the JS writes at most `buffer.len()` bytes at its start
    // before it returns, and keeps no pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_hash(buffer.as_mut_ptr(), length(buffer))
    }
}

/// [`shuyi_net_query`] into `buffer`.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "net")]
fn query(buffer: &mut [u8]) -> u32 {
    // SAFETY: the JS writes at most `buffer.len()` bytes at its start
    // before it returns, and keeps no pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_query(buffer.as_mut_ptr(), length(buffer))
    }
}

/// The text of `len` bytes that `write` puts in a buffer of that size,
/// as the plugin hands over a page's hash or query: `write` returns the
/// length it has, and wrote it if it fit.
#[cfg(target_arch = "wasm32")]
fn read_text(len: u32, write: impl FnOnce(&mut [u8]) -> u32) -> String {
    let mut buffer = vec![0; len as usize];
    // The text can't change between the two calls: no script runs
    // between.
    let written = write(&mut buffer) as usize;
    buffer.truncate(written);
    String::from_utf8_lossy(&buffer).into_owned()
}

/// The page's `location.hash`, `#` and all; empty with none.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "link")]
pub(crate) fn page_hash() -> String {
    read_text(shuyi_net_hash_len(), hash)
}

/// The page's `location.search`, its query, `?` and all; empty with
/// none.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "net")]
pub(crate) fn page_query() -> String {
    read_text(shuyi_net_query_len(), query)
}

/// Whether the page was served over `https://`.
#[cfg(target_arch = "wasm32")]
#[cfg(feature = "net")]
pub(crate) fn page_secure() -> bool {
    shuyi_net_page_secure() != 0
}

/// Where a [`WebSocket`] is.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// Dialling: sends fail until it opens.
    Connecting,
    /// Open: messages go both ways.
    Open,
    /// Closed, by either end or by the network, or never opened:
    /// nothing more comes, but what came before it closed can still be
    /// read.
    Closed,
}

/// A WebSocket the page dialled out on. Dropping it closes it.
#[cfg(target_arch = "wasm32")]
#[derive(Debug)]
pub(crate) struct WebSocket {
    id: i32,
}

#[cfg(target_arch = "wasm32")]
impl WebSocket {
    /// Dials `url` (`ws://host:port/`): `None` when the browser
    /// refuses it at once. A refusal by the other end shows later, as
    /// [`State::Closed`].
    pub(crate) fn open(url: &str) -> Option<Self> {
        let id = open(url.as_bytes());
        (id >= 0).then_some(Self { id })
    }

    /// Where it is.
    pub(crate) fn state(&self) -> State {
        match shuyi_net_state(self.id) {
            0 => State::Connecting,
            1 => State::Open,
            _ => State::Closed,
        }
    }

    /// Sends `text` as one text message: whether the browser took it
    /// (it doesn't while the socket isn't open).
    #[cfg(feature = "link")]
    pub(crate) fn send(&self, text: &str) -> bool {
        send(self.id, text.as_bytes()) == 0
    }

    /// Sends `bytes` as one binary message: whether the browser took
    /// it (it doesn't while the socket isn't open).
    #[cfg(feature = "net")]
    pub(crate) fn send_bytes(&self, bytes: &[u8]) -> bool {
        send_bytes(self.id, bytes) == 0
    }

    /// The bytes sent and not yet handed to the network.
    #[cfg(feature = "net")]
    pub(crate) fn buffered(&self) -> usize {
        usize::try_from(shuyi_net_buffered(self.id)).unwrap_or(0)
    }

    /// The next message received, oldest first, if one waits.
    pub(crate) fn next(&self) -> Option<Message> {
        let len = usize::try_from(shuyi_net_next_len(self.id)).ok()?;
        let kind = shuyi_net_next_kind(self.id);
        let mut buffer = vec![0; len];
        let taken = usize::try_from(take(self.id, &mut buffer)).ok()?;
        buffer.truncate(taken);
        Message::of_kind(kind, buffer)
    }

    /// The next text message received, oldest first, if one waits; a
    /// binary one before it is passed over (the link speaks text).
    #[cfg(feature = "link")]
    pub(crate) fn recv(&self) -> Option<String> {
        loop {
            if let Message::Text(text) = self.next()? {
                return Some(text);
            }
        }
    }

    /// How it closed, once it has: `None` while it is open or
    /// connecting, and for a moment after [`State::Closed`], until the
    /// browser's close event.
    #[cfg(feature = "net")]
    pub(crate) fn closed(&self) -> Option<Closed> {
        let code = shuyi_net_close_code(self.id);
        let reason = read_text(close_reason(self.id, &mut []), |buffer| {
            close_reason(self.id, buffer)
        });
        Closed::read(code, reason.as_bytes())
    }

    /// Closes it.
    pub(crate) fn close(&self) {
        shuyi_net_close(self.id);
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for WebSocket {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(all(test, feature = "net"))]
mod tests {
    use super::*;

    #[test]
    fn a_message_keeps_its_kind() {
        assert_eq!(
            Message::of_kind(TEXT, "héllo".as_bytes().to_vec()),
            Some(Message::Text("héllo".to_owned()))
        );
        assert_eq!(
            Message::of_kind(BINARY, vec![0, 255, 7]),
            Some(Message::Binary(vec![0, 255, 7]))
        );
        assert_eq!(Message::of_kind(2, vec![1]), None);
        assert_eq!(Message::of_kind(-1, Vec::new()), None);
    }

    #[test]
    fn a_text_message_s_bytes_are_its_utf8() {
        let text = Message::of_kind(TEXT, "héllo".as_bytes().to_vec());
        assert_eq!(
            text.map(Message::into_bytes),
            Some("héllo".as_bytes().to_vec())
        );
        let binary = Message::of_kind(BINARY, vec![0xff, 0]);
        assert_eq!(binary.map(Message::into_bytes), Some(vec![0xff, 0]));
    }

    #[test]
    fn the_close_code_and_reason_are_read() {
        assert_eq!(Closed::read(NOT_CLOSED, b""), None);
        assert_eq!(Closed::read(NEVER_OPENED, b""), Some(Closed::NeverOpened));
        assert_eq!(
            Closed::read(1000, b"bye"),
            Some(Closed::Opened {
                code: 1000,
                reason: "bye".to_owned()
            })
        );
        assert_eq!(
            Closed::read(1009, b"over 67108864 bytes of messages waiting"),
            Some(Closed::Opened {
                code: 1009,
                reason: "over 67108864 bytes of messages waiting".to_owned()
            })
        );
        // A code past what a close can carry is kept as the largest.
        assert_eq!(
            Closed::read(70_000, b""),
            Some(Closed::Opened {
                code: u16::MAX,
                reason: String::new()
            })
        );
    }
}
