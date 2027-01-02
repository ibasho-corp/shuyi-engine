//! The session against a link the test writes by hand: what it sends, when
//! and in what order, and each way it ends.

use shuyi_core::tick::SeatInput;
use shuyi_core::{ContentHash, Made};

use super::*;
use crate::NetStats;
use crate::room::testing::{Dots, DotsSim, OUT, RIGHT, UP};
use crate::room::wire::RoundStart;
use crate::room::{CATCH_UPS, SeatKind};

/// The server, and another peer on the same link.
const SERVER: PeerId = PeerId(0);
const OTHER: PeerId = PeerId(9);

/// A link that gives the events the test queued and keeps what was sent.
#[derive(Default)]
struct Wire {
    events: Vec<NetEvent>,
    sent: Vec<ClientMsg>,
    full: bool,
}

impl Wire {
    fn frame(&mut self, frame: &Frame) {
        self.bytes(SERVER, frame.encode());
    }

    fn bytes(&mut self, peer: PeerId, bytes: Vec<u8>) {
        self.events.push(NetEvent::Message {
            peer,
            channel: Channel::Reliable,
            bytes,
        });
    }

    fn sent(&mut self) -> Vec<ClientMsg> {
        core::mem::take(&mut self.sent)
    }
}

impl Transport for Wire {
    fn send(&mut self, peer: PeerId, channel: Channel, bytes: &[u8]) -> Result<(), SendError> {
        assert_eq!((peer, channel), (SERVER, Channel::Reliable));
        if self.full {
            let len = bytes.len();
            return Err(SendError::Full { len, room: 0 });
        }
        self.sent
            .push(ClientMsg::decode(bytes).expect("the session's messages decode"));
        Ok(())
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        core::mem::take(&mut self.events)
    }

    fn disconnect(&mut self, _peer: PeerId) {}

    fn stats(&self) -> NetStats {
        NetStats::default()
    }
}

fn hello() -> ClientMsg {
    ClientMsg::hello(Dots.made())
}

/// A catch-up of `steps` steps with no input in round 1.
fn joined(place: Joined, steps: usize) -> Frame {
    Frame::Joined {
        place,
        roster: Roster {
            seats: vec![SeatKind::Bot; Dots::SEATS],
        },
        round_start: RoundStart {
            round: 1,
            seed: 5,
            wins: vec![0; Dots::SEATS],
        },
        steps: vec![shuyi_core::tick::TickInput::new(Vec::new()); steps],
    }
}

/// A step with no input.
fn step(step: u32, hash: Option<u64>) -> Frame {
    Frame::Step {
        step,
        inputs: shuyi_core::tick::TickInput::new(Vec::new()),
        hash,
    }
}

fn held(action: shuyi_core::tick::ActionId) -> SeatInput {
    SeatInput::new(vec![], vec![action], vec![])
}

/// Updates with no input.
fn idle(session: &mut RoomSession<Dots>, wire: &mut Wire) {
    session.update(wire, &SeatInput::default());
}

/// A session greeted and asking for a room, what it sent forgotten.
fn finding() -> (RoomSession<Dots>, Wire) {
    let (mut session, mut wire) = (RoomSession::new(Dots), Wire::default());
    wire.events.push(NetEvent::Connected(SERVER));
    wire.frame(&Frame::Welcome);
    idle(&mut session, &mut wire);
    assert_eq!(wire.sent(), [hello(), ClientMsg::Play]);
    assert_eq!(*session.state(), SessionState::Finding);
    (session, wire)
}

/// A session in a room, at `place`.
fn placed(place: Joined) -> (RoomSession<Dots>, Wire) {
    let (mut session, mut wire) = finding();
    wire.frame(&joined(place, 0));
    idle(&mut session, &mut wire);
    assert_eq!(wire.sent(), []);
    (session, wire)
}

fn sim(session: &RoomSession<Dots>) -> DotsSim {
    session.sim().cloned().expect("a room's sim")
}

