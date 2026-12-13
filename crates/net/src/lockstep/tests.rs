use shuyi_core::{ContentHash, Made, StateHash};

use super::wire::Message;
use super::*;
use crate::{Channel, MemoryEndpoint, MemoryNetwork, NetEvent, Transport};

fn made() -> Made {
    Made::new("demo 1", ContentHash(7))
}

fn setup(seat: u8) -> Setup {
    Setup::new(made(), 9).with_seat(Seat(seat))
}

#[test]
fn a_hello_of_the_same_match_passes_and_each_difference_is_named() {
    let ours = setup(0);
    let theirs = |setup: &Setup| Hello::new(setup, 0, StateHash(1));
    assert_eq!(ours.check(&theirs(&setup(1))), Ok(()));

    let mut other_protocol = theirs(&setup(1));
    other_protocol.protocol = PROTOCOL + 1;
    let other_build = Setup::new(Made::new("demo 2", ContentHash(7)), 9).with_seat(Seat(1));
    let cases = [
        (
            other_protocol,
            "lockstep's protocol is 1 here, theirs 2".to_owned(),
        ),
        (
            theirs(&other_build),
            "another build: made with game \"demo 2\"; this build: game \"demo 1\"".to_owned(),
        ),
        (
            theirs(&setup(1).with_seats(3)),
            "the match has 2 seats, theirs 3".to_owned(),
        ),
        (
            theirs(&setup(0)),
            "seat 0 is this end's or no seat of the match".to_owned(),
        ),
        (
            theirs(&setup(2)),
            "seat 2 is this end's or no seat of the match".to_owned(),
        ),
    ];
    for (hello, why) in cases {
        let refusal = ours.check(&hello).expect_err(&why);
        assert_eq!(refusal.to_string(), why);
    }
}

#[test]
fn every_message_survives_its_bytes() {
    let messages: [Message<String>; 3] = [
        Message::Hello(Hello::new(&setup(1), 4, StateHash(u64::MAX))),
        Message::Turn {
            turn: 7,
            played: Played::new(Seat(1), "a \"quoted\" move\n".to_owned(), StateHash(3)),
        },
        Message::Parted { turn: 2 },
    ];
    for message in messages {
        let bytes = message.encode().expect("a string serializes");
        assert_eq!(Message::decode(&bytes), Ok(message));
    }
    for garbage in [
        &b""[..],
        b"Turn",
        b"Parted(turn:-1)",
        b"\xff\xfe",
        b"Hello(())",
    ] {
        assert!(Message::<String>::decode(garbage).is_err(), "{garbage:?}");
    }
}

/// An exchange of seat `seat` on a fresh endpoint of `net`.
fn end(net: &mut MemoryNetwork, seat: u8) -> (MemoryEndpoint, Exchange<u8>) {
    (net.endpoint(), Exchange::new(setup(seat), StateHash(0)))
}

/// Hands every event `link` got to `exchange`.
fn read(link: &mut MemoryEndpoint, exchange: &mut Exchange<u8>) {
    for event in link.poll() {
        exchange.handle(link, event);
    }
}

/// Sends `message` from `from` to `to`.
fn send(from: &mut MemoryEndpoint, to: &MemoryEndpoint, message: &Message<u8>) {
    let bytes = message.encode().expect("a message of a number serializes");
    from.send(to.id(), Channel::Reliable, &bytes)
        .expect("linked");
}

/// What a peer sends, the bytes it sends after, and how that breaks the
/// protocol.
type Case<'a> = (Vec<Message<u8>>, Option<&'a [u8]>, Broken);

#[test]
fn garbage_and_a_turn_out_of_range_break_the_protocol() {
    let turn = |turn| Message::Turn {
        turn,
        played: Played::new(Seat(1), 0, StateHash(0)),
    };
    let hello = Message::Hello(Hello::new(&setup(1), 0, StateHash(0)));
    let cases: [Case<'_>; 3] = [
        (
            vec![hello.clone(), turn(0)],
            None,
            Broken::OutOfRange { turn: 0 },
        ),
        (
            vec![hello.clone(), turn(1 + MAX_AHEAD)],
            None,
            Broken::OutOfRange {
                turn: 1 + MAX_AHEAD,
            },
        ),
        (
            vec![hello],
            Some(b"Turn("),
            Broken::Wire(Message::<u8>::decode(b"Turn(").unwrap_err()),
        ),
    ];
    for (messages, garbage, why) in cases {
        let mut net = MemoryNetwork::new();
        let (mut ours, mut exchange) = end(&mut net, 0);
        let mut theirs = net.endpoint();
        net.connect(ours.id(), theirs.id());
        net.step();
        for message in &messages {
            send(&mut theirs, &ours, message);
        }
        if let Some(bytes) = garbage {
            theirs
                .send(ours.id(), Channel::Reliable, bytes)
                .expect("linked");
        }
        net.step();
        read(&mut ours, &mut exchange);
        let stop = Stop::Broken {
            peer: theirs.id(),
            why: why.clone(),
        };
        assert_eq!(exchange.stop(), Some(&stop), "{why}");
        // Its link is closed.
        net.step();
        assert!(
            theirs
                .poll()
                .iter()
                .any(|e| matches!(e, NetEvent::Disconnected { .. }))
        );
    }
}

#[test]
fn a_turn_before_the_hello_is_dropped_later_ones_wait_and_a_desync_told_stops() {
    let mut net = MemoryNetwork::new();
    let (mut ours, mut exchange) = end(&mut net, 0);
    let mut theirs = net.endpoint();
    net.connect(ours.id(), theirs.id());
    net.step();
    let turn = |turn, hash| Message::Turn {
        turn,
        played: Played::new(Seat(1), u8::try_from(turn).unwrap_or(0), StateHash(hash)),
    };
    // Sent before its hello: dropped, as the catch-up brings it again.
    send(&mut theirs, &ours, &turn(1, 99));
    send(
        &mut theirs,
        &ours,
        &Message::Hello(Hello::new(&setup(1), 0, StateHash(0))),
    );
    send(&mut theirs, &ours, &turn(2, 20));
    send(&mut theirs, &ours, &turn(1, 10));
    net.step();
    read(&mut ours, &mut exchange);
    assert!(exchange.ready());
    for (number, hash) in [(1, 10), (2, 20)] {
        let (peer, played) = exchange.next_turn().expect("its turn came");
        assert_eq!((peer, played.command), (theirs.id(), number));
        exchange.confirm(&mut ours, peer, played.clone(), StateHash(hash));
    }
    assert_eq!(exchange.next_turn(), None);
    assert_eq!(
        exchange.hashes(),
        [StateHash(0), StateHash(10), StateHash(20)]
    );

    send(&mut theirs, &ours, &Message::Parted { turn: 2 });
    net.step();
    read(&mut ours, &mut exchange);
    let told = Desync {
        turn: 2,
        command: Some(2),
        peer: theirs.id(),
        parted: Parted::Told,
    };
    assert_eq!(exchange.stop(), Some(&Stop::Desync(told)));
}
