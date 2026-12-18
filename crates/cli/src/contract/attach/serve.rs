//! `attach --serve`: the bridge between a web build's page and `shuyi
//! attach` (ADR-0190). A page can't listen, so the web build's link dials
//! out over a WebSocket to this bridge, which listens on loopback and
//! passes the link's JSON lines between the page and one client, so
//! `shuyi attach` and MCP's `link` reach a web build exactly as a native
//! one.
//!
//! It answers no contract operation: it prints lines until it is stopped,
//! the first of them the hash to open the page with,
//! `#link=127.0.0.1:<port>&token=<token>`, then one when a page or a
//! client comes or goes. Threads and blocking sockets: it is a tool, not a
//! frame.
//!
//! - A connection whose first line is an HTTP `GET` is the page:
//!   `tungstenite` serves it as a WebSocket. Its `Origin` must be
//!   `http://127.0.0.1` or `http://localhost` at any port, or the one
//!   `--origin` names (403 otherwise); its first message must be a
//!   [`Page::Hello`] with the token and this `shuyi`'s link version.
//! - Any other connection is a client speaking the link's lines. The
//!   bridge checks its hello itself, then passes its lines, hello first, to
//!   the page, one a message, and the page's answers back. When the client
//!   goes, the page hears [`Request::Detached`]; on [`Page::Close`] the
//!   bridge closes the client.
//! - One page and one client at a time: a second of either hears `busy`.
//!   A client with no page attached is told to open the page and closed;
//!   when the page goes, the client is closed with an error saying so.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use shuyi_platform::link::{Answer, MAX_LINE, MAX_UNSENT, Page, Request, VERSION};
use tungstenite::handshake::server::{ErrorResponse, Request as Http, Response};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{Message, WebSocket};

/// How long a new connection may take to say who it is: its first bytes,
/// a page's handshake and hello, a client's hello.
const HELLO: Duration = Duration::from_secs(10);

/// How long the page's thread sleeps when the page has sent nothing,
/// before it sends what the client sent and reads the page again.
const POLL: Duration = Duration::from_millis(5);

/// How long the accepting loop sleeps when no one connects.
const IDLE: Duration = Duration::from_millis(5);

/// How long a refused client is read, waiting for it to hang up.
const REFUSED: Duration = Duration::from_secs(5);

/// How long a write to a client may wait for it to read: past it, the
/// client is let go, so one that stopped reading never holds the page.
const WRITE: Duration = Duration::from_secs(10);

/// The most connections that may be saying who they are at once: past it,
/// a new one is closed at once, so connections without the token can't
/// pile up threads.
const MAX_PENDING: usize = 16;

/// The most of the bridge's own lines waiting to be printed: past it, a
/// line is dropped, so refused connections can't pile them up.
const MAX_SAID: usize = 1024;

/// What `attach --serve` was asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ServeInput {
    /// The port on 127.0.0.1: 0, the default, takes a free one.
    pub port: u16,
    /// One more origin a page may come from, beside 127.0.0.1's and
    /// localhost's.
    pub origin: Option<String>,
}

/// The usage of `attach --serve`.
pub fn usage(command: &str) -> String {
    format!(
        "usage: {command} attach --serve [--port P] [--origin <url>]\n\n\
         a bridge to a web build's live link: a page can't listen, so it dials out to this,\n\
         on 127.0.0.1. Its first line is the hash to open the page with\n\
         (`#link=127.0.0.1:<port>&token=<token>`), on a debug web build with the `link` feature\n\
         (`cargo shuyi web --link`); then `{command} attach 127.0.0.1:<port> --token <token> …`\n\
         reaches the game as it reaches a native build. It prints a line when the page or a\n\
         client comes or goes, until it is stopped.\n\n  \
         --port P        the port on 127.0.0.1 (0, the default, takes a free one)\n  \
         --origin <url>  one more origin the page may be served from, beside\n                  \
         http://127.0.0.1 and http://localhost at any port\n"
    )
}

