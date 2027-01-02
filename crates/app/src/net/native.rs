//! The desktop's client: `tungstenite` in sync mode on a thread of its
//! own, over a `TcpStream` or rustls's `StreamOwned` on one, joined to the
//! game's thread by `std::sync::mpsc` channels.
//!
//! The thread dials with a blocking connect bounded by the connect timeout,
//! then puts the socket in non-blocking mode for the TLS and WebSocket
//! handshakes and the link's life: each turn of its loop flushes what is
//! waiting, reads one message, and takes the next send, or waits up to
//! [`IDLE`] for one when nothing came in. So a send leaves at once, and a
//! message in waits at most about [`IDLE`] plus the game's frame. Every
//! [`WsOptions::ping_every`] it pings, numbered, and times the server's
//! pong of the last. A link that owes a pong, or takes no send, and gives
//! no byte for [`WsOptions::silent_timeout`] is closed.
//!
//! A write that fails on an open link doesn't end it: [`Wire`] keeps the
//! error, and the loop reads on for the server's close frame.

use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Request;
use tungstenite::{HandshakeError, Message, WebSocket};

use super::{ConnectError, WsClose, WsError, WsEvent, WsOptions};

/// The longest the thread waits for a send when nothing came in.
const IDLE: Duration = Duration::from_millis(1);
/// The connect deadline of a timeout the clock can't hold.
const FAR: Duration = Duration::from_hours(365 * 24);
/// How long a close waits for the server's answer before it lets go.
const CLOSE_WAIT: Duration = Duration::from_secs(1);
/// The most bytes of received messages waiting for `poll`: past it the
/// thread reads nothing more, and the server's sends wait in TCP.
const INBOUND_CAP: usize = 4 << 20;

/// What a received message of `len` bytes counts against [`INBOUND_CAP`]:
/// an empty one costs its event too.
fn inbound_cost(len: usize) -> usize {
    len + 64
}

/// What the game's thread asks of the client's.
enum Command {
    Send(Vec<u8>),
    Close,
}

/// What both threads read.
#[derive(Debug, Default)]
struct Shared {
    /// The client was dropped: end now.
    cancelled: AtomicBool,
    /// The thread hasn't passed its blocking calls (the roots, the lookup,
    /// the TCP connect), which end by the connect timeout at the latest.
    dialing: AtomicBool,
    /// Bytes handed to `send` and not yet written to the socket.
    queued: AtomicUsize,
    /// Bytes of received messages not yet handed out by `poll`.
    inbound: AtomicUsize,
    /// `close` was called: the link ends within twice [`CLOSE_WAIT`], even
    /// behind a send the server never takes.
    close_asked: AtomicBool,
    /// The last round trip from a ping to its pong, in microseconds; 0
    /// before the first.
    round_trip_us: AtomicU64,
}

/// Where to connect, read from the URL.
struct Target {
    request: Request,
    host: String,
    port: u16,
    tls: bool,
}

pub(super) struct Client {
    commands: Sender<Command>,
    events: Receiver<WsEvent>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    cap: usize,
    /// Events read from the thread and not yet handed out.
    pending: Vec<WsEvent>,
    /// The link opened (or ended): a close goes through the thread.
    opened: bool,
    /// Closed before it opened: the thread is let go, and its events too.
    given_up: bool,
}

impl core::fmt::Debug for Client {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Client")
            .field("cap", &self.cap)
            .field("shared", &self.shared)
            .finish_non_exhaustive()
    }
}

impl Client {
    pub(super) fn connect(url: &str, options: WsOptions) -> Result<Self, ConnectError> {
        let target = target(url)?;
        let (commands, commands_in) = mpsc::channel();
        let (events_out, events) = mpsc::channel();
        let shared = Arc::new(Shared {
            dialing: AtomicBool::new(true),
            ..Shared::default()
        });
        let cap = options.outbound_cap();
        let thread = {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("shuyi-ws".to_owned())
                .spawn(move || run(&target, &options, &shared, &commands_in, &events_out))
                .map_err(|e| ConnectError::Thread(e.to_string()))?
        };
        Ok(Self {
            commands,
            events,
            shared,
            thread: Some(thread),
            cap,
            pending: Vec::new(),
            opened: false,
            given_up: false,
        })
    }

