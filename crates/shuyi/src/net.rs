//! `shuyi-net` (feature `net`, ADR-0155): the [`Transport`] a game's online
//! play talks through, and an in-memory network for its tests, all of
//! `shuyi_net` under this path; with `app`, [`connect`] links the game to a
//! server over the backend's WebSocket client.
//!
//! A game calls [`connect`] from a screen, on every target: which socket
//! runs is the backend's choice, never a `cfg!` in the game (ADR-0060).
//! It is the backend's [`WsClient`](shuyi_app::net::WsClient): on a desktop
//! over `tungstenite` on a thread of its own, on the web the browser's own
//! WebSocket. [`page_server`] reads the server a web page's address names
//! (`?server=<url>`).

pub use shuyi_net::*;

#[cfg(all(feature = "app", not(target_os = "wasi")))]
pub use self::ws::{ConnectError, connect};
#[cfg(all(feature = "app", not(target_os = "wasi")))]
pub use shuyi_app::net::page_server;

#[cfg(all(feature = "app", not(target_os = "wasi")))]
mod ws {
    use alloc::boxed::Box;
    use alloc::vec::Vec;

    pub use shuyi_app::net::ConnectError;
    use shuyi_app::net::{WsClient, WsClose, WsError, WsEvent, WsOptions};
    use shuyi_net::{
        Channel, DisconnectReason, NetEvent, NetStats, PeerId, RoundTrip, SendError, Transport,
    };

    /// The one peer of a client's transport: the server.
    const SERVER: PeerId = PeerId(0);

    /// Links this game to the server at `url`, `ws://` or `wss://`, with
    /// the backend's WebSocket client and its defaults (a connect timeout
    /// of 5 seconds), and returns at once.
    ///
    /// The transport has one peer, the server, [`PeerId`]`(0)`:
    /// [`NetEvent::Connected`] comes when the link opens, every message
    /// arrives on [`Channel::Reliable`], and [`NetEvent::Disconnected`]
    /// ends it, with [`DisconnectReason::Refused`] or
    /// [`DisconnectReason::TimedOut`] when the connect failed, and on a
    /// desktop `TimedOut` too when an open link went silent for 10 seconds
    /// with a ping unanswered. A web page can't ping: there a
    /// [`RoomSession`](shuyi_net::room::RoomSession) notices a silent room
    /// itself, and other code counts its own waits. A send on
    /// [`Channel::Unreliable`] goes reliably too, as everything on a
    /// WebSocket does. A send before the link opens waits, and goes once
    /// it does. A send the client's outbound cap (1 MiB) can't take now is
    /// [`SendError::Full`], and one longer than the cap
    /// [`SendError::TooLarge`]. Its [`stats`](Transport::stats) count the
    /// server's traffic by the channel each send named, and on a desktop
    /// its round trip in milliseconds, from a ping every 2 seconds; a web
    /// page can't ping, so there it has none.
    ///
    /// ```no_run
    /// use shuyi::net::{Channel, NetEvent, PeerId, connect};
    ///
    /// let mut server = connect("wss://play.example.com/rooms")?;
    /// for event in server.poll() {
    ///     if let NetEvent::Connected(peer) = event {
    ///         server.send(peer, Channel::Reliable, b"hello")?;
    ///     }
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn connect(url: &str) -> Result<Box<dyn Transport>, ConnectError> {
        let client = WsClient::connect(url, WsOptions::new())?;
        Ok(Box::new(WsTransport {
            client,
            stats: NetStats::new(),
            closed: false,
        }))
    }

    /// [`Transport`] over the backend's [`WsClient`].
    struct WsTransport {
        client: WsClient,
        stats: NetStats,
        /// The link is gone (polled `Disconnected`) or was closed here.
        closed: bool,
    }

    impl Transport for WsTransport {
        fn send(&mut self, peer: PeerId, channel: Channel, bytes: &[u8]) -> Result<(), SendError> {
            if peer != SERVER {
                return Err(SendError::UnknownPeer(peer));
            }
            if self.closed {
                return Err(SendError::Closed(peer));
            }
            match self.client.send(bytes) {
                Ok(()) => {
                    self.stats.record_sent(SERVER, channel, bytes.len());
                    Ok(())
                }
                Err(WsError::Full { len, room }) => Err(SendError::Full { len, room }),
                Err(WsError::TooLarge { len, max }) => Err(SendError::TooLarge { len, max }),
                Err(_) => Err(SendError::Closed(peer)),
            }
        }

        fn poll(&mut self) -> Vec<NetEvent> {
            let mut events = Vec::new();
            for event in self.client.poll() {
                events.push(match event {
                    WsEvent::Open => NetEvent::Connected(SERVER),
                    WsEvent::Binary(bytes) => {
                        self.stats
                            .record_received(SERVER, Channel::Reliable, bytes.len());
                        NetEvent::Message {
                            peer: SERVER,
                            channel: Channel::Reliable,
                            bytes,
                        }
                    }
                    WsEvent::Closed(close) => {
                        self.closed = true;
                        NetEvent::Disconnected {
                            peer: SERVER,
                            reason: reason(close),
                        }
                    }
                    // A kind of event a later backend adds: nothing a
                    // transport carries yet.
                    _ => continue,
                });
            }
            events
        }

        fn disconnect(&mut self, peer: PeerId) {
            if peer == SERVER && !self.closed {
                self.closed = true;
                self.client.close();
            }
        }

        fn stats(&self) -> NetStats {
            let mut stats = self.stats.clone();
            if let Some(trip) = self.client.stats().round_trip() {
                let millis = u64::try_from(trip.as_millis()).unwrap_or(u64::MAX);
                stats.record_round_trip(SERVER, RoundTrip::Millis(millis));
            }
            stats
        }

        /// The client's outbound cap: `connect` opens it with
        /// [`WsOptions::new`]'s.
        fn max_message(&self) -> Option<usize> {
            Some(WsOptions::DEFAULT_OUTBOUND_CAP)
        }
    }

    /// Why the server is gone, as a transport says it.
    fn reason(close: WsClose) -> DisconnectReason {
        match close {
            WsClose::Normal => DisconnectReason::Closed,
            WsClose::Refused => DisconnectReason::Refused,
            WsClose::TimedOut => DisconnectReason::TimedOut,
            WsClose::Error(error) => DisconnectReason::Error(error),
            other => DisconnectReason::Error(other.to_string()),
        }
    }
}
