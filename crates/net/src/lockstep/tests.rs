use shuyi_core::{ContentHash, Made, StateHash};

use super::wire::Message;
use super::*;
use crate::{Channel, MemoryEndpoint, MemoryNetwork, NetEvent, PeerId, Transport};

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

/// An exchange of seat 0 of `seats`, and a peer of each other seat whose
/// hello has passed, each with the endpoint it reads.
fn greeted(
    seats: u8,
) -> (
    MemoryNetwork,
    MemoryEndpoint,
    Exchange<u8>,
    Vec<MemoryEndpoint>,
) {
    let mut net = MemoryNetwork::new();
    let mut ours = net.endpoint();
    let mut exchange = Exchange::new(setup(0).with_seats(seats), StateHash(0));
    let mut peers: Vec<MemoryEndpoint> = (1..seats).map(|_| net.endpoint()).collect();
    for peer in &peers {
        net.connect(ours.id(), peer.id());
    }
    net.step();
    for (seat, peer) in (1..).zip(&mut peers) {
        let hello = Hello::new(&setup(seat).with_seats(seats), 0, StateHash(0));
        send(peer, &ours, &Message::Hello(hello));
    }
    net.step();
    read(&mut ours, &mut exchange);
    // This end's hellos reach them.
    net.step();
    for peer in &mut peers {
        peer.poll();
    }
    (net, ours, exchange, peers)
}

/// A turn of `seat`, its command and hash both `n`.
fn turn_of(seat: u8, _turn: u32, n: u8) -> Played<u8> {
    Played::new(Seat(seat), n, StateHash(u64::from(n)))
}

/// What `peer` was sent since its last poll, decoded.
fn sent_to(peer: &mut MemoryEndpoint) -> Vec<Message<u8>> {
    peer.poll()
        .into_iter()
        .filter_map(|event| match event {
            NetEvent::Message { bytes, .. } => Message::decode(&bytes).ok(),
            _ => None,
        })
        .collect()
}

#[test]
fn ready_and_caught_up_wait_for_every_seat_and_every_turn_a_peer_has() {
    let mut net = MemoryNetwork::new();
    let (mut ours, mut exchange) = end(&mut net, 0);
    let mut theirs = net.endpoint();
    assert!(!exchange.ready() && !exchange.caught_up());
    net.connect(ours.id(), theirs.id());
    net.step();
    read(&mut ours, &mut exchange);
    assert!(
        !exchange.ready() && !exchange.caught_up(),
        "linked, not greeted"
    );
    // The peer has played two commands: this end waits for them.
    send(
        &mut theirs,
        &ours,
        &Message::Hello(Hello::new(&setup(1), 2, StateHash(20))),
    );
    for (turn, n) in [(1, 10), (2, 20)] {
        send(
            &mut theirs,
            &ours,
            &Message::Past {
                turn,
                played: turn_of(0, turn, n),
            },
        );
    }
    net.step();
    read(&mut ours, &mut exchange);
    assert!(exchange.ready() && !exchange.caught_up());
    for n in [10u8, 20] {
        let (peer, played) = exchange.next_turn().expect("caught up");
        exchange.confirm(&mut ours, peer, played, StateHash(u64::from(n)));
    }
    assert!(exchange.caught_up());
    assert_eq!(exchange.stop(), None);
}

#[test]
fn a_live_turn_of_another_seat_and_a_hello_for_another_seat_break_the_protocol() {
    let other = |message: Message<u8>| {
        let (mut net, mut ours, mut exchange, mut peers) = greeted(2);
        send(&mut peers[0], &ours, &message);
        net.step();
        read(&mut ours, &mut exchange);
        exchange.stop().cloned()
    };
    let stop = |seat| {
        Some(Stop::Broken {
            peer: PeerId(1),
            why: Broken::OtherSeat { seat: Seat(seat) },
        })
    };
    assert_eq!(
        other(Message::Turn {
            turn: 1,
            played: turn_of(0, 1, 4)
        }),
        stop(0)
    );
    let hello = Hello::new(&setup(2).with_seats(2), 0, StateHash(0));
    // Seat 2 is no seat of the match: refused before anything else.
    assert!(matches!(
        other(Message::Hello(hello)),
        Some(Stop::Refused { .. })
    ));
    let (mut net, mut ours, mut exchange, mut peers) = greeted(3);
    let hello = Hello::new(&setup(2).with_seats(3), 0, StateHash(0));
    send(&mut peers[0], &ours, &Message::Hello(hello));
    net.step();
    read(&mut ours, &mut exchange);
    assert_eq!(
        exchange.stop(),
        Some(&Stop::Broken {
            peer: PeerId(1),
            why: Broken::OtherSeat { seat: Seat(2) }
        })
    );
    assert_eq!(
        Broken::OtherSeat { seat: Seat(2) }.to_string(),
        "it claimed seat 2, not its own"
    );
}