    pub(super) fn send(&mut self, bytes: &[u8]) -> Result<(), WsError> {
        if bytes.len() > self.cap {
            return Err(WsError::TooLarge {
                len: bytes.len(),
                max: self.cap,
            });
        }
        let queued = self.shared.queued.load(Ordering::Acquire);
        let room = self.cap.saturating_sub(queued);
        if bytes.len() > room {
            return Err(WsError::Full {
                len: bytes.len(),
                room,
            });
        }
        // Only this thread adds, so the room can only have grown since.
        self.shared.queued.fetch_add(bytes.len(), Ordering::AcqRel);
        if self.commands.send(Command::Send(bytes.to_vec())).is_err() {
            self.shared.queued.fetch_sub(bytes.len(), Ordering::AcqRel);
            return Err(WsError::Closed);
        }
        Ok(())
    }

    /// Moves what the thread sent into `pending`, unless it was let go.
    fn take_events(&mut self) {
        if !self.given_up {
            self.pending.extend(self.events.try_iter());
            self.opened |= !self.pending.is_empty();
        }
    }

    pub(super) fn poll(&mut self) -> Vec<WsEvent> {
        self.take_events();
        let events = core::mem::take(&mut self.pending);
        for event in &events {
            if let WsEvent::Binary(bytes) = event {
                self.shared
                    .inbound
                    .fetch_sub(inbound_cost(bytes.len()), Ordering::AcqRel);
            }
        }
        events
    }

    pub(super) fn round_trip(&self) -> Option<Duration> {
        match self.shared.round_trip_us.load(Ordering::Acquire) {
            0 => None,
            micros => Some(Duration::from_micros(micros)),
        }
    }

    pub(super) fn close(&mut self) {
        self.take_events();
        if !self.opened {
            // Still connecting (the lookup, TCP or a handshake, none of
            // which a close can wake): let the thread go, as a drop does,
            // and the link is closed now.
            self.shared.cancelled.store(true, Ordering::Release);
            self.given_up = true;
            self.pending.push(WsEvent::Closed(WsClose::Normal));
            return;
        }
        self.shared.close_asked.store(true, Ordering::Release);
        // A thread already gone has closed.
        let _ = self.commands.send(Command::Close);
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.shared.cancelled.store(true, Ordering::Release);
        let Some(thread) = self.thread.take() else {
            return;
        };
        // A lookup or a TCP connect can't be woken: that thread ends by
        // the connect timeout on its own, and a screen's cancel doesn't
        // wait for it.
        if !self.shared.dialing.load(Ordering::Acquire) {
            let _ = thread.join();
        }
    }
}

/// Reads `url` into where to connect.
fn target(url: &str) -> Result<Target, ConnectError> {
    let request = url
        .into_client_request()
        .map_err(|e| ConnectError::InvalidUrl(e.to_string()))?;
    let uri = request.uri();
    let tls = match uri.scheme_str() {
        Some("ws") => false,
        Some("wss") => true,
        _ => {
            return Err(ConnectError::InvalidUrl(format!(
                "{url} starts with neither ws:// nor wss://"
            )));
        }
    };
    let host = uri
        .host()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| ConnectError::InvalidUrl(format!("{url} names no host")))?;
    // An IPv6 address is written in brackets in a URL, and bare elsewhere.
    let host = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let port = uri.port_u16().unwrap_or(if tls { 443 } else { 80 });
    Ok(Target {
        request,
        host,
        port,
        tls,
    })
}