/// Reads `attach --serve`'s arguments (`--serve` among them, not `--json`).
pub fn parse_args(args: &[String]) -> Result<ServeInput, String> {
    let mut input = ServeInput::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = || {
            iter.next()
                .ok_or_else(|| format!("{arg} needs a value"))
                .cloned()
        };
        match arg.as_str() {
            "--serve" => {}
            "--port" => {
                let text = value()?;
                input.port = text
                    .parse()
                    .map_err(|_| format!("--port: 0 to 65535, not {text}"))?;
            }
            "--origin" => {
                let origin = value()?;
                if !origin.starts_with("http://") && !origin.starts_with("https://") {
                    return Err(format!(
                        "--origin: an http:// or https:// origin, not {origin}"
                    ));
                }
                input.origin = Some(origin.trim_end_matches('/').to_owned());
            }
            other => return Err(format!("{other}: not an option of --serve")),
        }
    }
    Ok(input)
}

/// Whether a page whose `Origin` header is `origin` may attach: one served
/// from `http://127.0.0.1` or `http://localhost`, at any port, or from
/// `extra` (`--origin`). A request with no `Origin` is no browser's page.
pub fn origin_allowed(origin: Option<&str>, extra: Option<&str>) -> bool {
    let Some(origin) = origin else {
        return false;
    };
    if extra.is_some_and(|extra| extra.trim_end_matches('/') == origin) {
        return true;
    }
    let Some(rest) = origin.strip_prefix("http://") else {
        return false;
    };
    let (host, port) = match rest.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (rest, None),
    };
    matches!(host, "127.0.0.1" | "localhost") && port.is_none_or(|port| port.parse::<u16>().is_ok())
}

/// `bytes` as lowercase hex.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        // Writing to a `String` can't fail.
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// A token as a build's listener makes one: 128 bits from the system, as
/// hex.
pub fn random_token() -> Result<String, String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| format!("the system gave no random bytes: {e}"))?;
    Ok(hex(&bytes))
}

/// `attach --serve`: prints the hash, then a line for each page or client
/// that comes or goes, until it is stopped. Returns an exit code only if
/// it can't start: 3, a setup to fix.
pub fn main(input: &ServeInput) -> u8 {
    serve(input, |line| println!("{line}"), || false)
}

/// [`main`]'s work: the bridge's lines handed to `print`, the hash first,
/// until `stop` says so (checked about every 100 ms). 0 once stopped; 3,
/// having said why, if it can't start.
fn serve(input: &ServeInput, mut print: impl FnMut(&str), stop: impl Fn() -> bool) -> u8 {
    let bridge = random_token().and_then(|token| {
        Bridge::start(input, token)
            .map_err(|e| format!("can't listen on 127.0.0.1:{}: {e}", input.port))
    });
    let bridge = match bridge {
        Ok(bridge) => bridge,
        Err(e) => {
            eprintln!("attach --serve: {e}");
            return 3;
        }
    };
    print(&bridge.hash());
    while !stop() {
        if let Some(line) = bridge.next_line(Duration::from_millis(100)) {
            print(&line);
        }
    }
    0
}

/// The page attached: its id, and the lines for it.
struct PageEnd {
    id: u64,
    to_page: Sender<String>,
    /// Since when the bridge has waited for the page to say it took its
    /// client's going ([`Page::Detached`]): what it sends meanwhile was for
    /// the client that went, and the next client waits. A page that hasn't
    /// said so within [`HELLO`] is let go.
    detaching: Option<Instant>,
}

/// The client attached: its id, and its socket.
struct ClientEnd {
    id: u64,
    stream: Arc<TcpStream>,
}

/// Who is attached.
#[derive(Default)]
struct State {
    page: Option<PageEnd>,
    client: Option<ClientEnd>,
}

/// What every connection's thread shares.
struct Shared {
    token: String,
    origin: Option<String>,
    hash: String,
    state: Mutex<State>,
    lines: SyncSender<String>,
    stop: AtomicBool,
    next_id: AtomicU64,
    /// The connections still saying who they are: each one's key, a copy
    /// of its socket, and when it must have said so. The accepting loop
    /// closes one past its time, however slowly it trickles bytes.
    admitting: Mutex<Vec<(u64, TcpStream, Instant)>>,
}

/// A connection's place in [`Shared::admitting`], given back when dropped:
/// once it has said who it is, or has gone.
struct Pending<'a> {
    shared: &'a Shared,
    key: u64,
}

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        self.shared
            .admitting()
            .retain(|(key, _, _)| *key != self.key);
    }
}