#[test]
fn a_catch_up_carries_any_seat_and_a_desync_told_before_a_hello_is_dropped() {
    let mut net = MemoryNetwork::new();
    let (mut ours, mut exchange) = end(&mut net, 0);
    let mut theirs = net.endpoint();
    net.connect(ours.id(), theirs.id());
    net.step();
    send(&mut theirs, &ours, &Message::Parted { turn: 1 });
    send(
        &mut theirs,
        &ours,
        &Message::Hello(Hello::new(&setup(1), 1, StateHash(4))),
    );
    send(
        &mut theirs,
        &ours,
        &Message::Past {
            turn: 1,
            played: turn_of(0, 1, 4),
        },
    );
    net.step();
    read(&mut ours, &mut exchange);
    assert_eq!(exchange.stop(), None);
    let (peer, played) = exchange.next_turn().expect("seat 0's turn, caught up");
    assert_eq!(
        (peer, played.seat, played.command),
        (theirs.id(), Seat(0), 4)
    );
}

#[test]
fn a_turn_again_or_held_twice_must_agree_with_the_first() {
    // Turn 1 played here, sent again: the same hash is nothing, another a
    // desync.
    for (hash, desync) in [(1, false), (2, true)] {
        let (mut net, mut ours, mut exchange, mut peers) = greeted(2);
        send(
            &mut peers[0],
            &ours,
            &Message::Turn {
                turn: 1,
                played: turn_of(1, 1, 1),
            },
        );
        net.step();
        read(&mut ours, &mut exchange);
        let (peer, played) = exchange.next_turn().expect("came");
        exchange.confirm(&mut ours, peer, played, StateHash(1));
        let again = Played::new(Seat(1), 1, StateHash(hash));
        send(
            &mut peers[0],
            &ours,
            &Message::Turn {
                turn: 1,
                played: again,
            },
        );
        net.step();
        read(&mut ours, &mut exchange);
        let parted = Parted::Hashes {
            ours: StateHash(1),
            theirs: StateHash(2),
        };
        let want = desync.then_some({
            Stop::Desync(Desync {
                turn: 1,
                command: Some(1),
                peer,
                parted,
            })
        });
        assert_eq!(exchange.stop().cloned(), want, "hash {hash}");
    }
    // Turn 3 held, sent again: the same is nothing; another hash, or the
    // same hash for another seat, a desync.
    for (seat, hash, desync) in [(1, 3, false), (1, 4, true), (0, 3, true)] {
        let (mut net, mut ours, mut exchange, mut peers) = greeted(2);
        send(
            &mut peers[0],
            &ours,
            &Message::Turn {
                turn: 3,
                played: turn_of(1, 3, 3),
            },
        );
        let again = Played::new(Seat(seat), 3, StateHash(hash));
        // It says hello again, having played three: its catch-up may carry
        // any seat's turn 3.
        let hello = Hello::new(&setup(1), 3, StateHash(3));
        send(&mut peers[0], &ours, &Message::Hello(hello));
        send(
            &mut peers[0],
            &ours,
            &Message::Past {
                turn: 3,
                played: again,
            },
        );
        net.step();
        read(&mut ours, &mut exchange);
        assert_eq!(
            exchange.stop().is_some(),
            desync,
            "seat {seat}, hash {hash}"
        );
    }
}

