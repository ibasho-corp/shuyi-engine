//! A server on its own thread, and the clients the tests play it with.

use std::net::SocketAddr;
use std::sync::{Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use shuyi_core::tick::{ActionId, SeatInput};
use shuyi_core::{Made, SimRng};
use shuyi_net::room::testing::{Dots, DotsSim};
use shuyi_net::room::wire::{ClientMsg, Frame};
use shuyi_net::room::{RoomGame, RoundEnd};
use shuyi_server::{Handle, Server, ServerConfig, ServerError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpSocket, TcpStream};
use tokio::time::{Instant, timeout};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::{HeaderName, HeaderValue};
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{WebSocketStream, client_async};

/// A client's link to the server.
pub type Ws = WebSocketStream<TcpStream>;

/// The longest any test waits for one thing.
pub const PATIENCE: Duration = Duration::from_secs(10);

/// A server serving on a thread of its own, stopped when dropped.
pub struct Running {
    pub addr: SocketAddr,
    handle: Handle,
    thread: Option<JoinHandle<Result<(), ServerError>>>,
}

/// Every line logged in this program at `info` and above, whatever crate
/// logged it: the servers find a logger set, and keep it.
static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Capture;

impl log::Log for Capture {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            let line = format!("{} {}", record.target(), record.args());
            LINES
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(line);
        }
    }

    fn flush(&self) {}
}

static CAPTURE: Capture = Capture;

/// The lines logged so far.
pub fn logged() -> Vec<String> {
    LINES.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

impl Running {
    /// Serves `game` as `config` says, on a free port of 127.0.0.1.
    pub fn start<G: RoomGame + Clone + Send + 'static>(config: ServerConfig, game: G) -> Self {
        if log::set_logger(&CAPTURE).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
        let config = config.with_listen(
            "127.0.0.1:0"
                .parse()
                .unwrap_or_else(|e| panic!("an address: {e:?}")),
        );
        let server = Server::bind(config, game).unwrap_or_else(|e| panic!("binds: {e:?}"));
        let addr = server.local_addr();
        let handle = server.handle();
        let thread = std::thread::spawn(move || server.run());
        Self {
            addr,
            handle,
            thread: Some(thread),
        }
    }

    /// Stops it and waits for `run` to return, which it does within the
    /// 2 seconds a stop gives the links, and a step; it panics past
    /// [`STOP_LIMIT`].
    pub fn stop(mut self) -> Result<(), ServerError> {
        self.handle.shutdown();
        let thread = self.thread.take().unwrap_or_else(|| panic!("running"));
        finish(thread).unwrap_or_else(|| panic!("the server didn't stop in {STOP_LIMIT:?}"))
    }
}

/// The longest a stop may take: the 2 seconds it gives the links, and more.
pub const STOP_LIMIT: Duration = Duration::from_secs(4);

/// What `thread` returned, once it has ended within [`STOP_LIMIT`].
fn finish(thread: JoinHandle<Result<(), ServerError>>) -> Option<Result<(), ServerError>> {
    let deadline = std::time::Instant::now() + STOP_LIMIT;
    while !thread.is_finished() {
        if std::time::Instant::now() > deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Some(
        thread
            .join()
            .unwrap_or_else(|e| panic!("the server's thread ends: {e:?}")),
    )
}

impl Drop for Running {
    fn drop(&mut self) {
        self.handle.shutdown();
        // A server that doesn't stop is left running: the test has failed
        // already, or fails on its own.
        if let Some(thread) = self.thread.take() {
            let _ = finish(thread);
        }
    }
}

/// A WebSocket to the server's `/play`, with `headers` added to its
/// request.
pub async fn connect_with(addr: SocketAddr, headers: &[(&str, &str)]) -> Result<Ws, Error> {
    let mut request = format!("ws://{addr}/play").into_client_request()?;
    for (name, value) in headers {
        let name = HeaderName::from_bytes(name.as_bytes())
            .unwrap_or_else(|e| panic!("a header's name: {e:?}"));
        let value =
            HeaderValue::from_str(value).unwrap_or_else(|e| panic!("a header's value: {e:?}"));
        request.headers_mut().append(name, value);
    }
    let stream = TcpStream::connect(addr).await?;
    let (ws, _) = timeout(PATIENCE, client_async(request, stream))
        .await
        .unwrap_or_else(|e| panic!("a handshake in time: {e:?}"))?;
    Ok(ws)
}

/// A WebSocket to the server's `/play`.
pub async fn connect(addr: SocketAddr) -> Result<Ws, Error> {
    connect_with(addr, &[]).await
}

/// A WebSocket whose socket reads at most a few kilobytes ahead.
pub async fn connect_small(addr: SocketAddr) -> Ws {
    let socket = TcpSocket::new_v4().unwrap_or_else(|e| panic!("a socket: {e:?}"));
    socket
        .set_recv_buffer_size(4096)
        .unwrap_or_else(|e| panic!("a small buffer: {e:?}"));
    let stream = socket
        .connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connects: {e:?}"));
    let request = format!("ws://{addr}/play")
        .into_client_request()
        .unwrap_or_else(|e| panic!("a request: {e:?}"));
    let (ws, _) = client_async(request, stream)
        .await
        .unwrap_or_else(|e| panic!("a handshake: {e:?}"));
    ws
}

/// Sends `msg`'s bytes.
pub async fn say(ws: &mut Ws, msg: &ClientMsg) {
    ws.send(Message::Binary(msg.encode().into()))
        .await
        .unwrap_or_else(|e| panic!("sent: {e:?}"));
}

/// The next frame of game `G` within [`PATIENCE`], pings aside, or
/// `None` when the link ended.
pub async fn next_frame<G: RoomGame>(ws: &mut Ws) -> Option<Frame> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        match tokio::time::timeout_at(deadline, ws.next())
            .await
            .unwrap_or_else(|e| panic!("a frame in time: {e:?}"))
        {
            Some(Ok(Message::Binary(bytes))) => {
                return Some(
                    Frame::decode::<G>(&bytes).unwrap_or_else(|e| panic!("a frame: {e:?}")),
                );
            }
            Some(Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_))) => {}
            Some(Ok(Message::Text(_))) => panic!("the server sent text"),
            Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
        }
    }
}

