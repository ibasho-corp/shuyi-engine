//! The web's client: the browser's own WebSocket, through the `shuyi_net`
//! plugin (`crate::web_socket`, `crates/cli/web/net.js`).
//!
//! Nothing runs between two frames but the browser: [`Link::poll`] reads
//! the socket's state, what came, and how it closed, once a frame. Sends
//! made before the link opens wait here, and go when a poll sees it open.
//! The outbound cap counts those and what the browser holds and hasn't
//! handed to the network yet (`bufferedAmount`). The connect timeout is
//! read on the page's clock at each poll.
//!
//! [`Link`] is written over [`Socket`], so the tests drive it with a socket
//! of their own on every target; on wasm32, [`Client`] is a [`Link`] over
//! the browser's.

use std::collections::VecDeque;
use std::time::Duration;

use super::{WsClose, WsError, WsEvent};
use crate::web_socket::{Closed, Message};

/// Where a [`Socket`] is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Status {
    /// Dialling.
    Connecting,
    /// Open.
    Open,
    /// Closed or closing, before the browser says how.
    Closing,
    /// Closed, and how.
    Closed(Closed),
}

/// What a [`Link`] needs of a socket: the browser's, or a test's.
pub(super) trait Socket {
    /// Where it is.
    fn status(&self) -> Status;
    /// Sends `bytes` as one binary message: whether it was taken.
    fn send(&self, bytes: &[u8]) -> bool;
    /// The bytes sent and not yet handed to the network.
    fn buffered(&self) -> usize;
    /// The next message received, if one waits.
    fn next(&self) -> Option<Message>;
    /// Closes it: what was sent goes first, then the close.
    fn close(&self);
}

/// A [`super::WsClient`]'s link over a [`Socket`], polled on a clock in
/// seconds.
#[derive(Debug)]
pub(super) struct Link<S> {
    /// The socket, until the link is gone.
    socket: Option<S>,
    /// When the connect times out, on the clock.
    deadline: f64,
    /// [`super::WsOptions::outbound_cap`].
    cap: usize,
    /// Sends made before the link opened, oldest first.
    waiting: VecDeque<Vec<u8>>,
    /// Their bytes.
    waiting_bytes: usize,
    /// [`WsEvent::Open`] was handed out.
    opened: bool,
    /// Events for the next poll that the socket won't say: the close of
    /// [`Link::close`].
    pending: Vec<WsEvent>,
}

impl<S: Socket> Link<S> {
    /// A link over `socket`, just dialled at `now` on the clock, with
    /// [`super::WsOptions`]'s connect timeout and outbound cap.
    pub(super) fn new(socket: S, connect_timeout: Duration, cap: usize, now: f64) -> Self {
        Self {
            socket: Some(socket),
            deadline: now + connect_timeout.as_secs_f64(),
            cap,
            waiting: VecDeque::new(),
            waiting_bytes: 0,
            opened: false,
            pending: Vec::new(),
        }
    }

    /// As [`super::WsClient::send`].
    pub(super) fn send(&mut self, bytes: &[u8]) -> Result<(), WsError> {
        let Some(socket) = &self.socket else {
            return Err(WsError::Closed);
        };
        if bytes.len() > self.cap {
            return Err(WsError::TooLarge {
                len: bytes.len(),
                max: self.cap,
            });
        }
        let used = self.waiting_bytes.saturating_add(socket.buffered());
        let room = self.cap.saturating_sub(used);
        if bytes.len() > room {
            return Err(WsError::Full {
                len: bytes.len(),
                room,
            });
        }
        if !self.opened {
            self.waiting.push_back(bytes.to_vec());
            self.waiting_bytes += bytes.len();
            return Ok(());
        }
        if socket.send(bytes) {
            Ok(())
        } else {
            // Closed since the last poll, which says how.
            Err(WsError::Closed)
        }
    }

    /// As [`super::WsClient::poll`], at `now` on the clock.
    pub(super) fn poll(&mut self, now: f64) -> Vec<WsEvent> {
        let mut events = core::mem::take(&mut self.pending);
        let Some(socket) = &self.socket else {
            return events;
        };
        match socket.status() {
            Status::Connecting => {
                if now >= self.deadline {
                    socket.close();
                    self.end(&mut events, WsClose::TimedOut);
                }
            }
            Status::Open => {
                self.open(&mut events);
                self.receive(&mut events);
            }
            // Closing before a poll saw it open: whether it ever opened
            // shows only once it has closed, so what came waits for the
            // `Closed` branch, which hands out `Open` first.
            Status::Closing if !self.opened => {}
            Status::Closing => self.receive(&mut events),
            Status::Closed(closed) => {
                // Opened and closed between two polls: it was open all the
                // same, and what came then is read.
                if matches!(closed, Closed::Opened { .. }) {
                    self.open(&mut events);
                }
                self.receive(&mut events);
                self.end(&mut events, close_of(closed));
            }
        }
        events
    }