#[test]
fn a_turn_played_here_that_a_peer_played_otherwise_is_a_desync() {
    // A peer's turn 1 held, then this end's own turn 1: the same result is
    // nothing, another hash or another seat a desync.
    for (seat, hash, desync) in [(0, 7, false), (0, 8, true), (1, 7, true)] {
        let (mut net, mut ours, mut exchange, mut peers) = greeted(2);
        let held = Played::new(Seat(seat), 7, StateHash(hash));
        let hello = Hello::new(&setup(1), 1, StateHash(hash));
        send(&mut peers[0], &ours, &Message::Hello(hello));
        send(
            &mut peers[0],
            &ours,
            &Message::Past {
                turn: 1,
                played: held,
            },
        );
        net.step();
        read(&mut ours, &mut exchange);
        exchange
            .play(&mut ours, Played::new(Seat(0), 7, StateHash(7)))
            .expect("a short turn");
        assert_eq!(
            exchange.stop().is_some(),
            desync,
            "seat {seat}, hash {hash}"
        );
        assert_eq!(exchange.turn(), 1);
    }
}

#[test]
fn every_peer_hears_a_turn_and_a_desync() {
    let (mut net, mut ours, mut exchange, mut peers) = greeted(3);
    exchange
        .play(&mut ours, turn_of(0, 1, 5))
        .expect("a short turn");
    net.step();
    for peer in &mut peers {
        assert_eq!(
            sent_to(peer),
            [Message::Turn {
                turn: 1,
                played: turn_of(0, 1, 5)
            }]
        );
    }
    exchange.halt(Stop::Unhashable(shuyi_core::HashError("x".to_owned())));
    exchange
        .play(&mut ours, turn_of(0, 2, 6))
        .expect("a short turn");
    net.step();
    for peer in &mut peers {
        assert_eq!(sent_to(peer), [], "nothing once stopped");
    }
}

#[test]
fn a_newer_hello_for_a_seat_takes_it_and_closes_the_older_link() {
    // Seats 1 and 2 are held; a new link says hello for seat 1.
    let (mut net, mut ours, mut exchange, mut peers) = greeted(3);
    let mut back = net.endpoint();
    net.connect(ours.id(), back.id());
    net.step();
    read(&mut ours, &mut exchange);
    let hello = Message::Hello(Hello::new(&setup(1).with_seats(3), 0, StateHash(0)));
    send(&mut back, &ours, &hello);
    net.step();
    read(&mut ours, &mut exchange);
    let after = vec![(peers[1].id(), Seat(2)), (back.id(), Seat(1))];
    assert_eq!(exchange.peers(), after);
    net.step();
    let closed = |peer: &mut MemoryEndpoint| {
        peer.poll()
            .iter()
            .any(|e| matches!(e, NetEvent::Disconnected { .. }))
    };
    assert!(closed(&mut peers[0]), "seat 1's older link is closed");
    assert!(!closed(&mut peers[1]), "seat 2's isn't");
    // The same link greeting again for its own seat keeps it, and closes
    // nothing.
    send(&mut back, &ours, &hello);
    net.step();
    read(&mut ours, &mut exchange);
    net.step();
    assert_eq!((exchange.peers(), exchange.stop()), (after, None));
    assert!(!closed(&mut back));
}