impl Shared {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Prints `line` (the bridge's output).
    fn say(&self, line: impl Into<String>) {
        let _ = self.lines.try_send(line.into());
    }

    fn admitting(&self) -> std::sync::MutexGuard<'_, Vec<(u64, TcpStream, Instant)>> {
        self.admitting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Lets the client go, if it is still `id` (any, for `None`): `last`
    /// sent to it first, if given. With `detach`, the page is told, in the
    /// same lock that frees the client's place, so its `Detached` goes
    /// before any next client's hello, and the next client waits for the
    /// page to take it.
    fn drop_client(&self, id: Option<u64>, last: Option<&str>, detach: bool) -> bool {
        let client = {
            let mut state = self.state();
            let client = match &state.client {
                Some(client) if id.is_none_or(|id| id == client.id) => state.client.take(),
                _ => None,
            };
            if detach
                && client.is_some()
                && let Some(page) = &mut state.page
            {
                let sent = page.to_page.send(Request::Detached.to_line()).is_ok();
                page.detaching = sent.then(Instant::now);
            }
            client
        };
        let Some(client) = client else {
            return false;
        };
        close(&client.stream, last);
        true
    }
}

/// Sends `last`, if given, to a client, and closes it.
fn close(stream: &TcpStream, last: Option<&str>) {
    if let Some(last) = last {
        let _ = (&*stream).write_all(format!("{last}\n").as_bytes());
    }
    let _ = stream.shutdown(Shutdown::Both);
}

/// The bridge, listening on 127.0.0.1 in a thread of its own until it is
/// dropped.
pub struct Bridge {
    address: SocketAddr,
    shared: Arc<Shared>,
    lines: Receiver<String>,
    thread: Option<JoinHandle<()>>,
}

impl Bridge {
    /// Listens on `127.0.0.1:<input.port>` for a page and clients with
    /// `token`.
    pub fn start(input: &ServeInput, token: String) -> std::io::Result<Self> {
        let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, input.port))?;
        socket.set_nonblocking(true)?;
        let address = socket.local_addr()?;
        let (tx, lines) = mpsc::sync_channel(MAX_SAID);
        let shared = Arc::new(Shared {
            hash: format!("#link={address}&token={token}"),
            token,
            origin: input.origin.clone(),
            state: Mutex::new(State::default()),
            lines: tx,
            stop: AtomicBool::new(false),
            next_id: AtomicU64::new(1),
            admitting: Mutex::new(Vec::new()),
        });
        let accepting = Arc::clone(&shared);
        let thread = thread::spawn(move || accept(&socket, &accepting));
        Ok(Self {
            address,
            shared,
            lines,
            thread: Some(thread),
        })
    }

    /// Where it listens.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The hash to open the page with: `#link=127.0.0.1:<port>&token=<token>`.
    pub fn hash(&self) -> String {
        self.shared.hash.clone()
    }

    /// The next line it prints, waiting at most `wait`.
    pub fn next_line(&self, wait: Duration) -> Option<String> {
        self.lines.recv_timeout(wait).ok()
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        self.shared.drop_client(None, None, false);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Takes connections until the bridge stops, each in a thread of its own,
/// at most [`MAX_PENDING`] of them saying who they are at once, each closed
/// if it hasn't within [`HELLO`].
fn accept(socket: &TcpListener, shared: &Arc<Shared>) {
    while !shared.stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        for (_, stream, deadline) in shared.admitting().iter() {
            if now >= *deadline {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
        match socket.accept() {
            Ok((stream, _)) => admit(stream, shared),
            Err(_) => thread::sleep(IDLE),
        }
    }
}

/// Starts `stream`'s thread, if fewer than [`MAX_PENDING`] are saying who
/// they are; else closes it.
fn admit(stream: TcpStream, shared: &Arc<Shared>) {
    let key = shared.id();
    {
        let mut admitting = shared.admitting();
        let Ok(copy) = stream.try_clone() else {
            return;
        };
        if admitting.len() >= MAX_PENDING {
            return;
        }
        admitting.push((key, copy, Instant::now() + HELLO));
    }
    let shared = Arc::clone(shared);
    thread::spawn(move || {
        let pending = Pending {
            shared: &shared,
            key,
        };
        connection(stream, &shared, pending);
    });
}

/// A connection: the page if it starts as an HTTP `GET`, else a client.
/// One that hasn't sent its first four bytes within [`HELLO`], or by the
/// time the bridge stops, is closed.
#[expect(
    clippy::disallowed_methods,
    reason = "a read past `HELLO` closes the connection: none is read again after it times out (4224)"
)]
fn connection(stream: TcpStream, shared: &Shared, pending: Pending<'_>) {
    if stream.set_nonblocking(false).is_err() || stream.set_read_timeout(Some(HELLO)).is_err() {
        return;
    }
    let _ = stream.set_nodelay(true);
    let deadline = Instant::now() + HELLO;
    let mut first = [0; 4];
    let mut seen = 0;
    while seen < first.len() {
        if shared.stop.load(Ordering::Relaxed) || Instant::now() >= deadline {
            return;
        }
        match stream.peek(&mut first) {
            Ok(0) | Err(_) => return,
            Ok(n) if n == seen => thread::sleep(IDLE),
            Ok(n) => seen = n,
        }
    }
    if &first == b"GET " {
        page(stream, shared, pending);
    } else {
        client(stream, shared, pending);
    }
}