#[test]
fn it_sends_nothing_until_the_link_opens_then_hello_then_play_once_welcomed() {
    let (mut session, mut wire) = (RoomSession::new(Dots), Wire::default());
    for _ in 0..3 * Dots::STEPS_PER_SECOND {
        idle(&mut session, &mut wire);
    }
    assert_eq!(*session.state(), SessionState::Connecting);
    assert_eq!(wire.sent(), []);
    wire.events.push(NetEvent::Connected(SERVER));
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Finding);
    assert_eq!(wire.sent(), [hello()]);
    wire.frame(&Frame::Welcome);
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Finding);
    assert_eq!(wire.sent(), [ClientMsg::Play]);
}

#[test]
fn another_peer_on_the_link_changes_nothing() {
    let (mut session, mut wire) = finding();
    wire.events.push(NetEvent::Connected(OTHER));
    wire.bytes(OTHER, vec![0x7F]);
    let reason = DisconnectReason::Closed;
    wire.events.push(NetEvent::Disconnected {
        peer: OTHER,
        reason,
    });
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Finding);
    assert_eq!(wire.sent(), []);
}

#[test]
fn a_busy_wait_is_counted_in_steps_with_a_sign_of_life_a_second() {
    let (mut session, mut wire) = finding();
    wire.frame(&Frame::Refused {
        why: Refusal::Busy { retry_after_s: 2 },
    });
    let wait = 2 * Dots::STEPS_PER_SECOND;
    for steps_left in (1..=wait).rev() {
        idle(&mut session, &mut wire);
        assert_eq!(*session.state(), SessionState::Busy { steps_left });
    }
    let alive = wire.sent();
    assert!(!alive.is_empty() && alive.iter().all(|msg| *msg == ClientMsg::Alive));
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Finding);
    assert_eq!(wire.sent().first(), Some(&ClientMsg::Play));
    // A wait of 0 asks again at the next step, not at once.
    wire.frame(&Frame::Refused {
        why: Refusal::Busy { retry_after_s: 0 },
    });
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Busy { steps_left: 1 });
}

#[test]
fn an_input_is_sent_only_when_it_changes() {
    let (mut session, mut wire) = placed(Joined::Seat(3));
    assert_eq!(*session.state(), SessionState::Riding { seat: 3 });
    let right = held(RIGHT);
    session.update(&mut wire, &right);
    assert_eq!(wire.sent(), [ClientMsg::Input(right.clone())]);
    // The same set for a second: only a sign of life at its end.
    for _ in 1..Dots::STEPS_PER_SECOND {
        session.update(&mut wire, &right);
        assert_eq!(wire.sent(), []);
    }
    session.update(&mut wire, &right);
    assert_eq!(wire.sent(), [ClientMsg::Alive]);
    let up = SeatInput::new(vec![UP], vec![UP], vec![RIGHT]);
    session.update(&mut wire, &up);
    assert_eq!(wire.sent(), [ClientMsg::Input(up)]);
}

#[test]
fn a_watcher_sends_no_input_and_its_held_set_once_it_is_seated() {
    let (mut session, mut wire) = placed(Joined::Watching);
    assert_eq!(*session.state(), SessionState::Watching);
    let right = held(RIGHT);
    session.update(&mut wire, &right);
    assert_eq!(wire.sent(), []);
    wire.frame(&Frame::Roster {
        place: Joined::Seat(2),
        roster: session.roster().clone(),
    });
    session.update(&mut wire, &right);
    assert_eq!(*session.state(), SessionState::Riding { seat: 2 });
    assert_eq!(wire.sent(), [ClientMsg::Input(right)]);
}

#[test]
fn what_a_full_transport_refused_goes_later_in_order() {
    let (mut session, mut wire) = placed(Joined::Seat(0));
    wire.full = true;
    let (right, out) = (held(RIGHT), held(OUT));
    session.update(&mut wire, &right);
    session.update(&mut wire, &out);
    assert_eq!(wire.sent(), []);
    wire.full = false;
    session.update(&mut wire, &out);
    assert_eq!(
        wire.sent(),
        [ClientMsg::Input(right), ClientMsg::Input(out)]
    );
}