/// The client's thread: connects, then serves the link until it closes.
fn run(
    target: &Target,
    options: &WsOptions,
    shared: &Shared,
    commands: &Receiver<Command>,
    events: &Sender<WsEvent>,
) {
    // A timeout past what the clock can hold (`Duration::MAX`) waits a year.
    let start = Instant::now();
    let deadline = start
        .checked_add(options.connect_timeout())
        .unwrap_or_else(|| start + FAR);
    let close = match open(target, options, deadline, shared) {
        Ok(socket) => {
            let _ = events.send(WsEvent::Open);
            serve(socket, options, shared, commands, events)
        }
        Err(close) => close,
    };
    // The game may have dropped the client: then nobody hears it.
    let _ = events.send(WsEvent::Closed(close));
}

/// The connection under TLS and the WebSocket. A server that closes and
/// drops makes the writes fail while its close frame still waits to be read,
/// so from [`Wire::keep_failures`] on, a write's error is kept and no write
/// returns one: nothing above it stops reading, TLS and tungstenite's own
/// replies included.
struct Wire<T> {
    inner: T,
    /// The handshakes are over.
    keeps: bool,
    /// The first write that failed. Nothing is written after it.
    failed: Option<io::Error>,
}

impl<T> Wire<T> {
    fn new(inner: T) -> Self {
        Self {
            inner,
            keeps: false,
            failed: None,
        }
    }

    fn keep_failures(&mut self) {
        self.keeps = true;
    }

    /// `result`, or `done` when it is a failure to keep.
    fn kept<R>(&mut self, result: io::Result<R>, done: R) -> io::Result<R> {
        match result {
            Err(error) if self.keeps && !is_would_block(&error) => {
                self.failed = Some(error);
                Ok(done)
            }
            result => result,
        }
    }
}

impl<T: Read> Read for Wire<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl<T: Write> Write for Wire<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.failed.is_some() {
            return Ok(buf.len());
        }
        let result = self.inner.write(buf);
        self.kept(result, buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.failed.is_some() {
            return Ok(());
        }
        let result = self.inner.flush();
        self.kept(result, ())
    }
}

/// The socket under the WebSocket: plain, or TLS over it.
enum Socket<T: Read + Write> {
    Plain(Wire<T>),
    Tls(Box<StreamOwned<ClientConnection, Wire<T>>>),
}

/// The socket, and whether it gave anything: a part of a long message is no
/// message yet, and still says the server is there.
struct Stream<T: Read + Write> {
    socket: Socket<T>,
    /// Bytes were read since [`Stream::take_heard`].
    heard: bool,
}

impl<T: Read + Write> Stream<T> {
    fn new(socket: Socket<T>) -> Self {
        Self {
            socket,
            heard: false,
        }
    }

    /// Whether any byte was read since the last call.
    fn take_heard(&mut self) -> bool {
        core::mem::take(&mut self.heard)
    }

    fn wire(&mut self) -> &mut Wire<T> {
        match &mut self.socket {
            Socket::Plain(wire) => wire,
            Socket::Tls(stream) => &mut stream.sock,
        }
    }
}

impl<T: Read + Write> Read for Stream<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = match &mut self.socket {
            Socket::Plain(stream) => stream.read(buf),
            Socket::Tls(stream) => stream.read(buf),
        }?;
        self.heard |= read > 0;
        Ok(read)
    }
}

impl<T: Read + Write> Write for Stream<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match &mut self.socket {
            Socket::Plain(stream) => stream.write(buf),
            Socket::Tls(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match &mut self.socket {
            Socket::Plain(stream) => stream.flush(),
            Socket::Tls(stream) => stream.flush(),
        }
    }
}

