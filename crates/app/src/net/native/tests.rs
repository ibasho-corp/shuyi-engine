//! `serve` over a scripted connection, with no network: a write that fails
//! before the server's close frame is read, and after it, says the same on
//! every platform.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use tungstenite::WebSocket;
use tungstenite::protocol::Role;

use super::{
    CLOSE_WAIT, Command, INBOUND_CAP, Shared, Socket, Stream, Wire, WsClose, WsEvent, WsOptions,
    serve,
};

/// A server's frames, unmasked.
const CLOSE: &[u8] = &[0x88, 0x02, 0x03, 0xE8];
const PING: &[u8] = &[0x89, 0x00];
const MESSAGE: &[u8] = &[0x82, 0x01, 0x07];

/// What a gone server gives a write.
const GONE: [io::ErrorKind; 3] = [
    io::ErrorKind::BrokenPipe,
    io::ErrorKind::ConnectionReset,
    io::ErrorKind::ConnectionAborted,
];

/// What the next read gives. Past the last step, every read would block.
#[derive(Clone, Copy)]
enum Step {
    /// Would block until this long after the start.
    Wait(Duration),
    Give(&'static [u8]),
    Fail(io::ErrorKind),
}

/// A connection that gives `reads`, takes no byte until `fail_after` and
/// fails every write from then on.
struct Script {
    start: Instant,
    reads: VecDeque<Step>,
    fail: Option<io::ErrorKind>,
    fail_after: Duration,
    /// Writes that failed, for a test to see that its site was reached.
    failures: Arc<AtomicUsize>,
}

impl Read for Script {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.reads.front().copied() {
            Some(Step::Wait(until)) if self.start.elapsed() < until => {
                Err(io::ErrorKind::WouldBlock.into())
            }
            Some(Step::Wait(_)) => {
                self.reads.pop_front();
                Err(io::ErrorKind::WouldBlock.into())
            }
            Some(Step::Give(bytes)) => {
                self.reads.pop_front();
                buf[..bytes.len()].copy_from_slice(bytes);
                Ok(bytes.len())
            }
            Some(Step::Fail(kind)) => {
                self.reads.pop_front();
                Err(kind.into())
            }
            None => Err(io::ErrorKind::WouldBlock.into()),
        }
    }
}

