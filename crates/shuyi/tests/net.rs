//! `net::connect` (ticket 2617): the backend's WebSocket client as a
//! `Transport`, against an echo server on 127.0.0.1 run by `tungstenite`.
#![cfg(all(feature = "net", feature = "app", not(target_arch = "wasm32")))]

use std::net::{SocketAddr, TcpListener};
use std::thread;
use std::time::{Duration, Instant};

use shuyi::net::{Channel, DisconnectReason, NetEvent, PeerId, SendError, Transport, connect};
use tungstenite::Message;

// A port held that refuses a connection: the CLI's helper (ticket 4237).
#[path = "../../cli/src/test_port.rs"]
mod test_port;
use test_port::Refused;

const SERVER: PeerId = PeerId(0);

/// A server on 127.0.0.1 for one connection: it sends back each binary
/// message, and closes after `close_after` of them.
fn echo(close_after: usize) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let Ok(mut socket) = tungstenite::accept(stream) else {
            return;
        };
        let mut echoed = 0;
        loop {
            match socket.read() {
                Ok(Message::Binary(bytes)) => {
                    if socket.send(Message::Binary(bytes)).is_err() {
                        return;
                    }
                    echoed += 1;
                    if echoed == close_after {
                        let _ = socket.close(None);
                    }
                }
                Ok(_) => {}
                Err(_) => return,
            }
        }
    });
    address
}

/// Polls `transport` until a `Disconnected`, or panics past 10 seconds.
fn poll_to_the_end(transport: &mut dyn Transport) -> Vec<NetEvent> {
    let start = Instant::now();
    let mut events = Vec::new();
    loop {
        events.extend(transport.poll());
        if matches!(events.last(), Some(NetEvent::Disconnected { .. })) {
            return events;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{events:?}");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn messages_round_trip_as_reliable_messages_from_the_server() {
    let address = echo(100);
    let mut transport = connect(&format!("ws://{address}")).unwrap_or_else(|e| panic!("{e}"));
    for i in 0..100u32 {
        // Unreliable sends go reliably on a WebSocket.
        let channel = if i % 2 == 0 {
            Channel::Reliable
        } else {
            Channel::Unreliable
        };
        transport
            .send(SERVER, channel, &i.to_le_bytes())
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let events = poll_to_the_end(transport.as_mut());
    let mut expected = vec![NetEvent::Connected(SERVER)];
    expected.extend((0..100u32).map(|i| NetEvent::Message {
        peer: SERVER,
        channel: Channel::Reliable,
        bytes: i.to_le_bytes().to_vec(),
    }));
    // The server closes after the hundredth.
    expected.push(NetEvent::Disconnected {
        peer: SERVER,
        reason: DisconnectReason::Closed,
    });
    assert_eq!(events, expected);
    let stats = transport.stats();
    assert_eq!((stats.messages_out(), stats.bytes_out()), (100, 400));
    assert_eq!((stats.messages_in(), stats.bytes_in()), (100, 400));
    // The client's outbound cap, 1 MiB: what lockstep holds a command to.
    assert_eq!(transport.max_message(), Some(1 << 20));
    assert_eq!(
        transport.send(SERVER, Channel::Reliable, b"late"),
        Err(SendError::Closed(SERVER))
    );
}

#[test]
fn a_disconnect_closes_the_link() {
    let address = echo(usize::MAX);
    let mut transport = connect(&format!("ws://{address}")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        transport.send(PeerId(1), Channel::Reliable, b"who"),
        Err(SendError::UnknownPeer(PeerId(1)))
    );
    // A peer that isn't the server: nothing closes.
    transport.disconnect(PeerId(1));
    assert_eq!(transport.send(SERVER, Channel::Reliable, b"still"), Ok(()));
    transport.disconnect(SERVER);
    assert_eq!(
        transport.send(SERVER, Channel::Reliable, b"after"),
        Err(SendError::Closed(SERVER))
    );
    let events = poll_to_the_end(transport.as_mut());
    assert_eq!(
        events.last(),
        Some(&NetEvent::Disconnected {
            peer: SERVER,
            reason: DisconnectReason::Closed
        })
    );
}

#[test]
fn a_refused_connect_is_disconnected_as_refused() {
    let refused = Refused::new();
    let address = refused.address();
    let mut transport = connect(&format!("ws://{address}")).unwrap_or_else(|e| panic!("{e}"));
    // Longer than the outbound cap (1 MiB): it never fits.
    let len = (1 << 20) + 1;
    assert_eq!(
        transport.send(SERVER, Channel::Reliable, &vec![0; len]),
        Err(SendError::TooLarge { len, max: 1 << 20 })
    );
    assert_eq!(
        poll_to_the_end(transport.as_mut()),
        [NetEvent::Disconnected {
            peer: SERVER,
            reason: DisconnectReason::Refused
        }]
    );
}

#[test]
fn a_send_past_the_room_left_is_full() {
    // A server that never answers: nothing leaves, so the sends stay queued.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    let mut transport = connect(&format!("ws://{address}")).unwrap_or_else(|e| panic!("{e}"));
    let half = vec![0; 600 << 10];
    transport
        .send(SERVER, Channel::Reliable, &half)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        transport.send(SERVER, Channel::Reliable, &half),
        Err(SendError::Full {
            len: 600 << 10,
            room: (1 << 20) - (600 << 10)
        })
    );
    drop(listener);
}