/// Connects to `target` by `deadline`: the lookup, TCP, TLS for `wss://`,
/// then the WebSocket's handshake.
fn open(
    target: &Target,
    options: &WsOptions,
    deadline: Instant,
    shared: &Shared,
) -> Result<WebSocket<Stream<TcpStream>>, WsClose> {
    let tls = if target.tls {
        Some(tls_config(options)?)
    } else {
        None
    };
    if shared.cancelled.load(Ordering::Acquire) {
        return Err(WsClose::Normal);
    }
    let dialed = dial(&target.host, target.port, deadline);
    shared.dialing.store(false, Ordering::Release);
    let tcp = dialed?;
    if shared.cancelled.load(Ordering::Acquire) {
        return Err(WsClose::Normal);
    }
    tcp.set_nodelay(true).map_err(|e| io_close(&e))?;
    tcp.set_nonblocking(true).map_err(|e| io_close(&e))?;
    let socket = match tls {
        Some(config) => Socket::Tls(Box::new(tls_handshake(
            config,
            &target.host,
            Wire::new(tcp),
            deadline,
            shared,
        )?)),
        None => Socket::Plain(Wire::new(tcp)),
    };
    let mut attempt = tungstenite::client(target.request.clone(), Stream::new(socket));
    loop {
        match attempt {
            Ok((socket, _response)) => return Ok(socket),
            Err(HandshakeError::Interrupted(handshake)) => {
                wait(deadline, shared)?;
                attempt = handshake.handshake();
            }
            Err(HandshakeError::Failure(error)) => return Err(ws_close(error)),
        }
    }
}