#[test]
fn a_sim_that_differs_is_resynced_and_the_last_time_of_a_round_warns() {
    let (mut session, mut wire) = placed(Joined::Seat(0));
    for resync in 1..=CATCH_UPS {
        // Two steps wait, and the first's hash is another sim's.
        wire.frame(&step(1, Some(0)));
        wire.frame(&step(2, None));
        idle(&mut session, &mut wire);
        assert_eq!(wire.sent(), [ClientMsg::Resync]);
        let last = resync == CATCH_UPS;
        let warning = last.then_some(&SessionWarning::Desynced);
        assert_eq!(session.warning(), warning);
        wire.frame(&joined(Joined::Seat(0), 0));
        idle(&mut session, &mut wire);
        assert_eq!(session.warning(), None);
        assert_eq!(*session.state(), SessionState::Riding { seat: 0 });
    }
}

#[test]
fn every_end_keeps_the_last_sim_and_sends_nothing_more() {
    let server = SERVER;
    let gone = |reason| NetEvent::Disconnected {
        peer: server,
        reason,
    };
    let message = |bytes| NetEvent::Message {
        peer: server,
        channel: Channel::Reliable,
        bytes,
    };
    let other = Refusal::OtherBuild {
        theirs: Made::new("another build", ContentHash(1)),
    };
    let refused = Frame::Refused { why: other.clone() };
    let ends = [
        (
            gone(DisconnectReason::TimedOut),
            SessionState::Lost(Lost::Link(DisconnectReason::TimedOut)),
        ),
        (
            message(Frame::Closing.encode()),
            SessionState::Lost(Lost::Closing),
        ),
        (
            message(vec![0x7F]),
            SessionState::Lost(Lost::Broken(WireError::UnknownTag(0x7F))),
        ),
        (message(refused.encode()), SessionState::Refused(other)),
    ];
    for (event, state) in ends {
        let (mut session, mut wire) = placed(Joined::Seat(0));
        let before = sim(&session);
        wire.events.push(event);
        // What follows the end is not read, the link's close included.
        wire.events.push(gone(DisconnectReason::Closed));
        for _ in 0..2 * Dots::STEPS_PER_SECOND {
            session.update(&mut wire, &held(RIGHT));
            assert_eq!(*session.state(), state);
            assert_eq!(session.events(), []);
        }
        session.leave(&mut wire);
        assert_eq!(*session.state(), state);
        assert!(session.state().is_over());
        assert_eq!(wire.sent(), []);
        assert_eq!(sim(&session), before);
    }
}

#[test]
fn a_link_that_never_opens_is_lost_with_the_transports_reason() {
    let (mut session, mut wire) = (RoomSession::new(Dots), Wire::default());
    let reason = DisconnectReason::Refused;
    wire.events.push(NetEvent::Disconnected {
        peer: SERVER,
        reason: reason.clone(),
    });
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Lost(Lost::Link(reason)));
    assert_eq!(wire.sent(), []);
}

#[test]
fn leaving_sends_leave_once_and_ends_the_session() {
    let (mut session, mut wire) = placed(Joined::Seat(0));
    session.leave(&mut wire);
    session.leave(&mut wire);
    idle(&mut session, &mut wire);
    assert_eq!(wire.sent(), [ClientMsg::Leave]);
    assert_eq!(*session.state(), SessionState::Left);
}

#[test]
fn a_steps_events_are_read_once() {
    let (mut session, mut wire) = placed(Joined::Seat(0));
    let out = SeatInput::new(vec![OUT], vec![], vec![]);
    wire.frame(&Frame::Step {
        step: 1,
        inputs: shuyi_core::tick::TickInput::one(out),
        hash: None,
    });
    wire.frame(&step(2, None));
    idle(&mut session, &mut wire);
    assert_eq!(session.events(), [crate::room::testing::DotEvent::Out(0)]);
    idle(&mut session, &mut wire);
    assert_eq!(session.events(), []);
}

#[test]
fn an_update_that_ends_the_session_leaves_no_events_to_play_again() {
    let (mut session, mut wire) = placed(Joined::Seat(0));
    wire.frame(&Frame::Step {
        step: 1,
        inputs: shuyi_core::tick::TickInput::one(SeatInput::new(vec![OUT], vec![], vec![])),
        hash: None,
    });
    wire.frame(&step(2, None));
    idle(&mut session, &mut wire);
    assert_eq!(session.events().len(), 1);
    wire.frame(&Frame::Closing);
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Lost(Lost::Closing));
    assert_eq!(session.events(), []);
}