impl Write for Script {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.fail {
            None => Ok(buf.len()),
            Some(_) if self.start.elapsed() < self.fail_after => {
                Err(io::ErrorKind::WouldBlock.into())
            }
            Some(kind) => {
                self.failures.fetch_add(1, Ordering::Relaxed);
                Err(kind.into())
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What writes, and so meets the failure.
#[derive(Clone, Copy, Debug)]
enum Site {
    /// A message past tungstenite's write buffer: the send writes it itself.
    Send,
    /// A small one, which the flush at the top of a turn writes, before
    /// the turn's read.
    Flush,
    Ping,
    /// The answer to the server's close, flushed after it was read.
    Reply,
    /// The game's own close frame.
    Close,
}

const SITES: [Site; 5] = [
    Site::Send,
    Site::Flush,
    Site::Ping,
    Site::Reply,
    Site::Close,
];

struct Case {
    site: Site,
    reads: Vec<Step>,
    fail: Option<io::ErrorKind>,
    fail_after: Duration,
    options: WsOptions,
    /// Bytes of messages the game hasn't polled yet.
    inbound: usize,
}

impl Case {
    fn new(site: Site, fail: Option<io::ErrorKind>, reads: Vec<Step>) -> Self {
        let every = match site {
            Site::Ping => Duration::from_nanos(1),
            _ => Duration::MAX,
        };
        Self {
            site,
            reads,
            fail,
            fail_after: Duration::ZERO,
            options: WsOptions::new().with_ping_every(every),
            inbound: 0,
        }
    }

    /// Serves the link to its end: how it ended, the messages the game got
    /// and the writes that failed.
    fn run(self) -> (WsClose, usize, usize) {
        let failures = Arc::new(AtomicUsize::new(0));
        let script = Script {
            start: Instant::now(),
            reads: self.reads.into(),
            fail: self.fail,
            fail_after: self.fail_after,
            failures: Arc::clone(&failures),
        };
        let socket = WebSocket::from_raw_socket(
            Stream::new(Socket::Plain(Wire::new(script))),
            Role::Client,
            None,
        );
        let shared = Shared::default();
        shared.inbound.store(self.inbound, Ordering::Release);
        let (commands, commands_in) = mpsc::channel();
        match self.site {
            Site::Send => commands.send(Command::Send(vec![1; 256 << 10])),
            Site::Flush => commands.send(Command::Send(vec![1; 8])),
            Site::Close => {
                shared.close_asked.store(true, Ordering::Release);
                commands.send(Command::Close)
            }
            Site::Ping | Site::Reply => Ok(()),
        }
        .unwrap_or_else(|e| panic!("{e}"));
        let (events_out, events) = mpsc::channel();
        let close = serve(socket, &self.options, &shared, &commands_in, &events_out);
        let messages = events
            .try_iter()
            .filter(|event| matches!(event, WsEvent::Binary(_)))
            .count();
        (close, messages, failures.load(Ordering::Relaxed))
    }
}

/// Long enough for the write to fail first: each turn waits at least 1 ms.
const LATER: Step = Step::Wait(Duration::from_millis(100));

#[test]
fn a_write_that_fails_never_hides_the_close_frame() {
    for site in SITES {
        for kind in GONE {
            for ping in [false, true] {
                // The close reply is written after the close frame; every
                // other write fails before the frame is read.
                let mut reads = match site {
                    Site::Reply => vec![],
                    _ => vec![LATER],
                };
                if ping {
                    reads.push(Step::Give(PING));
                }
                reads.extend([Step::Give(MESSAGE), Step::Give(CLOSE)]);
                let (close, messages, failed) = Case::new(site, Some(kind), reads).run();
                let case = format!("{site:?}, {kind:?}, a ping first: {ping}");
                assert_eq!(close, WsClose::Normal, "{case}");
                assert_eq!(messages, 1, "{case}");
                assert!(failed > 0, "{case}: no write failed");
            }
        }
    }
}

#[test]
fn a_read_that_fails_after_the_close_frame_is_the_close() {
    for kind in [
        io::ErrorKind::UnexpectedEof,
        io::ErrorKind::ConnectionAborted,
    ] {
        let reads = vec![Step::Give(CLOSE), Step::Fail(kind)];
        let (close, ..) = Case::new(Site::Reply, None, reads).run();
        assert_eq!(close, WsClose::Normal, "{kind:?}");
    }
}

#[test]
fn a_write_that_fails_with_no_close_frame_is_that_error() {
    let error = |kind: io::ErrorKind| WsClose::Error(io::Error::from(kind).to_string());
    for site in [Site::Send, Site::Flush, Site::Ping] {
        for kind in GONE {
            // Nothing more to read, the stream's end, and another error.
            for end in [
                None,
                Some(Step::Give(&[])),
                Some(Step::Fail(io::ErrorKind::UnexpectedEof)),
            ] {
                let reads = [LATER].into_iter().chain(end).collect();
                let start = Instant::now();
                let (close, _, failed) = Case::new(site, Some(kind), reads).run();
                assert_eq!(close, error(kind), "{site:?}");
                assert!(failed > 0, "{site:?}: no write failed");
                assert!(start.elapsed() < CLOSE_WAIT + Duration::from_secs(5));
            }
        }
    }
    // The game's close of a server already gone is a close all the same.
    for kind in GONE {
        let (close, _, failed) = Case::new(Site::Close, Some(kind), vec![]).run();
        assert_eq!(close, WsClose::Normal, "{kind:?}");
        assert!(failed > 0, "no write failed");
    }
}

#[test]
fn the_close_frame_is_read_from_behind_the_inbound_cap() {
    let reads = vec![Step::Give(MESSAGE), Step::Give(CLOSE)];
    let mut case = Case::new(Site::Send, Some(io::ErrorKind::BrokenPipe), reads);
    case.inbound = INBOUND_CAP;
    let (close, messages, _) = case.run();
    assert_eq!((close, messages), (WsClose::Normal, 1));

    // By one cap more at most.
    let reads = vec![Step::Give(CLOSE)];
    let mut case = Case::new(Site::Send, Some(io::ErrorKind::BrokenPipe), reads);
    case.inbound = 2 * INBOUND_CAP;
    let (close, ..) = case.run();
    assert!(matches!(close, WsClose::Error(_)), "{close:?}");
}

#[test]
fn a_write_that_fails_on_a_silent_link_is_not_a_timeout() {
    // A ping is owed and its write stalls, so the silence counts; the write
    // fails before the timeout, and the close frame comes well after it.
    let case = |reads| {
        let mut case = Case::new(Site::Ping, Some(io::ErrorKind::BrokenPipe), reads);
        case.options = case.options.with_silent_timeout(Duration::from_millis(400));
        case.fail_after = Duration::from_millis(50);
        case.run()
    };
    let (close, _, failed) = case(vec![
        Step::Wait(Duration::from_millis(700)),
        Step::Give(CLOSE),
    ]);
    assert_eq!(close, WsClose::Normal);
    assert!(failed > 0, "no write failed");
    let (close, ..) = case(vec![]);
    assert!(matches!(close, WsClose::Error(_)), "{close:?}");
}