/// The TLS settings: ring's cipher suites, the system's roots and the
/// options' test roots.
fn tls_config(options: &WsOptions) -> Result<Arc<ClientConfig>, WsClose> {
    let mut roots = RootCertStore::empty();
    let native = rustls_native_certs::load_native_certs();
    roots.add_parsable_certificates(native.certs);
    for der in options.test_roots() {
        roots
            .add(CertificateDer::from(der.clone()))
            .map_err(|e| WsClose::Error(format!("a test root is not a certificate: {e}")))?;
    }
    if roots.is_empty() {
        return Err(WsClose::Error(
            "the system has no trusted root certificates".to_owned(),
        ));
    }
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| WsClose::Error(e.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// A TCP connect to the first of `host`'s addresses that answers.
fn dial(host: &str, port: u16, deadline: Instant) -> Result<TcpStream, WsClose> {
    let addresses = match host.parse::<IpAddr>() {
        Ok(ip) => vec![SocketAddr::new(ip, port)],
        Err(_) => lookup(host, port, deadline)?,
    };
    let mut last = None;
    for address in addresses {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(WsClose::TimedOut);
        }
        match TcpStream::connect_timeout(&address, left) {
            Ok(stream) => return Ok(stream),
            Err(error) => last = Some(error),
        }
    }
    Err(match last {
        Some(error) => io_close(&error),
        None => WsClose::Error(format!("{host} has no address")),
    })
}

/// `host`'s addresses, by `deadline`. The system's lookup can't be stopped,
/// so it runs on a thread of its own, which ends with the lookup unheard
/// when the deadline passes first.
fn lookup(host: &str, port: u16, deadline: Instant) -> Result<Vec<SocketAddr>, WsClose> {
    let (found, answer) = mpsc::channel();
    let name = host.to_owned();
    thread::Builder::new()
        .name("shuyi-ws-lookup".to_owned())
        .spawn(move || {
            let addresses = (name.as_str(), port).to_socket_addrs();
            let _ = found.send(addresses.map(Iterator::collect));
        })
        .map_err(|e| WsClose::Error(e.to_string()))?;
    match answer.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(Ok(addresses)) => Ok(addresses),
        Ok(Err(error)) => Err(WsClose::Error(format!("{host}: {error}"))),
        Err(RecvTimeoutError::Timeout) => Err(WsClose::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(WsClose::Error(format!("{host}: no answer"))),
    }
}

/// TLS's handshake over `tcp`, which doesn't block, by `deadline`.
fn tls_handshake(
    config: Arc<ClientConfig>,
    host: &str,
    mut tcp: Wire<TcpStream>,
    deadline: Instant,
    shared: &Shared,
) -> Result<StreamOwned<ClientConnection, Wire<TcpStream>>, WsClose> {
    let name = ServerName::try_from(host.to_owned())
        .map_err(|e| WsClose::Error(format!("{host}: {e}")))?;
    let mut connection =
        ClientConnection::new(config, name).map_err(|e| WsClose::Error(e.to_string()))?;
    while connection.is_handshaking() {
        match connection.complete_io(&mut tcp) {
            Ok((0, 0)) => wait(deadline, shared)?,
            Ok(_) => {}
            Err(error) if is_would_block(&error) => wait(deadline, shared)?,
            Err(error) => return Err(io_close(&error)),
        }
    }
    Ok(StreamOwned::new(connection, tcp))
}

/// A short wait in a handshake, or why it is over.
fn wait(deadline: Instant, shared: &Shared) -> Result<(), WsClose> {
    if shared.cancelled.load(Ordering::Acquire) {
        return Err(WsClose::Normal);
    }
    if Instant::now() >= deadline {
        return Err(WsClose::TimedOut);
    }
    thread::sleep(IDLE);
    Ok(())
}

/// The open link's loop, until it closes.
fn serve<T: Read + Write>(
    mut socket: WebSocket<Stream<T>>,
    options: &WsOptions,
    shared: &Shared,
    commands: &Receiver<Command>,
    events: &Sender<WsEvent>,
) -> WsClose {
    // The bytes of the message tungstenite holds and hasn't written yet.
    let mut unflushed: Option<usize> = None;
    let mut closing: Option<Instant> = None;
    // The server's close frame was read: the link ends as that close,
    // whatever fails around it.
    let mut heard_close = false;
    let mut asked: Option<Instant> = None;
    let mut pings = Pings::new(options.ping_every());
    let mut silence = Silence::new(options.silent_timeout());
    socket.get_mut().wire().keep_failures();
    loop {
        if shared.close_asked.load(Ordering::Acquire) {
            // The close command waits behind an unflushed send; this
            // doesn't.
            let at = *asked.get_or_insert_with(Instant::now);
            if at.elapsed() >= 2 * CLOSE_WAIT {
                return WsClose::Normal;
            }
        }
        if shared.cancelled.load(Ordering::Acquire) {
            // Dropped: a close frame if the socket takes it now, and go.
            let _ = socket.close(None);
            let _ = socket.flush();
            return WsClose::Normal;
        }
        match socket.flush() {
            Ok(()) => {
                if let Some(len) = unflushed.take() {
                    shared.queued.fetch_sub(len, Ordering::AcqRel);
                }
            }
            Err(error) if is_ws_would_block(&error) => {}
            Err(error) => return ended(error, heard_close, socket.get_mut(), shared),
        }
        let mut idle = true;
        let reading = takes_more(shared, socket.get_mut());
        let read = read_if(reading, &mut socket);
        match read {
            Ok(Message::Binary(bytes)) => {
                idle = false;
                hand_over(bytes.into(), shared, events);
            }
            Ok(Message::Text(text)) => {
                idle = false;
                hand_over(text.as_bytes().to_vec(), shared, events);
            }
            // The server closes: no more sends, its answer goes at the next
            // flush, and the link ends at a read after it.
            Ok(Message::Close(_)) => {
                idle = false;
                heard_close = true;
                closing.get_or_insert_with(|| Instant::now() + CLOSE_WAIT);
            }
            Ok(Message::Pong(payload)) => {
                idle = false;
                pings.pong(&payload, shared);
            }
            // A ping is answered at the next flush.
            Ok(_) => idle = false,
            Err(error) if is_ws_would_block(&error) => {}
            Err(error) => return ended(error, heard_close, socket.get_mut(), shared),
        }
        if socket.get_mut().wire().failed.is_some() {
            if heard_close {
                return WsClose::Normal;
            }
            // Read on for the close frame, writing nothing, for a while.
            closing.get_or_insert_with(|| Instant::now() + CLOSE_WAIT);
        }
        if let Some(until) = closing {
            if Instant::now() >= until {
                return end(socket.get_mut(), shared).unwrap_or(WsClose::Normal);
            }
            if idle {
                thread::sleep(IDLE);
            }
            continue;
        }
        // Judged after the read, which takes what waited in the socket while
        // the machine slept. A turn that reads nothing on purpose hears
        // nothing, and a close asked for has its own short wait.
        if socket.get_mut().take_heard() || !reading {
            silence.end();
        } else if silence.is_over(pings.waiting.is_some() || unflushed.is_some()) && asked.is_none()
        {
            return WsClose::TimedOut;
        }
        if unflushed.is_some() {
            if idle {
                thread::sleep(IDLE);
            }
            continue;
        }
        if let Err(close) = pings.send_due(&mut socket) {
            return close;
        }
        match next_command(commands, idle) {
            Ok(Command::Send(bytes)) => {
                let len = bytes.len();
                match written(socket.write(Message::Binary(bytes.into()))) {
                    Ok(()) => unflushed = Some(len),
                    Err(close) => return close,
                }
            }
            Ok(Command::Close) => match written(socket.close(None)) {
                Ok(()) => closing = Some(Instant::now() + CLOSE_WAIT),
                Err(close) => return close,
            },
            Err(RecvTimeoutError::Timeout) => {}
            // The client is gone; `cancelled` is set too.
            Err(RecvTimeoutError::Disconnected) => shared.cancelled.store(true, Ordering::Release),
        }
    }
}

/// Whether the turn reads. Past the inbound cap, nothing is read until the
/// game polls; after a write failed, the close frame is looked for behind one
/// cap more.
fn takes_more<T: Read + Write>(shared: &Shared, stream: &mut Stream<T>) -> bool {
    let cap = if stream.wire().failed.is_some() {
        2 * INBOUND_CAP
    } else {
        INBOUND_CAP
    };
    shared.inbound.load(Ordering::Acquire) < cap
}

/// The next message, or nothing when `reading` is off.
fn read_if<T: Read + Write>(
    reading: bool,
    socket: &mut WebSocket<Stream<T>>,
) -> tungstenite::Result<Message> {
    if reading {
        socket.read()
    } else {
        Err(tungstenite::Error::Io(io::ErrorKind::WouldBlock.into()))
    }
}

/// How a link with a failed write and no close frame ends: [`None`] when no
/// write failed. A close the game asked for makes it a normal one.
fn end<T: Read + Write>(stream: &mut Stream<T>, shared: &Shared) -> Option<WsClose> {
    let error = stream.wire().failed.as_ref()?;
    Some(if shared.close_asked.load(Ordering::Acquire) {
        WsClose::Normal
    } else {
        io_close(error)
    })
}

/// How the link ends when tungstenite gives `error`: as the close frame
/// read, else by the write that failed first, else by `error`.
fn ended<T: Read + Write>(
    error: tungstenite::Error,
    heard_close: bool,
    stream: &mut Stream<T>,
    shared: &Shared,
) -> WsClose {
    if heard_close {
        return WsClose::Normal;
    }
    end(stream, shared).unwrap_or_else(|| ws_close(error))
}

/// Gives the game a message's `bytes`, counted as waiting for its `poll`.
fn hand_over(bytes: Vec<u8>, shared: &Shared, events: &Sender<WsEvent>) {
    shared
        .inbound
        .fetch_add(inbound_cost(bytes.len()), Ordering::AcqRel);
    let _ = events.send(WsEvent::Binary(bytes));
}

/// What a write came to: a socket that is full is no error, as the message
/// is in tungstenite's buffer and the socket takes it at a later flush.
fn written(result: tungstenite::Result<()>) -> Result<(), WsClose> {
    match result {
        Err(error) if !is_ws_would_block(&error) => Err(ws_close(error)),
        _ => Ok(()),
    }
}

/// How long the server has owed an answer with nothing read.
struct Silence {
    timeout: Duration,
    /// When the server first owed an answer since something was last read.
    /// Not the last read itself: a link quiet for long with nothing asked
    /// is not silent at its next ping.
    since: Option<Instant>,
}

impl Silence {
    fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            since: None,
        }
    }

    /// Something was read, or nothing could be.
    fn end(&mut self) {
        self.since = None;
    }

    /// Whether the silence has lasted the timeout, at a turn that read
    /// nothing, when the server `owes` a pong or the taking of a send.
    fn is_over(&mut self, owes: bool) -> bool {
        if !owes {
            self.since = None;
            return false;
        }
        self.since.get_or_insert_with(Instant::now).elapsed() >= self.timeout
    }
}

