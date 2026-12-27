//! One socket's task: its head read and routed, then, for a player, its
//! WebSocket joined to the director's task by two channels.

use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use shuyi_net::{DisconnectReason, PeerId};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, interval_at, timeout};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::protocol::Role;
use tokio_tungstenite::tungstenite::protocol::frame::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{Bytes, Error, Message};

use crate::http::{self, Route};
use crate::hub::{self, Inbound, Out};
use crate::limits::{Refused, Slot};
use crate::serve::Shared;

/// The time a head has to arrive whole, and an answer to be written.
const HEAD_TIME: Duration = Duration::from_secs(5);

/// Between two pings to a player.
const PING_EVERY: Duration = Duration::from_secs(5);

/// A player heard from neither by a message nor by a pong for this long
/// is let go.
const SILENT: Duration = Duration::from_secs(15);

/// The time a closing link has to write its close.
const CLOSE_TIME: Duration = Duration::from_secs(2);

/// The answer to a socket turned away before its head is read.
const FULL: &[u8] =
    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const PER_ADDRESS: &[u8] =
    b"HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

/// Serves one accepted socket from `peer`, to its end.
pub(crate) async fn serve(stream: TcpStream, peer: IpAddr, shared: Arc<Shared>) {
    let peer = peer.to_canonical();
    let proxy = shared.config.behind_proxy();
    let trusted = proxy.is_some_and(|proxy| proxy.trusts(peer));
    // The proxy's own sockets are counted by the address their head names.
    let slot = match shared.admission.admit((!trusted).then_some(peer)) {
        Ok(slot) => slot,
        Err(why) => {
            // Turned away before anything is read: nothing waits for it.
            let answer = if why == Refused::Full {
                FULL
            } else {
                PER_ADDRESS
            };
            let _ = stream.try_write(answer);
            return;
        }
    };
    let _ = stream.set_nodelay(true);
    route(stream, peer, trusted, slot, &shared).await;
}

/// Reads the head of `stream` within [`HEAD_TIME`] and answers it within
/// as long again; a player's link then runs in a task of its own.
async fn route(
    mut stream: TcpStream,
    peer: IpAddr,
    trusted: bool,
    mut slot: Slot,
    shared: &Arc<Shared>,
) {
    let (head, rest) = match timeout(HEAD_TIME, http::read_head(&mut stream)).await {
        Ok(Ok(read)) => read,
        Ok(Err(status)) => return answer(stream, &http::text(status, "")).await,
        Err(_) => return,
    };
    let reply = match http::route(&head) {
        Route::Health => shared.health(),
        Route::Stats => shared.stats(),
        Route::NotFound => http::text("404 Not Found", "not found"),
        Route::NoUpgrade => http::text(http::BAD_REQUEST, "a WebSocket upgrade"),
        Route::Play { key } => {
            if shared.stopping() {
                http::text("503 Service Unavailable", "shutting-down")
            } else if !admits_link(&mut slot, peer, trusted, &head, shared) {
                http::text("429 Too Many Requests", "")
            } else {
                if timeout(HEAD_TIME, stream.write_all(&http::switching(&key)))
                    .await
                    .is_ok_and(|written| written.is_ok())
                {
                    // Counted from its upgrade, before its task first runs,
                    // so a stop waits for it to link and sends it
                    // `Closing` too.
                    let playing = shared.playing();
                    let shared = Arc::clone(shared);
                    tokio::spawn(async move {
                        let ws = WebSocketStream::from_partially_read(
                            stream,
                            rest,
                            Role::Server,
                            Some(shared.ws_config),
                        )
                        .await;
                        link(ws, &shared).await;
                        drop((playing, slot));
                    });
                }
                return;
            }
        }
    };
    answer(stream, &reply).await;
}

/// Whether the player's link that `head` asks for comes in: its address
/// holds fewer than its most sockets and hasn't opened too many links
/// lately. A trusted proxy's socket is counted here, by the address its
/// head names.
fn admits_link(
    slot: &mut Slot,
    peer: IpAddr,
    trusted: bool,
    head: &http::Head,
    shared: &Shared,
) -> bool {
    let addr = if trusted {
        http::counted(peer, head, shared.config.behind_proxy())
    } else {
        peer
    };
    (!trusted || slot.count_as(addr)) && shared.admission.link(addr, std::time::Instant::now())
}

/// Writes `reply` and closes the socket, within [`HEAD_TIME`].
async fn answer(mut stream: TcpStream, reply: &[u8]) {
    let _ = timeout(HEAD_TIME, async {
        if stream.write_all(reply).await.is_ok() {
            let _ = stream.shutdown().await;
        }
    })
    .await;
}

/// Joins a player's WebSocket to the director's task, until either ends it.
async fn link<S: AsyncRead + AsyncWrite + Unpin>(ws: WebSocketStream<S>, shared: &Shared) {
    let peer = PeerId(shared.next_peer.fetch_add(1, Ordering::Relaxed));
    let (out_tx, out) = hub::queue(shared.config.queue_max());
    let (kill_tx, kill) = oneshot::channel();
    let connected = Inbound::Connected {
        peer,
        out: out_tx,
        kill: kill_tx,
    };
    if shared.inbound.send(connected).await.is_err() {
        return;
    }
    let player = Player {
        ws,
        peer,
        out,
        kill,
        inbound: shared.inbound.clone(),
    };
    player.play().await;
}

/// How a player's batch of frames went.
enum Wrote {
    /// Every frame went.
    Sent,
    /// The director's task closed the link, and it is closed.
    Closed,
    /// The link failed.
    Failed(DisconnectReason),
}