#[test]
fn a_setup_and_the_errors_say_what_they_hold() {
    let setup = Setup::new(made(), 9).with_seats(4).with_seat(Seat(3));
    assert_eq!((setup.seed(), setup.seats(), setup.seat()), (9, 4, Seat(3)));
    assert_eq!(setup.made(), &made());
    let wire = Message::<u8>::decode(b"Hello").unwrap_err();
    assert!(
        wire.to_string().starts_with("not a lockstep message: "),
        "{wire}"
    );
    assert_eq!(Broken::Wire(wire.clone()).to_string(), wire.to_string());
    assert_eq!(
        Broken::OutOfRange { turn: 0 }.to_string(),
        "turn 0, out of range"
    );
    let full = crate::SendError::Full { len: 9, room: 1 };
    assert_eq!(Broken::Send(full.clone()).to_string(), full.to_string());
    assert_eq!(Seat(2).to_string(), "seat 2");
    let desync = Desync::<u8> {
        turn: 3,
        command: None,
        peer: PeerId(1),
        parted: Parted::NotTheirTurn {
            moving: Seat(0),
            played: Seat(1),
        },
    };
    assert_eq!(
        desync.to_string(),
        "a desync with peer 1 at turn 3: seat 1 played on seat 0's turn"
    );
    let stops: [(Stop<u8>, &str); 4] = [
        (
            Stop::Desync(desync),
            "a desync with peer 1 at turn 3: seat 1 played on seat 0's turn",
        ),
        (
            Stop::Refused {
                peer: PeerId(1),
                why: Refusal::Seat(Seat(0)),
            },
            "peer 1 was refused: seat 0 is this end's or no seat of the match",
        ),
        (
            Stop::Broken {
                peer: PeerId(2),
                why: Broken::OutOfRange { turn: 0 },
            },
            "peer 2 broke the protocol: turn 0, out of range",
        ),
        (
            Stop::Unhashable(shuyi_core::HashError("no".to_owned())),
            "the state could not be hashed: no",
        ),
    ];
    for (stop, text) in stops {
        assert_eq!(stop.to_string(), text);
    }
    for (parted, text) in [
        (
            Parted::Hashes {
                ours: StateHash(1),
                theirs: StateHash(2),
            },
            "hash 0000000000000001 here, 0000000000000002 there",
        ),
        (Parted::Refused, "the rules here refused their command"),
        (Parted::Told, "they found it"),
    ] {
        assert_eq!(parted.to_string(), text);
    }
}

#[test]
fn a_first_turn_waits_for_every_seat_and_play_goes_on_while_one_is_away() {
    let mut net = MemoryNetwork::new();
    let mut ours = net.endpoint();
    let mut exchange: Exchange<u8> = Exchange::new(setup(0).with_seats(3), StateHash(0));
    let (mut one, mut two) = (net.endpoint(), net.endpoint());
    net.connect(ours.id(), one.id());
    net.connect(ours.id(), two.id());
    net.step();
    read(&mut ours, &mut exchange);
    let hello = |seat| Message::Hello(Hello::new(&setup(seat).with_seats(3), 0, StateHash(0)));
    send(&mut one, &ours, &hello(1));
    net.step();
    read(&mut ours, &mut exchange);
    // Seat 2 may hold turns seat 1 lacks.
    assert!(!exchange.caught_up(), "seat 2 hasn't greeted");
    send(&mut two, &ours, &hello(2));
    net.step();
    read(&mut ours, &mut exchange);
    assert!(exchange.caught_up() && exchange.ready());
    two.disconnect(ours.id());
    net.step();
    read(&mut ours, &mut exchange);
    assert!(exchange.caught_up() && !exchange.ready(), "plays on");
}

/// A link that has no room to send to `full`.
struct Cramped {
    link: MemoryEndpoint,
    full: PeerId,
}

impl Transport for Cramped {
    fn send(
        &mut self,
        peer: PeerId,
        channel: Channel,
        bytes: &[u8],
    ) -> Result<(), crate::SendError> {
        if peer == self.full {
            return Err(crate::SendError::Full {
                len: bytes.len(),
                room: 0,
            });
        }
        self.link.send(peer, channel, bytes)
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        self.link.poll()
    }

    fn disconnect(&mut self, peer: PeerId) {
        self.link.disconnect(peer);
    }

    fn stats(&self) -> crate::NetStats {
        self.link.stats()
    }
}

#[test]
fn a_full_link_is_closed_for_its_peer_to_come_back_and_a_message_too_long_stops() {
    let (mut net, ours, mut exchange, mut peers) = greeted(3);
    let full = peers[0].id();
    let mut cramped = Cramped { link: ours, full };
    exchange
        .play(&mut cramped, turn_of(0, 1, 5))
        .expect("a short turn");
    assert_eq!(exchange.stop(), None);
    assert_eq!(exchange.peers(), [(peers[1].id(), Seat(2))]);
    net.step();
    let closed = peers[0]
        .poll()
        .iter()
        .any(|e| matches!(e, NetEvent::Disconnected { .. }));
    assert!(closed, "the full link is closed");
    assert_eq!(
        sent_to(&mut peers[1]),
        [Message::Turn {
            turn: 1,
            played: turn_of(0, 1, 5)
        }]
    );

    net.set_max_message(4);
    exchange
        .play(&mut cramped, turn_of(0, 2, 6))
        .expect("a short turn");
    let second = Message::Turn {
        turn: 2,
        played: turn_of(0, 2, 6),
    };
    let len = second.encode().map_or(0, |bytes| bytes.len());
    let too_long = crate::SendError::TooLarge { len, max: 4 };
    let stop = Stop::Broken {
        peer: peers[1].id(),
        why: Broken::Send(too_long),
    };
    assert_eq!(exchange.stop(), Some(&stop));
}