/// The page: its handshake, its hello, then its messages both ways until
/// it goes.
fn page(stream: TcpStream, shared: &Shared, pending: Pending<'_>) {
    let mut origin = None;
    // The callback's type is tungstenite's, its error a whole HTTP response.
    #[allow(clippy::result_large_err)]
    let check = |request: &Http, response: Response| -> Result<Response, ErrorResponse> {
        origin = request
            .headers()
            .get("Origin")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        if origin_allowed(origin.as_deref(), shared.origin.as_deref()) {
            return Ok(response);
        }
        let mut refused = ErrorResponse::new(Some("this page's origin may not attach".to_owned()));
        *refused.status_mut() = tungstenite::http::StatusCode::FORBIDDEN;
        Err(refused)
    };
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_UNSENT))
        .max_frame_size(Some(MAX_UNSENT));
    let Ok(mut ws) = tungstenite::accept_hdr_with_config(stream, check, Some(config)) else {
        if !origin_allowed(origin.as_deref(), shared.origin.as_deref()) {
            let from = origin.as_deref().unwrap_or("no origin");
            shared.say(format!(
                "refused a page from {from}: not 127.0.0.1, localhost or --origin"
            ));
        }
        return;
    };
    let Ok(Message::Text(text)) = ws.read() else {
        shared.say("refused a page that said no hello");
        return;
    };
    let game = match Page::from_line(&text) {
        Some(Page::Hello { token, link, game }) if token == shared.token && link == VERSION => game,
        Some(Page::Hello { token, link, .. }) if token == shared.token => {
            shared.say(format!(
                "refused a page of link version {link}: this shuyi speaks {VERSION}; build the game with this shuyi's engine"
            ));
            let _ = ws.close(None);
            return;
        }
        _ => {
            shared.say("refused a page whose hello had the wrong token");
            let _ = ws.close(None);
            return;
        }
    };
    let (to_page, lines) = mpsc::channel();
    let id = shared.id();
    {
        let mut state = shared.state();
        if state.page.is_some() {
            drop(state);
            let _ = ws.send(Message::text(Answer::Busy.to_line()));
            let _ = ws.close(None);
            shared.say(format!(
                "refused a second page ({game}): a page is attached"
            ));
            return;
        }
        state.page = Some(PageEnd {
            id,
            to_page,
            detaching: None,
        });
    }
    drop(pending);
    shared.say(format!("page attached: {game}"));
    pump(&mut ws, &lines, shared, id);
    // The page and its client go together, in one lock: a page and client
    // that come after are never closed for this one.
    let client = {
        let mut state = shared.state();
        if state.page.as_ref().is_some_and(|page| page.id == id) {
            state.page = None;
            state.client.take()
        } else {
            None
        }
    };
    if let Some(client) = client {
        let error = Answer::Error {
            error: format!(
                "the web page ({game}) closed its link: open it again with the hash `attach --serve` printed"
            ),
        };
        close(&client.stream, Some(&error.to_line()));
        shared.say("client closed: the page went");
    }
    shared.say(format!("page went: {game}"));
}