/// A player's link, from its task's side.
struct Player<S> {
    ws: WebSocketStream<S>,
    peer: PeerId,
    out: mpsc::Receiver<Out>,
    /// Resolves when the director's task cuts the link.
    kill: oneshot::Receiver<()>,
    inbound: mpsc::Sender<Inbound>,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Player<S> {
    /// Carries messages both ways and pings, until the link ends; tells
    /// the director's task why, unless it ended it.
    async fn play(mut self) {
        let mut ping = interval_at(Instant::now() + PING_EVERY, PING_EVERY);
        let mut heard = Instant::now();
        // The last ping's number and when it went, to time its pong; none
        // once its pong came.
        let mut pinged: Option<(u64, Instant)> = None;
        let mut pings: u64 = 0;
        let reason = loop {
            tokio::select! {
                _ = &mut self.kill => return,
                read = self.ws.next() => match read {
                    Some(Ok(Message::Binary(bytes))) => {
                        heard = Instant::now();
                        let message = Inbound::Message { peer: self.peer, bytes: bytes.to_vec() };
                        tokio::select! {
                            sent = self.inbound.send(message) => if sent.is_err() { return },
                            _ = &mut self.kill => return,
                        }
                    }
                    Some(Ok(Message::Pong(payload))) => {
                        heard = Instant::now();
                        // Each ping is timed once: its pong takes it.
                        if let Some((number, at)) = pinged
                            && *payload == number.to_le_bytes()
                        {
                            pinged = None;
                            let millis = u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX);
                            // A sample the director's task has no room for
                            // now is let go: the next ping times another.
                            let _ = self.inbound.try_send(Inbound::RoundTrip { peer: self.peer, millis });
                        }
                    }
                    Some(Ok(Message::Ping(_))) => heard = Instant::now(),
                    Some(Ok(Message::Text(_))) => {
                        self.bye(CloseCode::Unsupported).await;
                        break DisconnectReason::Error("a text message".to_owned());
                    }
                    Some(Ok(Message::Frame(_))) => {}
                    Some(Ok(Message::Close(_))) => {
                        // Its close's answer waits to be written.
                        let _ = timeout(CLOSE_TIME, self.ws.flush()).await;
                        break DisconnectReason::Closed;
                    }
                    None => break DisconnectReason::Closed,
                    Some(Err(Error::Capacity(_))) => {
                        self.bye(CloseCode::Size).await;
                        break DisconnectReason::Error("a message over the limit".to_owned());
                    }
                    Some(Err(error)) => break failed(&error),
                },
                item = self.out.recv() => match item {
                    Some(item) => match self.write(item).await {
                        Wrote::Sent => {}
                        Wrote::Closed => return,
                        Wrote::Failed(reason) => break reason,
                    },
                    None => return,
                },
                _ = ping.tick() => {
                    if heard.elapsed() >= SILENT {
                        self.bye(CloseCode::Away).await;
                        break DisconnectReason::TimedOut;
                    }
                    pings += 1;
                    let number = pings;
                    pinged = Some((number, Instant::now()));
                    let payload = Bytes::copy_from_slice(&number.to_le_bytes());
                    if let Wrote::Failed(reason) = self.send(Message::Ping(payload)).await {
                        break reason;
                    }
                }
            }
        };
        let _ = self
            .inbound
            .send(Inbound::Gone {
                peer: self.peer,
                reason,
            })
            .await;
    }

    /// Writes `first` and every frame waiting behind it, then flushes them
    /// together; a close among them closes the link after the frames
    /// before it.
    async fn write(&mut self, first: Out) -> Wrote {
        let mut item = Some(first);
        while let Some(next) = item {
            match next {
                Out::Frame(bytes) => {
                    tokio::select! {
                        fed = self.ws.feed(Message::Binary(bytes.into())) => if let Err(error) = fed { return Wrote::Failed(failed(&error)) },
                        _ = &mut self.kill => return Wrote::Closed,
                    }
                }
                Out::Close => {
                    self.bye(CloseCode::Normal).await;
                    return Wrote::Closed;
                }
            }
            item = self.out.try_recv().ok();
        }
        self.flush().await
    }

    /// Sends `message` at once.
    async fn send(&mut self, message: Message) -> Wrote {
        tokio::select! {
            fed = self.ws.feed(message) => if let Err(error) = fed { return Wrote::Failed(failed(&error)) },
            _ = &mut self.kill => return Wrote::Closed,
        }
        self.flush().await
    }

    async fn flush(&mut self) -> Wrote {
        tokio::select! {
            flushed = self.ws.flush() => match flushed {
                Ok(()) => Wrote::Sent,
                Err(error) => Wrote::Failed(failed(&error)),
            },
            _ = &mut self.kill => Wrote::Closed,
        }
    }

    /// Closes the link with `code`, within [`CLOSE_TIME`].
    /// Closes the link with `code`, and waits for the client's own close
    /// within [`CLOSE_TIME`]: dropping the socket before it is read could
    /// reset the link and lose the frames before the close.
    async fn bye(&mut self, code: CloseCode) {
        let frame = CloseFrame {
            code,
            reason: "".into(),
        };
        let _ = timeout(CLOSE_TIME, async {
            if self.ws.close(Some(frame)).await.is_ok() {
                // What comes before its close is dropped.
                while let Some(Ok(_)) = self.ws.next().await {}
            }
        })
        .await;
    }
}

/// A failed link's reason, in the director's terms.
fn failed(error: &Error) -> DisconnectReason {
    match error {
        Error::ConnectionClosed | Error::AlreadyClosed => DisconnectReason::Closed,
        other => DisconnectReason::Error(other.to_string()),
    }
}
