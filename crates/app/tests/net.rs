//! The WebSocket client (`net::WsClient`, ticket 2617) against servers on
//! 127.0.0.1, run by `tungstenite` on threads of their own: an echo, one
//! that closes, one that refuses, one that never answers, and an echo over
//! TLS with an `rcgen` certificate.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use shuyi_app::net::{ConnectError, WsClient, WsClose, WsError, WsEvent, WsOptions};
use tungstenite::Message;

// A port held that refuses a connection: the CLI's helper (ticket 4237).
#[path = "../../cli/src/test_port.rs"]
mod test_port;
use test_port::Refused;

/// What a test server does with its one connection.
#[derive(Clone, Copy)]
enum Server {
    /// Sends back each binary message, until the client closes.
    Echo,
    /// Closes right after the handshake.
    Close,
    /// Closes right after the handshake and drops, reading nothing: the
    /// client's sends then fail.
    #[cfg(not(windows))]
    Drop,
    /// Sends 12 messages of 512 KiB right after the handshake, 6 MiB.
    Flood,
    /// Reads nothing after the handshake, and keeps the link open.
    Deaf,
}

/// The length of each message of [`Server::Flood`].
const FLOOD_MESSAGE: usize = 512 << 10;

/// Serves one WebSocket over `stream` as `kind` says.
fn serve<S: Read + Write>(stream: S, kind: Server) {
    let Ok(mut socket) = tungstenite::accept(stream) else {
        return;
    };
    match kind {
        Server::Close => {
            // It reads on until the client's close, as a server should.
            let _ = socket.close(None);
            while socket.read().is_ok() {}
            return;
        }
        #[cfg(not(windows))]
        Server::Drop => {
            let _ = socket.close(None);
            return;
        }
        Server::Flood => {
            for i in 0..12 {
                let _ = socket.send(Message::Binary(vec![i; FLOOD_MESSAGE].into()));
            }
        }
        Server::Deaf => {
            thread::sleep(Duration::from_secs(30));
            return;
        }
        Server::Echo => {}
    }
    loop {
        match socket.read() {
            Ok(Message::Binary(bytes)) => {
                if socket.send(Message::Binary(bytes)).is_err() {
                    return;
                }
            }
            Ok(_) => {}
            Err(_) => return,
        }
    }
}

/// A server on 127.0.0.1 for one connection; its address.
fn server(kind: Server) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            serve(stream, kind);
        }
    });
    address
}

/// A certificate for 127.0.0.1 and the TLS settings of a server that
/// shows it; the certificate in DER.
fn tls_server_config() -> (Arc<ServerConfig>, Vec<u8>) {
    let certified = rcgen::generate_simple_self_signed(vec!["127.0.0.1".to_owned()])
        .unwrap_or_else(|e| panic!("{e}"));
    let cert = certified.cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        certified.signing_key.serialize_der(),
    ));
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap_or_else(|e| panic!("{e}"))
        .with_no_client_auth()
        .with_single_cert(vec![cert.clone()], key)
        .unwrap_or_else(|e| panic!("{e}"));
    (Arc::new(config), cert.to_vec())
}

/// An echo over TLS on 127.0.0.1 for one connection; its address and its
/// certificate in DER.
fn tls_echo() -> (SocketAddr, Vec<u8>) {
    let (config, cert) = tls_server_config();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            let Ok(connection) = ServerConnection::new(config) else {
                return;
            };
            serve(StreamOwned::new(connection, stream), Server::Echo);
        }
    });
    (address, cert)
}

/// Polls `client` until `done` holds for what came, or panics past `limit`.
fn poll_until(
    client: &mut WsClient,
    limit: Duration,
    done: impl Fn(&[WsEvent]) -> bool,
) -> Vec<WsEvent> {
    let start = Instant::now();
    let mut events = Vec::new();
    loop {
        events.extend(client.poll());
        if done(&events) {
            return events;
        }
        assert!(
            start.elapsed() < limit,
            "nothing ended within {limit:?}: {events:?}"
        );
        thread::sleep(Duration::from_millis(1));
    }
}

fn closed(events: &[WsEvent]) -> bool {
    matches!(events.last(), Some(WsEvent::Closed(_)))
}