/// Passes the client's lines to the page and the page's messages to the
/// client, until the page goes or the bridge stops.
fn pump(ws: &mut WebSocket<TcpStream>, lines: &Receiver<String>, shared: &Shared, page: u64) {
    if ws.get_ref().set_write_timeout(Some(WRITE)).is_err() {
        return;
    }
    let stuck = || {
        shared
            .state()
            .page
            .as_ref()
            .and_then(|end| end.detaching)
            .is_some_and(|since| since.elapsed() >= HELLO)
    };
    'pump: while !shared.stop.load(Ordering::Relaxed) {
        if stuck() {
            shared.say("page let go: it never said it took its client's going");
            break;
        }
        while let Ok(line) = lines.try_recv() {
            if stuck() {
                shared.say("page let go: it never said it took its client's going");
                break 'pump;
            }
            if ws.send(Message::text(line)).is_err() {
                return;
            }
        }
        match read_now(ws) {
            Ok(Some(Message::Text(text))) => from_page(&text, shared, page),
            Ok(Some(_)) => {}
            Ok(None) => thread::sleep(POLL),
            Err(_) => return,
        }
    }
    let _ = ws.close(None);
}

/// The next message `ws` has read, without waiting: `None` if none has
/// come. The socket is non-blocking for the read alone, and never read with
/// a timeout: on Windows, a read that times out can lose what arrives as it
/// ends, and the next read goes on without it (4224).
fn read_now(ws: &mut WebSocket<TcpStream>) -> tungstenite::Result<Option<Message>> {
    ws.get_ref().set_nonblocking(true)?;
    let read = ws.read();
    ws.get_ref().set_nonblocking(false)?;
    match read {
        Ok(message) => Ok(Some(message)),
        Err(tungstenite::Error::Io(e)) if e.kind() == ErrorKind::WouldBlock => Ok(None),
        Err(e) => Err(e),
    }
}

/// A message from the page `page`: its own [`Page::Close`] or
/// [`Page::Detached`], or an answer line for the client. While the page
/// hasn't taken the last client's going, what it sends was for that client,
/// and is dropped.
fn from_page(text: &str, shared: &Shared, page: u64) {
    let message = Page::from_line(text);
    let client = {
        let mut state = shared.state();
        let Some(end) = state.page.as_mut().filter(|end| end.id == page) else {
            return;
        };
        if let Some(since) = end.detaching {
            // Too late: the pump lets the page go at its next turn.
            if message == Some(Page::Detached) && since.elapsed() < HELLO {
                end.detaching = None;
            }
            return;
        }
        state
            .client
            .as_ref()
            .map(|client| (client.id, Arc::clone(&client.stream)))
    };
    let Some((id, stream)) = client else {
        return;
    };
    match message {
        Some(Page::Close) => {
            // Lines the client sent before this may still reach the page's
            // new server and close again: the next client waits for the
            // page to take a `Detached` after them.
            if shared.drop_client(Some(id), None, true) {
                shared.say("client closed by the page");
            }
        }
        Some(_) => {}
        None => {
            if (&*stream)
                .write_all(format!("{text}\n").as_bytes())
                .is_err()
                && shared.drop_client(Some(id), None, true)
            {
                shared.say("client let go: it stopped reading");
            }
        }
    }
}

/// Why a client's first line is no hello the bridge takes, and the line
/// to send it before closing it, if any.
fn hello_of(line: &str, token: &str) -> Result<(), Option<String>> {
    match serde_json::from_str::<Request>(line) {
        Ok(Request::Hello { token: given, link }) if given == token => {
            if link == VERSION {
                Ok(())
            } else {
                let answer = Answer::Hello {
                    link: VERSION,
                    game: String::new(),
                };
                Err(Some(answer.to_line()))
            }
        }
        _ => Err(None),
    }
}