    /// As [`super::WsClient::close`]: what was sent goes first, then the
    /// close; the next poll says [`WsClose::Normal`]. What came and wasn't
    /// polled yet is dropped, as are sends waiting for the link to open.
    pub(super) fn close(&mut self) {
        if let Some(socket) = self.socket.take() {
            socket.close();
            self.waiting.clear();
            self.waiting_bytes = 0;
            self.pending.push(WsEvent::Closed(WsClose::Normal));
        }
    }

    /// Hands out [`WsEvent::Open`] the first time, and sends what waited
    /// for it.
    fn open(&mut self, events: &mut Vec<WsEvent>) {
        if self.opened {
            return;
        }
        self.opened = true;
        events.push(WsEvent::Open);
        let Some(socket) = &self.socket else {
            return;
        };
        while let Some(bytes) = self.waiting.pop_front() {
            self.waiting_bytes -= bytes.len();
            // A send the socket refuses now means it is closing: the next
            // poll says how, and the rest are dropped with it.
            if !socket.send(&bytes) {
                self.waiting.clear();
                self.waiting_bytes = 0;
            }
        }
    }

    /// Hands out what came, oldest first.
    fn receive(&self, events: &mut Vec<WsEvent>) {
        let Some(socket) = &self.socket else {
            return;
        };
        while let Some(message) = socket.next() {
            events.push(WsEvent::Binary(message.into_bytes()));
        }
    }

    /// Ends the link: the socket is let go, and `close` is the last event.
    fn end(&mut self, events: &mut Vec<WsEvent>, close: WsClose) {
        self.socket = None;
        self.waiting.clear();
        self.waiting_bytes = 0;
        events.push(WsEvent::Closed(close));
    }
}