/// The pings of a link: each numbered, and the last one's time, to time
/// its pong. A pong of an earlier ping is not timed. While a ping waits
/// for its pong, the next waits [`UNANSWERED`] intervals: a link that
/// writes nothing gets no more pings piled up behind it.
struct Pings {
    every: Duration,
    next_at: Instant,
    /// Pings sent.
    sent: u64,
    /// The ping waiting for its pong: its number and when it went.
    waiting: Option<(u64, Instant)>,
}

/// How many intervals a ping waits for its pong before the next is sent.
const UNANSWERED: u32 = 4;

impl Pings {
    fn new(every: Duration) -> Self {
        Self {
            every,
            next_at: Instant::now()
                .checked_add(every)
                .unwrap_or_else(|| Instant::now() + FAR),
            sent: 0,
            waiting: None,
        }
    }

    /// The next ping's payload, when one is due.
    fn due(&mut self) -> Option<[u8; 8]> {
        let now = Instant::now();
        if now < self.next_at {
            return None;
        }
        if let Some((_, at)) = self.waiting
            && now.saturating_duration_since(at) < self.every.saturating_mul(UNANSWERED)
        {
            return None;
        }
        let number = self.sent;
        self.sent += 1;
        self.waiting = Some((number, now));
        self.next_at = now.checked_add(self.every).unwrap_or(now + FAR);
        Some(number.to_le_bytes())
    }