#[test]
fn a_catch_up_brings_what_its_sender_announced_and_its_own_turns_and_nothing_more() {
    // Three seats; seat 1 says it has played one command.
    let mut net = MemoryNetwork::new();
    let mut ours = net.endpoint();
    let mut exchange: Exchange<u8> = Exchange::new(setup(0).with_seats(3), StateHash(0));
    let mut one = net.endpoint();
    net.connect(ours.id(), one.id());
    net.step();
    read(&mut ours, &mut exchange);
    let hello = Hello::new(&setup(1).with_seats(3), 1, StateHash(4));
    send(&mut one, &ours, &Message::Hello(hello));
    let past = |turn, seat, n| Message::Past {
        turn,
        played: turn_of(seat, turn, n),
    };
    // Turn 1 (seat 0's, announced), turn 2 (its own), turn 3 (seat 2's,
    // not announced): the last is dropped.
    for message in [past(1, 0, 4), past(2, 1, 0), past(3, 2, 8)] {
        send(&mut one, &ours, &message);
    }
    net.step();
    read(&mut ours, &mut exchange);
    let mut came = Vec::new();
    while let Some((peer, played)) = exchange.next_turn() {
        came.push(played.command);
        let hash = played.hash;
        exchange.confirm(&mut ours, peer, played, hash);
    }
    assert_eq!((came, exchange.stop()), (vec![4, 0], None));
}

#[test]
fn a_match_stopped_at_a_desync_tells_a_peer_that_comes_back() {
    let (mut net, ours, mut exchange, mut peers) = greeted(2);
    let mut ours = ours;
    send(&mut peers[0], &ours, &Message::Parted { turn: 0 });
    net.step();
    read(&mut ours, &mut exchange);
    assert!(matches!(exchange.stop(), Some(Stop::Desync(_))));
    // Seat 1 comes back on a new link, as a session that never heard.
    let mut back = net.endpoint();
    let mut theirs: Exchange<u8> = Exchange::new(setup(1), StateHash(0));
    net.connect(ours.id(), back.id());
    for _ in 0..3 {
        net.step();
        read(&mut ours, &mut exchange);
        read(&mut back, &mut theirs);
    }
    let told = Desync {
        turn: 0,
        command: None,
        peer: ours.id(),
        parted: Parted::Told,
    };
    assert_eq!(theirs.stop(), Some(&Stop::Desync(told)));
}

#[test]
fn a_turn_and_the_same_turn_in_a_catch_up_are_as_long() {
    for command in ["", "a move", "a much longer move than that"] {
        let played = Played::new(Seat(1), command.to_owned(), StateHash(u64::MAX));
        let live = Message::Turn {
            turn: 300,
            played: played.clone(),
        };
        let past = Message::Past { turn: 300, played };
        let len = |message: &Message<String>| message.encode().map_or(0, |bytes| bytes.len());
        assert_eq!(len(&live), len(&past), "{command}");
    }
}

#[test]
fn a_match_stopped_at_a_desync_closes_a_full_link_it_would_tell() {
    let (mut net, ours, mut exchange, mut peers) = greeted(2);
    send(&mut peers[0], &ours, &Message::Parted { turn: 0 });
    net.step();
    let mut back = net.endpoint();
    let mut cramped = Cramped {
        link: ours,
        full: back.id(),
    };
    for event in cramped.poll() {
        exchange.handle(&mut cramped, event);
    }
    assert!(matches!(exchange.stop(), Some(Stop::Desync(_))));
    net.connect(cramped.link.id(), back.id());
    net.step();
    for event in cramped.poll() {
        exchange.handle(&mut cramped, event);
    }
    net.step();
    let events = back.poll();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, NetEvent::Disconnected { .. })),
        "{events:?}"
    );
    assert!(!events.iter().any(|e| matches!(e, NetEvent::Message { .. })));
}