#[test]
fn a_second_welcome_asks_for_no_second_room() {
    let (mut session, mut wire) = placed(Joined::Seat(4));
    wire.frame(&Frame::Welcome);
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Riding { seat: 4 });
    assert_eq!(wire.sent(), []);
}

#[test]
fn the_seats_the_wins_and_the_last_winner_are_the_rooms() {
    let (mut session, mut wire) = finding();
    let mut roster = Roster {
        seats: vec![SeatKind::Bot; Dots::SEATS],
    };
    roster.seats[3] = SeatKind::Human;
    let mut wins = vec![0; Dots::SEATS];
    wins[1] = 2;
    wire.frame(&Frame::Joined {
        place: Joined::Seat(3),
        roster: roster.clone(),
        round_start: RoundStart {
            round: 6,
            seed: 5,
            wins: wins.clone(),
        },
        steps: Vec::new(),
    });
    idle(&mut session, &mut wire);
    assert_eq!(session.roster(), &roster);
    assert_eq!(session.wins(), wins);
    assert_eq!(session.round(), 6);
    assert_eq!(session.last_winner(), None);
    wins[3] = 1;
    wire.frame(&Frame::RoundOver {
        winner: Some(3),
        wins: wins.clone(),
    });
    idle(&mut session, &mut wire);
    assert_eq!(session.wins(), wins);
    assert_eq!(session.last_winner(), Some(RoundEnd::Won(3)));
}

/// Dots' pause and five seconds of its steps.
const SILENCE: u32 = 3 + 5 * 15;

/// Updates until the session is lost to silence, at the `SILENCE`-th with
/// nothing from the server, `already` of them past.
fn falls_silent(session: &mut RoomSession<Dots>, wire: &mut Wire, already: u32) {
    let before = session.state().clone();
    for n in already + 1..SILENCE {
        idle(session, wire);
        assert_eq!(*session.state(), before, "step {n}");
    }
    wire.sent();
    idle(session, wire);
    assert_eq!(*session.state(), SessionState::Lost(Lost::Silent));
    assert_eq!(wire.sent(), []);
}

#[test]
fn a_hello_or_a_play_with_no_answer_is_lost_and_each_waits_its_own_time() {
    let (mut session, mut wire) = (RoomSession::new(Dots), Wire::default());
    wire.events.push(NetEvent::Connected(SERVER));
    idle(&mut session, &mut wire);
    falls_silent(&mut session, &mut wire, 1);

    let (mut session, mut wire) = (RoomSession::new(Dots), Wire::default());
    wire.events.push(NetEvent::Connected(SERVER));
    for _ in 1..SILENCE {
        idle(&mut session, &mut wire);
    }
    // Welcomed at the last step: the `Play` has all its time.
    wire.frame(&Frame::Welcome);
    idle(&mut session, &mut wire);
    falls_silent(&mut session, &mut wire, 1);
}

#[test]
fn a_busy_wait_longer_than_the_silence_is_no_silence() {
    let (mut session, mut wire) = finding();
    wire.frame(&Frame::Refused {
        why: Refusal::Busy { retry_after_s: 20 },
    });
    for _ in 0..20 * Dots::STEPS_PER_SECOND {
        idle(&mut session, &mut wire);
        assert!(matches!(session.state(), SessionState::Busy { .. }));
    }
    idle(&mut session, &mut wire);
    assert_eq!(*session.state(), SessionState::Finding);
    falls_silent(&mut session, &mut wire, 1);
}

#[test]
fn a_silent_room_is_lost_riding_or_watching_and_its_last_sim_stays() {
    for place in [Joined::Seat(2), Joined::Watching] {
        let (mut session, mut wire) = placed(place);
        let before = sim(&session);
        falls_silent(&mut session, &mut wire, 1);
        assert_eq!(sim(&session), before);
        // Over: a frame that comes late changes nothing.
        wire.frame(&joined(place, 4));
        idle(&mut session, &mut wire);
        assert_eq!(*session.state(), SessionState::Lost(Lost::Silent));
        assert_eq!(sim(&session), before);
    }
}