/// The messages `i` of the round trips: each different, some long.
fn message(i: u8) -> Vec<u8> {
    vec![i; 1 + usize::from(i) * 37]
}

#[test]
fn a_hundred_messages_round_trip_in_order() {
    let address = server(Server::Echo);
    let mut client = WsClient::connect(&format!("ws://{address}/echo"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    // Sent before the link opens: they wait, then go in order.
    for i in 0..100 {
        client.send(&message(i)).unwrap_or_else(|e| panic!("{e}"));
    }
    let events = poll_until(&mut client, Duration::from_secs(10), |events| {
        closed(events) || events.len() == 101
    });
    assert_eq!(events[0], WsEvent::Open);
    let expected: Vec<WsEvent> = (0..100).map(|i| WsEvent::Binary(message(i))).collect();
    assert_eq!(events[1..], expected[..]);
    let stats = client.stats();
    let bytes: u64 = (0..100u64).map(|i| i * 37 + 1).sum();
    assert_eq!((stats.messages_out(), stats.bytes_out()), (100, bytes));
    assert_eq!((stats.messages_in(), stats.bytes_in()), (100, bytes));
}

#[test]
fn a_close_from_the_server_is_closed() {
    let address = server(Server::Close);
    let mut client = WsClient::connect(&format!("ws://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    // Sends still waiting when the close comes are dropped, never written
    // after it: that would end the link in an error. A send after the link
    // ended (a test thread paused past the close) is `Closed`, and the
    // events still say how it ended.
    for i in 0..100 {
        if client.send(&message(i)) == Err(WsError::Closed) {
            break;
        }
    }
    let events = poll_until(&mut client, Duration::from_secs(5), closed);
    assert_eq!(events, [WsEvent::Open, WsEvent::Closed(WsClose::Normal)]);
    assert_eq!(client.send(b"late"), Err(WsError::Closed));
}

// Not on Windows, where the reset such a server sends can throw the close
// frame away before it is read.
#[cfg(not(windows))]
#[test]
fn a_close_from_a_server_that_drops_with_sends_waiting_is_closed() {
    let address = server(Server::Drop);
    let mut client = WsClient::connect(&format!("ws://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    for i in 0..100 {
        if client.send(&message(i)) == Err(WsError::Closed) {
            break;
        }
    }
    let events = poll_until(&mut client, Duration::from_secs(5), closed);
    assert_eq!(events, [WsEvent::Open, WsEvent::Closed(WsClose::Normal)]);
}

#[test]
fn a_close_from_the_client_is_closed_and_ends_its_sends() {
    let address = server(Server::Echo);
    let mut client = WsClient::connect(&format!("ws://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    let opened = poll_until(&mut client, Duration::from_secs(5), |events| {
        !events.is_empty()
    });
    assert_eq!(opened, [WsEvent::Open]);
    client.send(b"first").unwrap_or_else(|e| panic!("{e}"));
    client.close();
    assert_eq!(client.send(b"after"), Err(WsError::Closed));
    let events = poll_until(&mut client, Duration::from_secs(5), closed);
    assert_eq!(events.last(), Some(&WsEvent::Closed(WsClose::Normal)));
    assert_eq!(client.poll(), []);
}

#[test]
fn a_port_that_refuses_is_refused_within_the_timeout() {
    // A port held, that nothing listens on (ticket 4237).
    let refused = Refused::new();
    let address = refused.address();
    let options = WsOptions::new();
    let limit = options.connect_timeout() + Duration::from_secs(1);
    let start = Instant::now();
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    let events = poll_until(&mut client, limit, closed);
    assert_eq!(events, [WsEvent::Closed(WsClose::Refused)]);
    assert!(start.elapsed() < limit);
}

#[test]
fn a_close_before_the_link_opens_is_closed_at_once() {
    // A server that never answers the handshake, and a long timeout.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    let options = WsOptions::new().with_connect_timeout(Duration::from_secs(60));
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    client.send(b"never").unwrap_or_else(|e| panic!("{e}"));
    thread::sleep(Duration::from_millis(50));
    client.close();
    assert_eq!(client.poll(), [WsEvent::Closed(WsClose::Normal)]);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(client.poll(), []);
    drop(listener);
}

#[test]
fn a_timeout_past_what_the_clock_holds_still_connects() {
    // `Duration::MAX` overflows an `Instant`: the deadline must not panic
    // the thread, which then never says how the link ended.
    let refused = Refused::new();
    let address = refused.address();
    let options = WsOptions::new().with_connect_timeout(Duration::MAX);
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    let events = poll_until(&mut client, Duration::from_secs(10), closed);
    assert_eq!(events, [WsEvent::Closed(WsClose::Refused)]);
}

#[test]
fn a_server_that_never_answers_times_out_within_the_timeout() {
    // It listens, so the TCP connect succeeds, and never answers the
    // WebSocket's handshake.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    let options = WsOptions::new().with_connect_timeout(Duration::from_secs(1));
    let limit = options.connect_timeout() + Duration::from_secs(1);
    let start = Instant::now();
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    let events = poll_until(&mut client, limit, closed);
    assert_eq!(events, [WsEvent::Closed(WsClose::TimedOut)]);
    assert!(start.elapsed() >= Duration::from_secs(1));
    drop(listener);
}

#[test]
fn wss_works_with_the_test_root() {
    let (address, cert) = tls_echo();
    let options = WsOptions::new().with_test_root(cert);
    let mut client = WsClient::connect(&format!("wss://{address}/echo"), options)
        .unwrap_or_else(|e| panic!("{e}"));
    for i in 0..10 {
        client.send(&message(i)).unwrap_or_else(|e| panic!("{e}"));
    }
    let events = poll_until(&mut client, Duration::from_secs(10), |events| {
        closed(events) || events.len() == 11
    });
    assert_eq!(events[0], WsEvent::Open);
    let expected: Vec<WsEvent> = (0..10).map(|i| WsEvent::Binary(message(i))).collect();
    assert_eq!(events[1..], expected[..]);
}

#[test]
fn wss_is_refused_without_the_test_root() {
    let (address, _cert) = tls_echo();
    let mut client = WsClient::connect(&format!("wss://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    let events = poll_until(&mut client, Duration::from_secs(10), closed);
    let [WsEvent::Closed(WsClose::Error(error))] = &events[..] else {
        panic!("not a TLS error: {events:?}");
    };
    assert!(error.contains("certificate"), "{error}");
}

#[test]
fn sends_past_the_outbound_cap_are_full() {
    // A server that never answers: nothing leaves, so the sends stay queued.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    let options = WsOptions::new().with_outbound_cap(10);
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        client.send(&[0; 11]),
        Err(WsError::TooLarge { len: 11, max: 10 })
    );
    client.send(&[0; 6]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(client.send(&[0; 6]), Err(WsError::Full { len: 6, room: 4 }));
    client.send(&[0; 4]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(client.stats().messages_out(), 2);
    drop(listener);
}

#[test]
fn a_url_that_isnt_a_websockets_is_refused_at_once() {
    for url in ["http://127.0.0.1/", "not a url", "ws://"] {
        let result = WsClient::connect(url, WsOptions::new());
        assert!(
            matches!(result, Err(ConnectError::InvalidUrl(_))),
            "{url}: {result:?}"
        );
    }
}

#[test]
fn dropping_an_open_client_ends_its_thread_at_once() {
    let address = server(Server::Echo);
    let mut client = WsClient::connect(&format!("ws://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    poll_until(&mut client, Duration::from_secs(5), |events| {
        !events.is_empty()
    });
    let start = Instant::now();
    drop(client);
    assert!(start.elapsed() < Duration::from_millis(500));
}

#[test]
fn dropping_a_client_in_its_handshake_does_not_wait() {
    // A server that never answers: the client waits in the handshake.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    let client = WsClient::connect(&format!("ws://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    drop(client);
    assert!(start.elapsed() < Duration::from_millis(500));
    drop(listener);
}

#[test]
fn received_messages_wait_in_tcp_past_the_inbound_cap() {
    let address = server(Server::Flood);
    let mut client = WsClient::connect(&format!("ws://{address}"), WsOptions::new())
        .unwrap_or_else(|e| panic!("{e}"));
    thread::sleep(Duration::from_millis(500));
    let first: usize = client
        .poll()
        .iter()
        .map(|event| match event {
            WsEvent::Binary(bytes) => bytes.len(),
            _ => 0,
        })
        .sum();
    // The thread stopped reading at 4 MiB, the last message read whole.
    assert!(first <= (4 << 20) + FLOOD_MESSAGE, "{first} bytes");
    // The rest arrives once polled.
    poll_until(&mut client, Duration::from_secs(10), |events| {
        events
            .iter()
            .filter(|e| matches!(e, WsEvent::Binary(_)))
            .count()
            * FLOOD_MESSAGE
            + first
            == 12 * FLOOD_MESSAGE
    });
}

#[test]
fn a_close_ends_the_link_behind_a_send_the_server_never_takes() {
    let address = server(Server::Deaf);
    let options = WsOptions::new().with_outbound_cap(64 << 20);
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    poll_until(&mut client, Duration::from_secs(5), |events| {
        !events.is_empty()
    });
    // More than the system's buffers hold: a write stalls.
    let block = vec![0; 1 << 20];
    for _ in 0..48 {
        client.send(&block).unwrap_or_else(|e| panic!("{e}"));
    }
    thread::sleep(Duration::from_millis(200));
    client.close();
    let start = Instant::now();
    let events = poll_until(&mut client, Duration::from_secs(5), closed);
    assert_eq!(events.last(), Some(&WsEvent::Closed(WsClose::Normal)));
    assert!(start.elapsed() < Duration::from_secs(3));
}

#[test]
fn a_ping_times_the_round_trip_once_the_link_is_open() {
    let address = server(Server::Echo);
    let options = WsOptions::new().with_ping_every(Duration::from_millis(10));
    assert_eq!(WsOptions::new().ping_every(), WsOptions::DEFAULT_PING_EVERY);
    let start = Instant::now();
    let mut client = WsClient::connect(&format!("ws://{address}/echo"), options)
        .unwrap_or_else(|e| panic!("{e}"));
    let trip = loop {
        client.poll();
        if let Some(trip) = client.stats().round_trip() {
            break trip;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "no pong");
        thread::sleep(Duration::from_millis(1));
    };
    assert!(trip > Duration::ZERO && trip <= start.elapsed(), "{trip:?}");
    // Pings and pongs are no messages.
    assert_eq!(client.stats().messages_in(), 0);
}

#[test]
fn a_server_that_never_pongs_gives_no_round_trip() {
    // The deaf server reads nothing, so it answers no ping.
    let address = server(Server::Deaf);
    let options = WsOptions::new().with_ping_every(Duration::from_millis(5));
    let mut client = WsClient::connect(&format!("ws://{address}/deaf"), options)
        .unwrap_or_else(|e| panic!("{e}"));
    poll_until(&mut client, Duration::from_secs(10), |events| {
        events.contains(&WsEvent::Open)
    });
    thread::sleep(Duration::from_millis(100));
    client.poll();
    assert_eq!(client.stats().round_trip(), None);
}

/// Opens a link to `address`, then polls until it closes: how, and how long
/// after it opened. `send` runs once it is open.
fn closes_after(
    address: SocketAddr,
    options: WsOptions,
    send: impl FnOnce(&mut WsClient),
) -> (WsClose, Duration) {
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    poll_until(&mut client, Duration::from_secs(5), |events| {
        events.contains(&WsEvent::Open)
    });
    let start = Instant::now();
    send(&mut client);
    let mut events = poll_until(&mut client, Duration::from_secs(5), closed);
    let Some(WsEvent::Closed(close)) = events.pop() else {
        panic!("not closed: {events:?}");
    };
    assert_eq!(client.send(b"late"), Err(WsError::Closed));
    (close, start.elapsed())
}

/// The silent timeout of the tests below.
const SILENT: Duration = Duration::from_millis(200);

#[test]
fn a_deaf_server_times_out_at_its_first_unanswered_ping() {
    let options = WsOptions::new()
        .with_ping_every(Duration::from_millis(5))
        .with_silent_timeout(SILENT);
    assert_eq!(options.silent_timeout(), SILENT);
    let (close, after) = closes_after(server(Server::Deaf), options, |_| {});
    assert_eq!(close, WsClose::TimedOut);
    assert!(after < Duration::from_secs(1), "{after:?}");
}

#[test]
fn a_deaf_server_times_out_behind_a_send_it_never_takes() {
    // No ping goes: the send alone waits.
    let options = WsOptions::new()
        .with_ping_every(Duration::MAX)
        .with_outbound_cap(64 << 20)
        .with_silent_timeout(SILENT);
    let (close, after) = closes_after(server(Server::Deaf), options, |client| {
        // More than the system's buffers hold: a write stalls. Not in one
        // message, which Windows takes whole into an empty buffer.
        let block = vec![0; 1 << 20];
        for _ in 0..48 {
            client.send(&block).unwrap_or_else(|e| panic!("{e}"));
        }
    });
    assert_eq!(close, WsClose::TimedOut);
    assert!(after >= SILENT, "{after:?}");
    assert!(after < Duration::from_secs(1), "{after:?}");
}

#[test]
fn a_link_that_isnt_polled_past_the_inbound_cap_is_not_silent() {
    let address = server(Server::Flood);
    let options = WsOptions::new()
        .with_ping_every(Duration::from_millis(5))
        .with_silent_timeout(SILENT);
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    thread::sleep(5 * SILENT);
    let events = poll_until(&mut client, Duration::from_secs(10), |events| {
        closed(events) || events.len() == 13
    });
    assert_eq!(events[0], WsEvent::Open);
    for (i, event) in (0..12).zip(&events[1..]) {
        assert_eq!(*event, WsEvent::Binary(vec![i; FLOOD_MESSAGE]));
    }
}

#[test]
fn a_live_link_with_nothing_to_say_outlives_its_silent_timeout() {
    // The second's pings are further apart than the timeout: between them
    // nothing is owed, so the wait for one pong starts at its ping.
    let timeout = Duration::from_secs(1);
    let mut clients = [Duration::from_millis(5), Duration::from_millis(1500)].map(|every| {
        let address = server(Server::Echo);
        let options = WsOptions::new()
            .with_ping_every(every)
            .with_silent_timeout(timeout);
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"))
    });
    thread::sleep(Duration::from_millis(2500));
    for client in &mut clients {
        assert_eq!(client.poll(), [WsEvent::Open]);
        assert!(client.stats().round_trip().is_some());
    }
}

#[test]
fn a_close_asked_of_a_deaf_server_is_normal_past_the_silent_timeout() {
    let options = WsOptions::new()
        .with_outbound_cap(64 << 20)
        .with_silent_timeout(2 * SILENT);
    let (close, after) = closes_after(server(Server::Deaf), options, |client| {
        // The close waits behind a send that stalls.
        let block = vec![0; 1 << 20];
        for _ in 0..48 {
            client.send(&block).unwrap_or_else(|e| panic!("{e}"));
        }
        client.close();
    });
    assert_eq!(close, WsClose::Normal);
    assert!(after > 2 * SILENT, "{after:?}");
}

#[test]
fn a_long_message_that_comes_slowly_is_not_silence() {
    // One message in 20 parts over a second, and no pong before its end.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let Ok(mut socket) = tungstenite::accept(stream) else {
            return;
        };
        // A final binary frame of 1,000 bytes, its length in two bytes.
        let stream = socket.get_mut();
        let _ = stream.write_all(&[0x82, 126, 0x03, 0xE8]);
        for _ in 0..20 {
            let _ = stream.write_all(&[7; 50]);
            thread::sleep(Duration::from_millis(60));
        }
        while socket.read().is_ok() {}
    });
    let options = WsOptions::new()
        .with_ping_every(Duration::from_millis(5))
        .with_silent_timeout(Duration::from_millis(500));
    let mut client =
        WsClient::connect(&format!("ws://{address}"), options).unwrap_or_else(|e| panic!("{e}"));
    let events = poll_until(&mut client, Duration::from_secs(10), |events| {
        closed(events) || events.len() == 2
    });
    assert_eq!(events, [WsEvent::Open, WsEvent::Binary(vec![7; 1000])]);
}