#[test]
fn garbage_from_a_link_not_of_the_match_closes_that_link_alone() {
    let (mut net, mut ours, mut exchange, _peers) = greeted(2);
    let mut stranger = net.endpoint();
    net.connect(ours.id(), stranger.id());
    net.step();
    read(&mut ours, &mut exchange);
    stranger
        .send(ours.id(), Channel::Reliable, b"Turn(")
        .expect("linked");
    net.step();
    read(&mut ours, &mut exchange);
    assert_eq!(exchange.stop(), None);
    assert_eq!(exchange.peers(), [(PeerId(1), Seat(1))]);
    net.step();
    let closed = stranger
        .poll()
        .iter()
        .any(|e| matches!(e, NetEvent::Disconnected { .. }));
    assert!(closed);
}

/// An exchange of text commands of seat 0, and seat 1's endpoint, which
/// has greeted it.
fn greeted_text() -> (
    MemoryNetwork,
    MemoryEndpoint,
    Exchange<String>,
    MemoryEndpoint,
) {
    let mut net = MemoryNetwork::new();
    let (mut ours, mut theirs) = (net.endpoint(), net.endpoint());
    let mut exchange: Exchange<String> = Exchange::new(setup(0), StateHash(0));
    net.connect(ours.id(), theirs.id());
    net.step();
    let hello = Message::<String>::Hello(Hello::new(&setup(1), 0, StateHash(0)));
    let bytes = hello.encode().unwrap_or_default();
    theirs
        .send(ours.id(), Channel::Reliable, &bytes)
        .expect("linked");
    net.step();
    for event in ours.poll() {
        exchange.handle(&mut ours, event);
    }
    (net, ours, exchange, theirs)
}

/// What `exchange` makes of `bytes`, sent by `theirs`.
fn take_bytes(
    net: &mut MemoryNetwork,
    ours: &mut MemoryEndpoint,
    exchange: &mut Exchange<String>,
    theirs: &mut MemoryEndpoint,
    bytes: &[u8],
) {
    theirs
        .send(ours.id(), Channel::Reliable, bytes)
        .expect("linked");
    net.step();
    for event in ours.poll() {
        exchange.handle(ours, event);
    }
}

#[test]
fn a_turn_is_held_to_the_bound_as_it_would_be_sent_again() {
    let (_, ours, exchange, _) = greeted_text();
    // A command whose turn's message is the bound to the byte, and one a
    // byte longer.
    let fits = "x".repeat(MAX_TURN - exchange.turn_len(&String::new()).unwrap_or(0));
    let over = format!("{fits}x");
    assert_eq!(exchange.turn_len(&fits), Ok(MAX_TURN));
    assert_eq!(exchange.admit(&ours, &fits), Ok(()));
    let too_large = Unplayable::TooLarge {
        len: MAX_TURN + 1,
        max: MAX_TURN,
    };
    assert_eq!(exchange.admit(&ours, &over), Err(too_large.clone()));

    // `play` refuses what `admit` refuses, and records nothing.
    let (_, mut ours, mut exchange, _) = greeted_text();
    let played = Played::new(Seat(0), over.clone(), StateHash(1));
    assert_eq!(exchange.play(&mut ours, played), Err(too_large));
    assert_eq!(exchange.turn(), 0);
    let played = Played::new(Seat(0), fits.clone(), StateHash(1));
    assert_eq!(exchange.play(&mut ours, played), Ok(()));
    assert_eq!(exchange.turn(), 1);

    // A peer's turn of the bound comes; one a byte over breaks.
    for (command, stop) in [(fits, None), (over, Some(MAX_TURN + 1))] {
        let (mut net, mut ours, mut exchange, mut theirs) = greeted_text();
        let played = Played::new(Seat(1), command, StateHash(0));
        let bytes = Message::Turn { turn: 1, played }
            .encode()
            .unwrap_or_default();
        take_bytes(&mut net, &mut ours, &mut exchange, &mut theirs, &bytes);
        let want = stop.map(|len| Stop::Broken {
            peer: theirs.id(),
            why: Broken::TooLong { len },
        });
        assert_eq!(exchange.stop().cloned(), want);
    }

    // Quotes in a raw string are short as they came and twice as long as
    // they would be sent again: held to the bound as sent again.
    let (mut net, mut ours, mut exchange, mut theirs) = greeted_text();
    let quotes = "\"".repeat(9_000);
    let raw = format!("Turn(turn:1,played:(seat:1,command:r#\"{quotes}\"#,hash:0))");
    assert!(raw.len() < MAX_TURN);
    take_bytes(
        &mut net,
        &mut ours,
        &mut exchange,
        &mut theirs,
        raw.as_bytes(),
    );
    let len = exchange.turn_len(&quotes).unwrap_or(0);
    assert!(len > MAX_TURN, "{len}");
    let stop = Stop::Broken {
        peer: theirs.id(),
        why: Broken::TooLong { len },
    };
    assert_eq!(exchange.stop(), Some(&stop));
    assert_eq!(
        Broken::TooLong { len: 20_000 }.to_string(),
        "a turn of 20000 bytes, over 16384"
    );
}