/// Why the link is gone, from how the browser says the socket closed.
fn close_of(closed: Closed) -> WsClose {
    match closed {
        // The browser keeps why from the page: a refused connect, a failed
        // lookup, TLS or upgrade all read the same.
        Closed::NeverOpened => WsClose::Refused,
        // 1000 normal, 1001 going away, 1005 closed with no code.
        Closed::Opened {
            code: 1000 | 1001 | 1005,
            ..
        } => WsClose::Normal,
        Closed::Opened { code, reason } if reason.is_empty() => {
            WsClose::Error(format!("the link closed with code {code}"))
        }
        Closed::Opened { code, reason } => {
            WsClose::Error(format!("the link closed with code {code}: {reason}"))
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) use self::browser::Client;

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::{Link, Socket, Status};
    use crate::net::{ConnectError, WsError, WsEvent, WsOptions, check_url};
    use crate::web_socket::{Message, State, WebSocket};
    use std::time::Duration;

    impl Socket for WebSocket {
        fn status(&self) -> Status {
            match self.state() {
                State::Connecting => Status::Connecting,
                State::Open => Status::Open,
                State::Closed => self.closed().map_or(Status::Closing, Status::Closed),
            }
        }

        fn send(&self, bytes: &[u8]) -> bool {
            self.send_bytes(bytes)
        }

        fn buffered(&self) -> usize {
            WebSocket::buffered(self)
        }

        fn next(&self) -> Option<Message> {
            WebSocket::next(self)
        }

        fn close(&self) {
            WebSocket::close(self);
        }
    }

    /// The loop's clock, in seconds.
    fn now() -> f64 {
        crate::pacing::seconds()
    }

    /// The web's client: a [`Link`] over the browser's WebSocket.
    #[derive(Debug)]
    pub(in crate::net) struct Client(Link<WebSocket>);

    impl Client {
        pub(in crate::net) fn connect(url: &str, options: WsOptions) -> Result<Self, ConnectError> {
            check_url(url).map_err(ConnectError::InvalidUrl)?;
            let socket = WebSocket::open(url)
                .ok_or_else(|| ConnectError::InvalidUrl(format!("the browser refused {url}")))?;
            // A browser trusts its own roots: the test roots mean nothing,
            // and a page's WebSocket can't send a ping, nor tell a silent
            // server by its pong.
            let WsOptions {
                connect_timeout,
                outbound_cap,
                test_roots: _ignored,
                ping_every: _cannot,
                silent_timeout: _untold,
            } = options;
            Ok(Self(Link::new(
                socket,
                connect_timeout,
                outbound_cap,
                now(),
            )))
        }

        pub(in crate::net) fn send(&mut self, bytes: &[u8]) -> Result<(), WsError> {
            self.0.send(bytes)
        }

        pub(in crate::net) fn poll(&mut self) -> Vec<WsEvent> {
            self.0.poll(now())
        }

        pub(in crate::net) fn close(&mut self) {
            self.0.close();
        }

        /// None: a page's WebSocket can't ping.
        #[expect(clippy::unused_self, reason = "the same calls as the desktop's client")]
        pub(in crate::net) fn round_trip(&self) -> Option<Duration> {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A socket the test sets: its status, what came, what the browser
    /// holds, and what was sent and closed.
    #[derive(Debug, Default)]
    struct Fake {
        status: RefCell<Option<Status>>,
        inbox: RefCell<VecDeque<Message>>,
        buffered: RefCell<usize>,
        sent: RefCell<Vec<Vec<u8>>>,
        closes: RefCell<u32>,
    }

    impl Fake {
        fn set(&self, status: Status) {
            *self.status.borrow_mut() = Some(status);
        }

        fn deliver(&self, message: Message) {
            self.inbox.borrow_mut().push_back(message);
        }
    }

    impl Socket for &Fake {
        fn status(&self) -> Status {
            self.status.borrow().clone().unwrap_or(Status::Connecting)
        }

        fn send(&self, bytes: &[u8]) -> bool {
            if self.status() != Status::Open {
                return false;
            }
            self.sent.borrow_mut().push(bytes.to_vec());
            *self.buffered.borrow_mut() += bytes.len();
            true
        }

        fn buffered(&self) -> usize {
            *self.buffered.borrow()
        }

        fn next(&self) -> Option<Message> {
            self.inbox.borrow_mut().pop_front()
        }

        fn close(&self) {
            *self.closes.borrow_mut() += 1;
        }
    }

    /// A link over `fake` dialled at `now`, with a connect timeout of 5
    /// seconds and an outbound cap of 100 bytes.
    fn link(fake: &Fake, now: f64) -> Link<&Fake> {
        Link::new(fake, Duration::from_secs(5), 100, now)
    }

    #[test]
    fn text_and_binary_messages_come_in_order_as_bytes() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        fake.set(Status::Open);
        fake.deliver(Message::Binary(vec![1, 2]));
        fake.deliver(Message::Text("hé".to_owned()));
        fake.deliver(Message::Binary(Vec::new()));
        assert_eq!(
            link.poll(0.1),
            [
                WsEvent::Open,
                WsEvent::Binary(vec![1, 2]),
                WsEvent::Binary("hé".as_bytes().to_vec()),
                WsEvent::Binary(Vec::new()),
            ]
        );
        assert_eq!(link.poll(0.2), []);
    }

    #[test]
    fn sends_before_the_open_wait_and_go_in_order_when_it_opens() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        assert_eq!(link.send(b"one"), Ok(()));
        assert_eq!(link.send(b"two"), Ok(()));
        assert_eq!(link.poll(0.1), []);
        assert!(fake.sent.borrow().is_empty());
        fake.set(Status::Open);
        assert_eq!(link.poll(0.2), [WsEvent::Open]);
        assert_eq!(*fake.sent.borrow(), [b"one".to_vec(), b"two".to_vec()]);
        assert_eq!(link.send(b"three"), Ok(()));
        assert_eq!(fake.sent.borrow().len(), 3);
    }

    #[test]
    fn the_outbound_cap_counts_waiting_sends_and_the_browser_s_buffer() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        assert_eq!(
            link.send(&[0; 101]),
            Err(WsError::TooLarge { len: 101, max: 100 })
        );
        assert_eq!(link.send(&[0; 60]), Ok(()));
        assert_eq!(
            link.send(&[0; 41]),
            Err(WsError::Full { len: 41, room: 40 })
        );
        assert_eq!(link.send(&[0; 40]), Ok(()));
        // Open: the 100 bytes move to the browser's buffer, still counted.
        fake.set(Status::Open);
        assert_eq!(link.poll(0.1), [WsEvent::Open]);
        assert_eq!(link.send(&[0; 1]), Err(WsError::Full { len: 1, room: 0 }));
        // The network takes them: room again.
        *fake.buffered.borrow_mut() = 30;
        assert_eq!(link.send(&[0; 70]), Ok(()));
    }

    #[test]
    fn a_connect_that_doesn_t_open_by_its_timeout_closes_timed_out() {
        let fake = Fake::default();
        let mut link = link(&fake, 10.0);
        assert_eq!(link.send(b"waits"), Ok(()));
        assert_eq!(link.poll(14.9), []);
        assert_eq!(link.poll(15.0), [WsEvent::Closed(WsClose::TimedOut)]);
        assert_eq!(*fake.closes.borrow(), 1);
        assert_eq!(link.poll(16.0), []);
        assert_eq!(link.send(b"late"), Err(WsError::Closed));
    }

    #[test]
    fn a_socket_that_closes_before_it_opens_was_refused() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        fake.set(Status::Closing);
        assert_eq!(link.poll(0.1), []);
        fake.set(Status::Closed(Closed::NeverOpened));
        assert_eq!(link.poll(0.2), [WsEvent::Closed(WsClose::Refused)]);
        assert_eq!(
            link.poll(9.0),
            [],
            "nothing after the close, not even a timeout"
        );
    }

    #[test]
    fn a_close_after_the_open_says_its_code_and_reason() {
        let cases = [
            (1000, "", WsClose::Normal),
            (1001, "going away", WsClose::Normal),
            (1005, "", WsClose::Normal),
            (
                1006,
                "",
                WsClose::Error("the link closed with code 1006".to_owned()),
            ),
            (
                1009,
                "over 67108864 bytes of messages waiting",
                WsClose::Error(
                    "the link closed with code 1009: over 67108864 bytes of messages waiting"
                        .to_owned(),
                ),
            ),
            (
                4000,
                "room full",
                WsClose::Error("the link closed with code 4000: room full".to_owned()),
            ),
        ];
        for (code, reason, close) in cases {
            let fake = Fake::default();
            let mut link = link(&fake, 0.0);
            fake.set(Status::Open);
            assert_eq!(link.poll(0.1), [WsEvent::Open]);
            fake.deliver(Message::Binary(vec![7]));
            fake.set(Status::Closed(Closed::Opened {
                code,
                reason: reason.to_owned(),
            }));
            assert_eq!(
                link.poll(0.2),
                [WsEvent::Binary(vec![7]), WsEvent::Closed(close)],
                "code {code}"
            );
        }
    }

    #[test]
    fn a_link_that_opened_and_closed_between_two_polls_still_opened() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        fake.deliver(Message::Text("last".to_owned()));
        fake.set(Status::Closed(Closed::Opened {
            code: 1000,
            reason: String::new(),
        }));
        assert_eq!(
            link.poll(0.1),
            [
                WsEvent::Open,
                WsEvent::Binary(b"last".to_vec()),
                WsEvent::Closed(WsClose::Normal),
            ]
        );
    }

    #[test]
    fn a_link_closing_before_a_poll_saw_it_open_hands_out_open_first() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        fake.deliver(Message::Binary(vec![1]));
        fake.set(Status::Closing);
        assert_eq!(link.poll(0.1), [], "no message before its open");
        fake.set(Status::Closed(Closed::Opened {
            code: 1000,
            reason: String::new(),
        }));
        assert_eq!(
            link.poll(0.2),
            [
                WsEvent::Open,
                WsEvent::Binary(vec![1]),
                WsEvent::Closed(WsClose::Normal),
            ]
        );
    }

    #[test]
    fn what_comes_while_closing_is_read_before_the_close() {
        let fake = Fake::default();
        let mut link = link(&fake, 0.0);
        fake.set(Status::Open);
        assert_eq!(link.poll(0.1), [WsEvent::Open]);
        fake.set(Status::Closing);
        fake.deliver(Message::Binary(vec![1]));
        assert_eq!(link.poll(0.2), [WsEvent::Binary(vec![1])]);
        // Past the connect timeout: an open link doesn't time out.
        assert_eq!(link.poll(60.0), []);
    }

    #[test]
    fn close_ends_the_link_at_the_next_poll() {
        for open in [false, true] {
            let fake = Fake::default();
            let mut link = link(&fake, 0.0);
            if open {
                fake.set(Status::Open);
                assert_eq!(link.poll(0.1), [WsEvent::Open]);
            }
            assert_eq!(link.send(b"x"), Ok(()));
            link.close();
            link.close();
            assert_eq!(*fake.closes.borrow(), 1);
            assert_eq!(link.send(b"y"), Err(WsError::Closed));
            assert_eq!(link.poll(0.2), [WsEvent::Closed(WsClose::Normal)]);
            assert_eq!(link.poll(0.3), []);
            let sent = fake.sent.borrow().len();
            assert_eq!(sent, usize::from(open), "a send before the open is dropped");
        }
    }
}