    /// Sends the next ping on `socket`, when one is due.
    fn send_due<T: Read + Write>(
        &mut self,
        socket: &mut WebSocket<Stream<T>>,
    ) -> Result<(), WsClose> {
        let Some(payload) = self.due() else {
            return Ok(());
        };
        written(socket.write(Message::Ping(payload.to_vec().into())))
    }

    /// Keeps the round trip of the ping waiting in `shared`, if `payload`
    /// is its pong: each ping is timed once.
    fn pong(&mut self, payload: &[u8], shared: &Shared) {
        let Some((number, at)) = self.waiting else {
            return;
        };
        if payload == number.to_le_bytes() {
            self.waiting = None;
            let micros = u64::try_from(at.elapsed().as_micros()).unwrap_or(u64::MAX);
            shared.round_trip_us.store(micros.max(1), Ordering::Release);
        }
    }
}

/// The game's next command: waited for up to [`IDLE`] when the link was
/// `idle`, else taken only if it is there.
fn next_command(commands: &Receiver<Command>, idle: bool) -> Result<Command, RecvTimeoutError> {
    if idle {
        commands.recv_timeout(IDLE)
    } else {
        commands.try_recv().map_err(|e| match e {
            mpsc::TryRecvError::Empty => RecvTimeoutError::Timeout,
            mpsc::TryRecvError::Disconnected => RecvTimeoutError::Disconnected,
        })
    }
}

fn is_would_block(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

fn is_ws_would_block(error: &tungstenite::Error) -> bool {
    matches!(error, tungstenite::Error::Io(e) if is_would_block(e))
}

/// Why the link closed, from a socket's error.
fn io_close(error: &io::Error) -> WsClose {
    match error.kind() {
        io::ErrorKind::ConnectionRefused => WsClose::Refused,
        io::ErrorKind::TimedOut => WsClose::TimedOut,
        _ => WsClose::Error(error.to_string()),
    }
}

/// Why the link closed, from tungstenite's error.
fn ws_close(error: tungstenite::Error) -> WsClose {
    match error {
        tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed => WsClose::Normal,
        // An answer other than the upgrade: the server said no.
        tungstenite::Error::Http(_) => WsClose::Refused,
        tungstenite::Error::Io(error) => io_close(&error),
        error => WsClose::Error(error.to_string()),
    }
}

#[cfg(test)]
mod tests;
