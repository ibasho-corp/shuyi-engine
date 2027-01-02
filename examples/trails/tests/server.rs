//! Trails' server over a real socket on 127.0.0.1 (2789): `shuyi-server`
//! serving `Trails` on a free port, and a WebSocket client that plays as
//! the online client will (2790), through `RoomClient`. Not on the web or
//! under WASI: no sockets there.
#![cfg(not(target_family = "wasm"))]

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::thread::JoinHandle;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use shuyi::core::prelude::{ContentHash, Made, SeatInput, SimRng, StateHash, TickSim};
use shuyi::net::room::wire::{ClientMsg, Frame, Refusal};
use shuyi::net::room::{Advance, RoomClient, RoomGame};
use shuyi_server::{Handle, Server, ServerConfig, ServerError};
use tokio::net::TcpStream;
use tokio::time::{Instant, interval, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{WebSocketStream, client_async};
use trails::room::Trails;

/// A client's link to the server.
type Ws = WebSocketStream<TcpStream>;

/// The longest the test waits for one frame.
const PATIENCE: Duration = Duration::from_secs(10);

/// The steps the player follows: 20 seconds of the room.
const STEPS: u32 = 300;

/// The room of the game's files.
fn trails() -> Trails {
    Trails::load().unwrap_or_else(|e| panic!("{e}"))
}

/// A server serving `Trails` on its own thread, on a free port of
/// 127.0.0.1, stopped when dropped.
struct Running {
    addr: SocketAddr,
    handle: Handle,
    thread: Option<JoinHandle<Result<(), ServerError>>>,
}

impl Running {
    fn start() -> Self {
        let listen = "127.0.0.1:0".parse().unwrap_or_else(|e| panic!("{e:?}"));
        let config = ServerConfig::new().with_listen(listen);
        let server = Server::bind(config, trails()).unwrap_or_else(|e| panic!("binds: {e:?}"));
        let addr = server.local_addr();
        let handle = server.handle();
        let thread = std::thread::spawn(move || server.run());
        Self {
            addr,
            handle,
            thread: Some(thread),
        }
    }

    /// Stops it, and returns what `run` did.
    fn stop(mut self) -> Result<(), ServerError> {
        self.handle.shutdown();
        let thread = self.thread.take().unwrap_or_else(|| panic!("running"));
        thread
            .join()
            .unwrap_or_else(|e| panic!("the server's thread ends: {e:?}"))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.handle.shutdown();
    }
}

/// A WebSocket to the server's `/play`.
async fn connect(addr: SocketAddr) -> Ws {
    let request = format!("ws://{addr}/play")
        .into_client_request()
        .unwrap_or_else(|e| panic!("a request: {e:?}"));
    let stream = TcpStream::connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connects: {e:?}"));
    let (ws, _) = timeout(PATIENCE, client_async(request, stream))
        .await
        .unwrap_or_else(|e| panic!("a handshake in time: {e:?}"))
        .unwrap_or_else(|e| panic!("a handshake: {e:?}"));
    ws
}

/// Sends `bytes` as one binary message.
async fn send(ws: &mut Ws, bytes: Vec<u8>) {
    ws.send(Message::Binary(bytes.into()))
        .await
        .unwrap_or_else(|e| panic!("sent: {e:?}"));
}

/// The next frame within [`PATIENCE`], pings aside; none when the link
/// ended.
async fn next_frame(ws: &mut Ws) -> Option<Frame> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let read = tokio::time::timeout_at(deadline, ws.next())
            .await
            .unwrap_or_else(|e| panic!("a frame in time: {e:?}"));
        match read {
            Some(Ok(Message::Binary(bytes))) => {
                let frame = Frame::decode::<Trails>(&bytes);
                return Some(frame.unwrap_or_else(|e| panic!("a frame: {e:?}")));
            }
            Some(Ok(Message::Text(_))) => panic!("the server sent text"),
            Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
            Some(Ok(_)) => {}
        }
    }
}

/// What the player saw of its room.
#[derive(Debug, Default)]
struct Seen {
    /// The room's hash at each step that carried one, by round and step.
    hashes: BTreeMap<(u32, u32), u64>,
    /// Step frames received.
    steps: u32,
    /// The room's hashes checked against the client's sim after the same
    /// step.
    checked: u32,
    /// Times the client's sim differed from the room's, or fell behind.
    resyncs: u32,
    /// The seat it rode, if seated.
    seat: Option<usize>,
}

/// Hands the room's frame `bytes` to the client, and notes the step and
/// the hash it carries, in round `round`, which a round's start moves.
fn take(client: &mut RoomClient<Trails>, seen: &mut Seen, round: &mut u32, bytes: &[u8]) {
    client
        .on_frame(bytes)
        .unwrap_or_else(|e| panic!("a frame of the room: {e:?}"));
    match Frame::decode::<Trails>(bytes).unwrap_or_else(|e| panic!("a frame: {e:?}")) {
        Frame::Step { step, hash, .. } => {
            seen.steps += 1;
            if let Some(hash) = hash {
                seen.hashes.insert((*round, step), hash);
            }
        }
        Frame::Joined { round_start, .. } | Frame::RoundStart(round_start) => {
            *round = round_start.round;
        }
        Frame::Refused { why } => panic!("refused: {why:?}"),
        Frame::Closing => panic!("the server closed"),
        _ => {}
    }
}