#[test]
fn a_desync_is_told_to_a_peer_whose_hello_hasnt_come() {
    // Seat 1 greets; seat 2 is linked, its hello still on its way.
    let mut net = MemoryNetwork::new();
    let mut ours = net.endpoint();
    let mut exchange: Exchange<u8> = Exchange::new(setup(0).with_seats(3), StateHash(0));
    let (mut one, mut two) = (net.endpoint(), net.endpoint());
    net.connect(ours.id(), one.id());
    net.connect(ours.id(), two.id());
    net.step();
    read(&mut ours, &mut exchange);
    let hello = Hello::new(&setup(1).with_seats(3), 0, StateHash(0));
    send(&mut one, &ours, &Message::Hello(hello));
    send(
        &mut one,
        &ours,
        &Message::Turn {
            turn: 1,
            played: turn_of(1, 1, 4),
        },
    );
    net.step();
    read(&mut ours, &mut exchange);
    let (peer, played) = exchange.next_turn().expect("seat 1's turn came");
    exchange.confirm(&mut ours, peer, played, StateHash(5));
    assert!(matches!(exchange.stop(), Some(Stop::Desync(_))));
    net.step();
    let told = sent_to(&mut two);
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(matches!(told[0], Message::Hello(_)), "{told:?}");
    assert_eq!(told[1], Message::Parted { turn: 1 });
}

/// The `net` channel's lines for each peer, two of them, in id order: a
/// round trip none before one is measured, and the rates the screen
/// sampled.
#[cfg(feature = "debug")]
#[test]
fn the_net_channel_has_three_lines_for_each_peer() {
    use crate::lockstep::debug::net_lines;
    use crate::{Channel, NetRates, NetStats, RoundTrip};

    let (_net, _ours, exchange, peers) = greeted(3);
    let (one, two) = (peers[0].id(), peers[1].id());
    let mut stats = NetStats::new();
    let mut rates = NetRates::new();
    rates.sample(0, &stats);
    stats.record_sent(two, Channel::Unreliable, 10);
    stats.record_dropped(two, Channel::Unreliable);
    stats.record_received(two, Channel::Reliable, 4);
    stats.record_round_trip(two, RoundTrip::Millis(30));
    rates.sample(2_000, &stats);
    let lines = net_lines(&exchange, &stats, &rates);
    assert_eq!(
        lines[6..],
        [
            format!("{one} round trip none, lost 0"),
            format!("{one} reliable out 0, in 0 bytes a second"),
            format!("{one} unreliable out 0, in 0 bytes a second"),
            format!("{two} round trip 30 ms, lost 1"),
            format!("{two} reliable out 0, in 2 bytes a second"),
            format!("{two} unreliable out 5, in 0 bytes a second"),
        ]
    );
}