/// A client: its hello, then its lines to the page until it goes.
fn client(stream: TcpStream, shared: &Shared, pending: Pending<'_>) {
    let Ok(read) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(read);
    let mut line = String::new();
    if read_line(&mut reader, &mut line).is_none() {
        return;
    }
    if let Err(last) = hello_of(line.trim_end_matches(['\n', '\r']), &shared.token) {
        let why = if last.is_some() {
            "of another link version"
        } else {
            "whose hello had the wrong token"
        };
        shared.say(format!("refused a client {why}"));
        if let Some(last) = last {
            let _ = (&stream).write_all(format!("{last}\n").as_bytes());
        }
        let _ = stream.shutdown(Shutdown::Both);
        return;
    }
    drop(pending);
    let _ = stream.set_write_timeout(Some(WRITE));
    let id = shared.id();
    let registered = register(shared, id, stream);
    let to_page = match registered {
        Ok(to_page) => to_page,
        Err(answer) => {
            shared.say(if answer == Answer::Busy {
                "refused a second client: a client is attached"
            } else {
                "refused a client: no page is attached"
            });
            refuse(reader.get_ref(), &answer);
            return;
        }
    };
    shared.say("client attached");
    #[expect(
        clippy::disallowed_methods,
        reason = "takes the hello's timeout off: the client's lines are read with none (4224)"
    )]
    let _ = reader.get_ref().set_read_timeout(None);
    loop {
        let text = line.trim_end_matches(['\n', '\r']);
        if matches!(serde_json::from_str::<Request>(text), Ok(Request::Detached)) {
            shared.say("client let go: it sent the bridge's own `detached`");
            break;
        }
        // Sent only while this client holds the place, in the lock that
        // frees it: a line read before it was let go never reaches the page
        // after the `Detached` that follows it.
        let sent = {
            let state = shared.state();
            state.client.as_ref().is_some_and(|client| client.id == id)
                && to_page.send(text.to_owned()).is_ok()
        };
        if !sent {
            break;
        }
        line.clear();
        if read_line(&mut reader, &mut line).is_none() {
            break;
        }
    }
    drop(to_page);
    if shared.drop_client(Some(id), None, true) {
        shared.say("client went");
    }
}

/// Takes `stream` as the client `id`, once the page has taken the last
/// client's going (at most [`HELLO`] later): the lines for the page, or
/// what to tell the client instead.
fn register(shared: &Shared, id: u64, stream: TcpStream) -> Result<Sender<String>, Answer> {
    let deadline = Instant::now() + HELLO;
    loop {
        {
            let mut state = shared.state();
            match (&state.page, &state.client) {
                (_, Some(_)) => return Err(Answer::Busy),
                (None, None) => {
                    return Err(Answer::Error {
                        error: format!(
                            "no web page is attached to this bridge: open the web build with {}",
                            shared.hash
                        ),
                    });
                }
                (Some(page), None) if page.detaching.is_none() => {
                    let to_page = page.to_page.clone();
                    state.client = Some(ClientEnd {
                        id,
                        stream: Arc::new(stream),
                    });
                    return Ok(to_page);
                }
                (Some(_), None) if Instant::now() >= deadline => return Err(Answer::Busy),
                (Some(_), None) => {}
            }
        }
        thread::sleep(IDLE);
    }
}

/// Reads one line into `line`, at most a byte past [`MAX_LINE`] (the page's
/// server closes the client on a longer one); `None` once the client has
/// gone.
fn read_line(reader: &mut BufReader<TcpStream>, line: &mut String) -> Option<()> {
    let most = u64::try_from(MAX_LINE).unwrap_or(u64::MAX) + 1;
    match reader.by_ref().take(most).read_line(line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(()),
    }
}

/// Tells a client `answer` and closes the bridge's side, reading what it
/// sends until it hangs up (at most [`REFUSED`]), so closing never resets
/// the connection before it reads the answer.
fn refuse(stream: &TcpStream, answer: &Answer) {
    let mut writer = stream;
    let _ = writer.write_all(format!("{}\n", answer.to_line()).as_bytes());
    let _ = stream.shutdown(Shutdown::Write);
    #[expect(
        clippy::disallowed_methods,
        reason = "what a refused client sends is thrown away, and a read that times out ends the loop (4224)"
    )]
    let _ = stream.set_read_timeout(Some(REFUSED));
    let deadline = Instant::now() + REFUSED;
    let mut sink = [0; 4096];
    let mut reader = stream;
    while Instant::now() < deadline && matches!(reader.read(&mut sink), Ok(n) if n > 0) {}
}

#[cfg(test)]
mod tests;