/// One step of the client's clock: it applies what waits, and the room's
/// hash after the step its sim stands on, if one came, is compared with
/// the sim's. A resync is counted.
fn advance(client: &mut RoomClient<Trails>, seen: &mut Seen) -> Advance {
    let advanced = client.advance();
    match advanced {
        Advance::Resync(_) | Advance::Desynced(_) => seen.resyncs += 1,
        Advance::Closed => panic!("the server closed"),
        _ => {}
    }
    if let Some(sim) = client.sim()
        && let Some(hash) = seen.hashes.get(&(client.round(), sim.steps()))
    {
        let at = (client.round(), sim.steps());
        assert_eq!(Ok(StateHash(*hash)), sim.hash(), "round and step {at:?}");
        seen.checked += 1;
    }
    advanced
}

/// Greets the server, asks to play, and follows the room as the online
/// client will: frames into a `RoomClient`, which advances once a step of
/// the room's clock; the player rides as the game's bot would. Once
/// `steps` step frames came, it applies every step still waiting, so the
/// client has checked each hash it was sent.
async fn follow(ws: &mut Ws, steps: u32) -> Seen {
    let mut client = RoomClient::new(trails());
    let mut seen = Seen::default();
    let mut round = 0;
    let mut rng = SimRng::new(5);
    let mut tick = interval(Duration::from_secs(1) / Trails::STEPS_PER_SECOND);
    let deadline = Instant::now() + Duration::from_secs(60);
    send(ws, ClientMsg::hello(trails().made()).encode()).await;
    assert_eq!(next_frame(ws).await, Some(Frame::Welcome));
    send(ws, ClientMsg::Play.encode()).await;
    while seen.steps < steps {
        assert!(Instant::now() < deadline, "{seen:?}");
        tokio::select! {
            read = ws.next() => {
                let Some(Ok(Message::Binary(bytes))) = read else { continue };
                take(&mut client, &mut seen, &mut round, &bytes);
            }
            _ = tick.tick() => {
                if let Advance::Resync(bytes) | Advance::Desynced(bytes) = advance(&mut client, &mut seen) {
                    send(ws, bytes).await;
                }
                seen.seat = client.my_seat();
                let ride = match (client.sim(), seen.seat) {
                    (Some(sim), Some(seat)) => Trails::bot_input(sim, seat, &mut rng),
                    _ => SeatInput::default(),
                };
                if let Some(bytes) = client.input(&ride).or_else(|| client.alive()) {
                    send(ws, bytes).await;
                }
            }
        }
    }
    // The steps still waiting: each applies, and the client checks its hash.
    while client.steps_behind() > 0 {
        assert!(Instant::now() < deadline, "{seen:?}");
        if advance(&mut client, &mut seen) == Advance::Waiting {
            // The buffer ran dry and one step waits: it flows again at two.
            let read = timeout(PATIENCE, ws.next())
                .await
                .unwrap_or_else(|e| panic!("a frame in time: {e:?}"));
            if let Some(Ok(Message::Binary(bytes))) = read {
                take(&mut client, &mut seen, &mut round, &bytes);
            }
        }
    }
    seen
}

#[tokio::test(flavor = "current_thread")]
async fn a_player_follows_300_steps_and_every_hash_matches() {
    let server = Running::start();
    let mut ws = connect(server.addr).await;
    let seen = follow(&mut ws, STEPS).await;
    assert!(seen.seat.is_some(), "seated: {seen:?}");
    // The client's sim was the room's at every hash it checked: a
    // mismatch would have resynced...
    assert_eq!(seen.resyncs, 0, "{seen:?}");
    // ... and the 300 steps carried one each 15, every one applied before
    // the end, which the test also checked against the client's sim itself
    // whenever it stood on that step.
    assert!(seen.hashes.len() >= 19, "{seen:?}");
    assert!(seen.checked >= 10, "{seen:?}");
    drop(ws);
    server.stop().unwrap_or_else(|e| panic!("stops: {e}"));
}

#[tokio::test(flavor = "current_thread")]
async fn a_client_of_another_build_is_refused() {
    let server = Running::start();
    let mut ws = connect(server.addr).await;
    let made = trails().made();
    let other = Made::new(made.game.clone(), ContentHash(made.content.0 ^ 1));
    send(&mut ws, ClientMsg::hello(other).encode()).await;
    let refused = next_frame(&mut ws).await;
    assert_eq!(
        refused,
        Some(Frame::Refused {
            why: Refusal::OtherBuild { theirs: made }
        })
    );
    // And the link closes.
    assert_eq!(next_frame(&mut ws).await, None);
}

#[test]
fn the_dev_config_is_the_default() {
    let config = ServerConfig::from_ron(include_str!("../server.ron"))
        .unwrap_or_else(|e| panic!("server.ron: {e}"));
    assert_eq!(config, ServerConfig::new());
}

#[test]
fn the_binary_prints_its_build() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trails-server"))
        .arg("--version")
        .output()
        .unwrap_or_else(|e| panic!("runs: {e}"));
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8_lossy(&out.stdout);
    assert_eq!(printed.trim(), format!("trails-server {}", trails().made()));
}