/// Whether the link ends within [`PATIENCE`], whatever comes before.
pub async fn ends(ws: &mut Ws) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        match timeout(PATIENCE, ws.next()).await {
            Ok(Some(Ok(Message::Close(_)) | Err(_)) | None) => return true,
            Ok(Some(Ok(_))) => {}
            Err(_) => return false,
        }
    }
    false
}

/// Greets the server as a client of `game`'s build and asks to play;
/// returns the seat of its catch-up, if seated.
pub async fn play<G: RoomGame>(ws: &mut Ws, made: Made) -> Option<usize> {
    say(ws, &ClientMsg::hello(made)).await;
    assert_eq!(next_frame::<G>(ws).await, Some(Frame::Welcome));
    say(ws, &ClientMsg::Play).await;
    loop {
        match next_frame::<G>(ws)
            .await
            .unwrap_or_else(|| panic!("the catch-up"))
        {
            Frame::Joined { place, .. } => return place.seat(),
            Frame::Refused { why } => panic!("refused: {why:?}"),
            _ => {}
        }
    }
}

/// A `GET` of `path`: the answer's status and body; status 0 when the
/// server closed the socket without one.
pub async fn get(addr: SocketAddr, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connects: {e:?}"));
    let request = format!("GET {path} HTTP/1.1\r\nHost: test\r\n\r\n");
    // A socket turned away may be closed before the request is written.
    let _ = stream.write_all(request.as_bytes()).await;
    let mut text = String::new();
    let _ = timeout(PATIENCE, stream.read_to_string(&mut text))
        .await
        .unwrap_or_else(|e| panic!("an answer in time: {e:?}"));
    let status = text
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);
    (status, body.to_owned())
}

/// The status a socket is answered with when it sends nothing: one turned
/// away at once, past a cap; 0 for none.
pub async fn refusal(addr: SocketAddr) -> u16 {
    let mut stream = TcpStream::connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connects: {e:?}"));
    let mut text = String::new();
    let _ = timeout(PATIENCE, stream.read_to_string(&mut text))
        .await
        .unwrap_or_else(|e| panic!("closed in time: {e:?}"));
    text.split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0)
}

/// `/stats`, parsed.
pub async fn stats(addr: SocketAddr) -> serde_json::Value {
    let (status, body) = get(addr, "/stats").await;
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap_or_else(|e| panic!("JSON: {e:?}"))
}

/// Waits until `/stats`' `pointer` reads `want`.
pub async fn stats_reach(addr: SocketAddr, pointer: &str, want: u64) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let got = stats(addr)
            .await
            .pointer(pointer)
            .and_then(serde_json::Value::as_u64);
        if got == Some(want) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{pointer} is {got:?}, not {want}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// `Dots`' build stamp.
pub fn dots() -> Made {
    Dots.made()
}

/// A test game whose steps are big and many: `Dots`' rules at 100 steps a
/// second, its bots holding 255 actions each, so each step's frame is
/// about 3 KB. Its bots never go out, and its rounds end at 100 steps.
#[derive(Debug, Clone, Copy)]
pub struct Loud;

impl RoomGame for Loud {
    type Sim = DotsSim;

    const SEATS: usize = Dots::SEATS;
    const STEPS_PER_SECOND: u32 = 100;
    const MAX_ROUND_STEPS: u32 = 100;
    const PAUSE_STEPS: u32 = 1;
    /// Every id its bots hold, so the room keeps them all.
    const ACTIONS: u16 = 255;

    fn made(&self) -> Made {
        Made::new("loud", shuyi_core::ContentHash(1))
    }

    fn new_round(&self, seed: u64, round: u32) -> DotsSim {
        Dots.new_round(seed, round)
    }

    fn round_winner(sim: &DotsSim) -> RoundEnd {
        Dots::round_winner(sim)
    }

    fn seat_alive(sim: &DotsSim, seat: usize) -> bool {
        Dots::seat_alive(sim, seat)
    }

    fn bot_input(_sim: &DotsSim, _seat: usize, _rng: &mut SimRng) -> SeatInput {
        SeatInput::new(Vec::new(), (0..255).map(ActionId).collect(), Vec::new())
    }
}
