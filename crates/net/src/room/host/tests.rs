use shuyi_core::SimRng;
use shuyi_core::tick::{ActionId, SeatInput, TickInput, TickSim};

use super::{Outbox, Room};
use crate::PeerId;
use crate::room::testing::{DOWN, Dots, DotsSim, LEFT, OUT, RIGHT, UP};
use crate::room::wire::{ClientMsg, Frame, RoundStart};
use crate::room::{CATCH_UPS, Full, HASH_EVERY, Joined, RoomGame, Seat, SeatKind};

/// The steps of silence after which a seat is the bot's.
const SILENCE: u32 = 5 * Dots::STEPS_PER_SECOND;

/// A press of `action`, held.
fn press(action: ActionId) -> SeatInput {
    SeatInput::new(vec![action], vec![action], vec![])
}

/// Steps `room` once and gives what it wrote.
fn step(room: &mut Room<Dots>) -> Outbox {
    let mut out = Outbox::new();
    room.step(&mut out);
    out
}

/// The frames of `out` that go to `peer`.
fn to(out: &Outbox, peer: PeerId) -> Vec<&Frame> {
    out.frames
        .iter()
        .filter(|(p, _)| *p == peer)
        .map(|(_, f)| f)
        .collect()
}

/// The inputs of the step frame of `out`, which every peer gets alike.
fn inputs(out: &Outbox) -> &TickInput {
    out.frames
        .iter()
        .find_map(|(_, frame)| match frame {
            Frame::Step { inputs, .. } => Some(inputs),
            _ => None,
        })
        .expect("a step frame")
}

/// A room whose seats are all `peers`', seated before its first step.
fn full_room(seed: u64) -> (Room<Dots>, Vec<PeerId>) {
    let mut room = Room::new(Dots, seed);
    let peers: Vec<PeerId> = (1..=8).map(PeerId).collect();
    for peer in &peers {
        assert!(matches!(room.join(*peer), Ok(Joined::Seat(_))));
    }
    (room, peers)
}

/// The sim a catch-up builds: the round's start, then each step.
fn replay(start: &RoundStart, steps: &[TickInput]) -> DotsSim {
    let mut sim = Dots.new_round(start.seed, start.round);
    for inputs in steps {
        sim.step(inputs);
    }
    sim
}

#[test]
fn a_join_takes_the_lowest_bot_seat_whose_rider_is_alive() {
    let (mut room, peers) = full_room(1);
    // Seats 0 and 3 go out, then their players leave.
    room.receive(peers[0], ClientMsg::Input(press(OUT)));
    room.receive(peers[3], ClientMsg::Input(press(OUT)));
    step(&mut room);
    room.leave(peers[0]);
    room.leave(peers[3]);
    room.leave(peers[5]);
    assert_eq!(room.join(PeerId(20)), Ok(Joined::Seat(5)));
    // No bot seat is alive now: the next joiner watches.
    assert_eq!(room.join(PeerId(21)), Ok(Joined::Watching));
    assert_eq!(room.stats().watchers, 1);
    // A peer already in gets its place back, and nothing changes.
    assert_eq!(room.join(PeerId(20)), Ok(Joined::Seat(5)));
    assert_eq!(room.join(PeerId(21)), Ok(Joined::Watching));
    assert_eq!(room.stats().watchers, 1);
    assert_eq!(room.place(PeerId(22)), None);
}

/// A round of `players` players in the first seats, who keep talking,
/// stepped until every bot's dot is out: then a joiner can only watch.
fn bots_out(seed: u64, players: u32) -> (Room<Dots>, Vec<PeerId>) {
    let mut room = Room::new(Dots, seed);
    let peers: Vec<PeerId> = (1..=players).map(PeerId).collect();
    for peer in &peers {
        assert!(matches!(room.join(*peer), Ok(Joined::Seat(_))));
    }
    let bots = peers.len()..Dots::SEATS;
    let any_bot_in =
        |room: &Room<Dots>| bots.clone().any(|seat| Dots::seat_alive(room.sim(), seat));
    for _ in 0..Dots::MAX_ROUND_STEPS {
        if !any_bot_in(&room) {
            break;
        }
        for peer in &peers {
            room.receive(*peer, ClientMsg::Alive);
        }
        step(&mut room);
    }
    assert!(!any_bot_in(&room));
    assert_eq!(room.stats().round, 1);
    (room, peers)
}

#[test]
fn a_watcher_is_seated_when_the_next_round_starts() {
    let (mut room, peers) = full_room(2);
    // All but seat 7 go out: seat 7 wins at this step.
    for peer in &peers[..7] {
        room.receive(*peer, ClientMsg::Input(press(OUT)));
    }
    let out = step(&mut room);
    assert!(to(&out, peers[7]).contains(&&Frame::RoundOver {
        winner: Some(7),
        wins: vec![0, 0, 0, 0, 0, 0, 0, 1],
    }));
    // Between rounds, seat 1's player leaves; its dot is out, so a joiner
    // watches.
    room.leave(peers[1]);
    assert_eq!(room.join(PeerId(30)), Ok(Joined::Watching));
    let mut seated = None;
    for _ in 0..=Dots::PAUSE_STEPS {
        let out = step(&mut room);
        for frame in to(&out, PeerId(30)) {
            if let Frame::Roster { place, roster } = frame {
                seated = Some(*place);
                assert_eq!(roster.seats[1], SeatKind::Human);
            }
        }
    }
    assert_eq!(seated, Some(Joined::Seat(1)));
    assert_eq!(room.place(PeerId(30)), Some(Joined::Seat(1)));
    assert_eq!(room.stats().watchers, 0);
}

#[test]
fn a_room_of_players_and_watchers_is_full() {
    let (mut room, _) = bots_out(3, 7);
    assert_eq!(room.join(PeerId(20)), Ok(Joined::Watching));
    assert_eq!(room.join(PeerId(21)), Err(Full));
    assert_eq!(
        Full.to_string(),
        "the room is full: players hold every seat"
    );
}

#[test]
fn a_leave_makes_the_seat_the_bots_at_the_next_step() {
    let (mut room, peers) = full_room(4);
    room.receive(peers[2], ClientMsg::Input(press(UP)));
    let out = step(&mut room);
    assert_eq!(inputs(&out).seats[2].held, [UP]);
    room.leave(peers[2]);
    assert_eq!(room.seats()[2], Seat::Bot);
    let out = step(&mut room);
    // The bot holds nothing, and the peer is sent nothing more.
    assert_eq!(inputs(&out).seats[2].held, []);
    assert_eq!(to(&out, peers[2]).len(), 0);
    assert!(to(&out, peers[0]).iter().any(|f| matches!(
        f,
        Frame::Roster { roster, .. } if roster.seats[2] == SeatKind::Bot
    )));
    assert_eq!(out.drop, []);
}

#[test]
fn a_leave_before_the_step_keeps_the_others_catch_ups() {
    let mut room = Room::new(Dots, 22);
    room.join(PeerId(1)).expect("a seat");
    room.join(PeerId(2)).expect("a seat");
    room.leave(PeerId(2));
    let out = step(&mut room);
    assert!(matches!(
        to(&out, PeerId(1))[..],
        [Frame::Joined { .. }, Frame::Step { .. }]
    ));
    assert_eq!(to(&out, PeerId(2)).len(), 0);
}

#[test]
fn five_seconds_of_silence_make_the_seat_the_bots_and_drop_the_peer() {
    let (mut room, peers) = full_room(5);
    for n in 1..=SILENCE {
        // Every peer but seat 0's keeps talking.
        for peer in &peers[1..] {
            room.receive(*peer, ClientMsg::Alive);
        }
        let out = step(&mut room);
        assert_eq!(room.seats()[0], Seat::Human(peers[0]), "step {n}");
        assert_eq!(out.drop, []);
    }
    let out = step(&mut room);
    assert_eq!(out.drop, [peers[0]]);
    assert_eq!(room.seats()[0], Seat::Bot);
    assert_eq!(to(&out, peers[0]).len(), 0);
    assert_eq!(room.stats().humans, 7);
}

#[test]
fn an_input_or_an_alive_keeps_a_seat() {
    let (mut room, peers) = full_room(6);
    for n in 0..3 * SILENCE {
        for (seat, peer) in peers.iter().enumerate() {
            if n % SILENCE == SILENCE - 1 {
                let msg = if seat % 2 == 0 {
                    ClientMsg::Alive
                } else {
                    ClientMsg::Input(SeatInput::default())
                };
                room.receive(*peer, msg);
            }
        }
        assert_eq!(step(&mut room).drop, []);
    }
    assert_eq!(room.stats().humans, 8);
}

#[test]
fn a_silent_watcher_is_dropped_too() {
    let (mut room, peers) = bots_out(7, 7);
    assert_eq!(room.join(PeerId(40)), Ok(Joined::Watching));
    room.leave(PeerId(40));
    assert_eq!(room.stats().watchers, 0);
    assert_eq!(room.join(PeerId(41)), Ok(Joined::Watching));
    let mut dropped = Vec::new();
    for n in 0..=SILENCE {
        for peer in &peers {
            room.receive(*peer, ClientMsg::Alive);
        }
        let out = step(&mut room);
        if n < SILENCE {
            assert_eq!(room.place(PeerId(41)), Some(Joined::Watching));
        }
        dropped.extend(out.drop);
    }
    assert_eq!(dropped, [PeerId(41)]);
    assert_eq!(room.place(PeerId(41)), None);
}

#[test]
fn one_watchers_messages_and_leave_touch_no_other_watcher() {
    let (mut room, peers) = bots_out(17, 6);
    let (talker, silent) = (PeerId(50), PeerId(51));
    for peer in [talker, silent] {
        assert_eq!(room.join(peer), Ok(Joined::Watching));
    }
    for n in 1..=SILENCE {
        for peer in peers.iter().chain([&talker]) {
            room.receive(*peer, ClientMsg::Alive);
        }
        let out = step(&mut room);
        assert_eq!(out.drop, [], "step {n}");
    }
    // The talker asks for a catch-up at the step the silent one goes.
    room.receive(talker, ClientMsg::Resync);
    let out = step(&mut room);
    assert_eq!(out.drop, [silent]);
    assert!(matches!(
        to(&out, talker)[..],
        [Frame::Joined { .. }, Frame::Step { .. }]
    ));
    assert_eq!(room.place(talker), Some(Joined::Watching));
    // A newcomer watches beside the talker, and the talker's leave is its
    // own.
    assert_eq!(room.join(PeerId(52)), Ok(Joined::Watching));
    room.leave(talker);
    assert_eq!(room.place(talker), None);
    assert_eq!(room.place(PeerId(52)), Some(Joined::Watching));
}

#[test]
fn a_watchers_silence_counts_on_into_its_seat() {
    let (mut room, peers) = bots_out(18, 7);
    let watcher = PeerId(60);
    assert_eq!(room.join(watcher), Ok(Joined::Watching));
    let mut seated_at = None;
    for n in 1..=SILENCE + 1 {
        // At step 10, all but seat 6 go out, and the round ends.
        for (seat, peer) in peers.iter().enumerate() {
            let msg = if n == 10 && seat < 6 {
                ClientMsg::Input(press(OUT))
            } else {
                ClientMsg::Alive
            };
            room.receive(*peer, msg);
        }
        let out = step(&mut room);
        if seated_at.is_none() && room.place(watcher) == Some(Joined::Seat(7)) {
            seated_at = Some(n);
        }
        let dropped = n == SILENCE + 1;
        assert_eq!(
            out.drop,
            if dropped { vec![watcher] } else { vec![] },
            "step {n}"
        );
    }
    // Seated when the next round began, then let go five seconds after it
    // last spoke, as a watcher.
    assert_eq!(seated_at, Some(10 + Dots::PAUSE_STEPS + 1));
    assert_eq!(room.place(watcher), None);
}

#[test]
fn a_rounds_seed_is_two_draws_of_the_rooms_rng_the_high_half_first() {
    let mut rng = SimRng::new(19);
    let high = u64::from(rng.next_u32());
    let low = u64::from(rng.next_u32());
    let mut room = Room::new(Dots, 19);
    room.join(PeerId(1)).expect("a seat");
    let out = step(&mut room);
    let Frame::Joined { round_start, .. } = &out.frames[0].1 else {
        panic!("a catch-up first");
    };
    assert_eq!(round_start.seed, high * (1 << 32) + low);
    assert_eq!(round_start.round, 1);
}

#[test]
fn clearing_an_outbox_forgets_its_frames_and_drops() {
    let (mut room, _) = full_room(20);
    let mut out = Outbox::new();
    for _ in 0..=SILENCE {
        room.step(&mut out);
    }
    assert!(out.frames.len() > 8);
    assert_eq!(out.drop.len(), 8);
    out.clear();
    assert_eq!(out, Outbox::new());
}

/// Dots, but its rounds say a seat past its seats won.
struct Stray;

impl RoomGame for Stray {
    type Sim = DotsSim;
    const SEATS: usize = Dots::SEATS;
    const STEPS_PER_SECOND: u32 = Dots::STEPS_PER_SECOND;
    const MAX_ROUND_STEPS: u32 = Dots::MAX_ROUND_STEPS;
    const PAUSE_STEPS: u32 = Dots::PAUSE_STEPS;

    fn made(&self) -> shuyi_core::Made {
        Dots.made()
    }

    fn new_round(&self, seed: u64, round: u32) -> DotsSim {
        Dots.new_round(seed, round)
    }

    fn round_winner(_sim: &DotsSim) -> crate::room::RoundEnd {
        crate::room::RoundEnd::Won(Dots::SEATS)
    }

    fn seat_alive(sim: &DotsSim, seat: usize) -> bool {
        Dots::seat_alive(sim, seat)
    }

    fn bot_input(sim: &DotsSim, seat: usize, rng: &mut SimRng) -> SeatInput {
        Dots::bot_input(sim, seat, rng)
    }
}

#[test]
fn a_winner_past_the_seats_ends_the_round_as_a_draw() {
    let mut room = Room::new(Stray, 21);
    room.join(PeerId(1)).expect("a seat");
    let mut out = Outbox::new();
    room.step(&mut out);
    assert_eq!(
        out.frames.last(),
        Some(&(
            PeerId(1),
            Frame::RoundOver {
                winner: None,
                wins: vec![0; 8],
            }
        ))
    );
    assert_eq!(room.wins(), [0; 8]);
}

#[test]
fn two_quick_presses_between_two_steps_are_played_on_two_steps() {
    let (mut room, peers) = full_room(8);
    room.receive(peers[4], ClientMsg::Input(press(UP)));
    room.receive(
        peers[4],
        ClientMsg::Input(SeatInput::new(vec![RIGHT], vec![RIGHT], vec![UP])),
    );
    // A third edge waits for no step: two at most.
    room.receive(
        peers[4],
        ClientMsg::Input(SeatInput::new(vec![], vec![], vec![RIGHT])),
    );
    let first = step(&mut room);
    let second = step(&mut room);
    let third = step(&mut room);
    let seat = |out: &Outbox| inputs(out).seats[4].clone();
    // The last held set counts on every step.
    assert_eq!(seat(&first), SeatInput::new(vec![UP], vec![], vec![]));
    assert_eq!(seat(&second), SeatInput::new(vec![RIGHT], vec![], vec![UP]));
    assert_eq!(seat(&third), SeatInput::default());
    assert_eq!(room.sim().dots[4].heading, 1);
}

#[test]
fn an_input_from_a_watcher_or_a_stranger_is_ignored() {
    let (mut room, _) = bots_out(9, 7);
    let (mut twin, _) = bots_out(9, 7);
    for room in [&mut room, &mut twin] {
        assert_eq!(room.join(PeerId(60)), Ok(Joined::Watching));
    }
    room.receive(PeerId(60), ClientMsg::Input(press(OUT)));
    room.receive(PeerId(77), ClientMsg::Input(press(OUT)));
    room.receive(PeerId(77), ClientMsg::Resync);
    let out = step(&mut room);
    assert_eq!(out, step(&mut twin));
    assert!(out.frames.iter().all(|(p, _)| *p != PeerId(77)));
}

#[test]
fn every_fifteenth_step_carries_the_sims_hash() {
    let (mut room, peers) = full_room(10);
    for n in 1..=45_u32 {
        let out = step(&mut room);
        let steps: Vec<_> = to(&out, peers[0])
            .into_iter()
            .filter_map(|frame| match frame {
                Frame::Step { step, hash, .. } => Some((*step, *hash)),
                _ => None,
            })
            .collect();
        let expected = n
            .is_multiple_of(HASH_EVERY)
            .then(|| room.sim().hash().unwrap().0);
        assert_eq!(steps, [(n, expected)]);
    }
}

#[test]
fn rounds_restart_after_the_pause_with_wins_counted() {
    let (mut room, peers) = full_room(11);
    for round in 1..=3_u32 {
        // Seat `round` wins: every other seat goes out.
        let winner = usize::try_from(round).expect("a seat");
        for (seat, peer) in peers.iter().enumerate() {
            if seat == winner {
                room.receive(*peer, ClientMsg::Alive);
            } else {
                room.receive(*peer, ClientMsg::Input(press(OUT)));
            }
        }
        let out = step(&mut room);
        let wins: Vec<u32> = (0..8)
            .map(|seat| u32::from(seat <= winner && seat > 0))
            .collect();
        assert_eq!(
            to(&out, peers[0]).last(),
            Some(&&Frame::RoundOver {
                winner: Some(winner),
                wins: wins.clone(),
            })
        );
        for _ in 0..Dots::PAUSE_STEPS {
            assert_eq!(step(&mut room).frames, []);
        }
        let out = step(&mut room);
        let frames = to(&out, peers[0]);
        let Frame::RoundStart(start) = frames[0] else {
            panic!("the round's start first: {frames:?}");
        };
        assert_eq!((start.round, &start.wins), (round + 1, &wins));
        assert!(matches!(frames[1], Frame::Step { step: 1, .. }));
        assert_eq!(room.stats().round, round + 1);
        assert_eq!(room.sim(), &{
            let mut sim = Dots.new_round(start.seed, start.round);
            sim.step(inputs(&out));
            sim
        });
    }
}

#[test]
fn a_round_at_its_longest_ends_as_a_draw() {
    let (mut room, peers) = full_room(12);
    for n in 1..=Dots::MAX_ROUND_STEPS {
        for peer in &peers {
            room.receive(*peer, ClientMsg::Alive);
        }
        let out = step(&mut room);
        let over = to(&out, peers[0])
            .into_iter()
            .any(|f| matches!(f, Frame::RoundOver { .. }));
        assert_eq!(over, n == Dots::MAX_ROUND_STEPS, "step {n}");
    }
    assert_eq!(room.wins(), [0; 8]);
    assert_eq!(room.stats().step, Dots::MAX_ROUND_STEPS);
}

#[test]
fn a_joiner_mid_round_gets_a_catch_up_that_reaches_the_rooms_sim() {
    let mut room = Room::new(Dots, 13);
    for _ in 0..20 {
        step(&mut room);
    }
    let seat = room.join(PeerId(50)).expect("a place");
    let out = step(&mut room);
    let frames = to(&out, PeerId(50));
    let Frame::Joined {
        place,
        round_start,
        steps,
        roster,
    } = frames[0]
    else {
        panic!("the catch-up first: {frames:?}");
    };
    assert_eq!(*place, seat);
    assert_eq!(steps.len(), 20);
    assert_eq!(roster.humans(), usize::from(seat != Joined::Watching));
    let mut sim = replay(round_start, steps);
    sim.step(inputs(&out));
    assert_eq!(&sim, room.sim());
    // A resync is sent the same, once HASH_EVERY steps have run since the
    // join's: two asked at once are one.
    room.receive(PeerId(50), ClientMsg::Resync);
    room.receive(PeerId(50), ClientMsg::Resync);
    for _ in 1..HASH_EVERY {
        room.receive(PeerId(50), ClientMsg::Alive);
        let out = step(&mut room);
        assert!(matches!(to(&out, PeerId(50))[..], [Frame::Step { .. }]));
    }
    let out = step(&mut room);
    let frames = to(&out, PeerId(50));
    assert_eq!(frames.len(), 2);
    let Frame::Joined {
        round_start, steps, ..
    } = frames[0]
    else {
        panic!("a catch-up: {frames:?}");
    };
    assert_eq!(
        steps.len(),
        20 + usize::try_from(HASH_EVERY).expect("a count")
    );
    assert_eq!(room.stats().catch_ups, 2);
    let mut sim = replay(round_start, steps);
    sim.step(inputs(&out));
    assert_eq!(&sim, room.sim());
}

#[test]
fn a_catch_up_never_holds_more_than_a_rounds_steps() {
    let (mut room, peers) = full_room(14);
    let mut longest = 0;
    for n in 0..2 * (Dots::MAX_ROUND_STEPS + Dots::PAUSE_STEPS) {
        for peer in &peers {
            room.receive(*peer, ClientMsg::Alive);
        }
        if n % 150 == 0 {
            room.receive(peers[0], ClientMsg::Resync);
        }
        for (_, frame) in &step(&mut room).frames {
            if let Frame::Joined { steps, .. } = frame {
                longest = longest.max(steps.len());
            }
        }
    }
    assert!(longest > 0);
    assert!(longest <= usize::try_from(Dots::MAX_ROUND_STEPS).expect("a count"));
}

#[test]
fn stats_count_the_room() {
    let mut room = Room::new(Dots, 15);
    assert_eq!(
        (room.stats().humans, room.stats().bots, room.stats().round),
        (0, 8, 1)
    );
    room.join(PeerId(1)).expect("a seat");
    room.join(PeerId(2)).expect("a seat");
    step(&mut room);
    let stats = room.stats();
    assert_eq!((stats.humans, stats.bots, stats.watchers), (2, 6, 0));
    assert_eq!(stats.step, 1);
    assert_eq!(room.game(), &Dots);
}

/// Seeded churn: peers join, leave, talk, resync and fall silent while the
/// room steps through rounds, and the room's books stay straight.
#[test]
fn churn_keeps_the_seats_straight() {
    let mut rng = SimRng::new(2614);
    let mut room = Room::new(Dots, 16);
    for _ in 0..20_000 {
        let peer = PeerId(rng.roll_below(14));
        match rng.roll_below(8) {
            0 | 1 => {
                let before = room.place(peer);
                if let Ok(place) = room.join(peer) {
                    assert!(before.is_none_or(|b| b == place));
                } else {
                    assert_eq!(before, None);
                    let counts = room.stats();
                    assert_eq!(counts.humans + counts.watchers, Dots::SEATS);
                }
            }
            2 => room.leave(peer),
            3 => room.receive(peer, ClientMsg::Leave),
            4 => room.receive(peer, ClientMsg::Resync),
            5 => room.receive(peer, ClientMsg::Input(press(OUT))),
            _ => {
                let out = step(&mut room);
                for (to, frame) in &out.frames {
                    assert!(room.place(*to).is_some(), "{to} is sent {frame:?}");
                    assert_eq!(Frame::decode::<Dots>(&frame.encode()).as_ref(), Ok(frame));
                }
                for dropped in &out.drop {
                    assert_eq!(room.place(*dropped), None);
                }
            }
        }
        let humans: Vec<PeerId> = room
            .seats()
            .iter()
            .filter_map(|s| match s {
                Seat::Human(p) => Some(*p),
                Seat::Bot => None,
            })
            .collect();
        let counts = room.stats();
        assert_eq!(counts.humans, humans.len());
        assert_eq!(counts.humans + counts.bots, Dots::SEATS);
        assert!(counts.humans + counts.watchers <= Dots::SEATS);
        // A peer holds one seat or one watching place, at most.
        for p in (0..14).map(PeerId) {
            let seats = humans.iter().filter(|h| **h == p).count();
            let watching = room.watchers.iter().filter(|(w, _)| *w == p).count();
            assert!(
                seats + watching <= 1,
                "{p}: {seats} seats, {watching} places"
            );
        }
    }
}

/// Asks a catch-up for `peer` and steps `room`, every one of `peers` kept
/// alive, until it is sent: the steps that took.
fn catch_up(room: &mut Room<Dots>, peers: &[PeerId], peer: PeerId) -> u32 {
    room.receive(peer, ClientMsg::Resync);
    for n in 1..=HASH_EVERY {
        for p in peers {
            room.receive(*p, ClientMsg::Alive);
        }
        let out = step(room);
        if to(&out, peer)
            .iter()
            .any(|frame| matches!(frame, Frame::Joined { .. }))
        {
            return n;
        }
    }
    panic!("no catch-up within HASH_EVERY steps");
}

#[test]
fn a_resync_every_step_gets_a_catch_up_every_hash_every_steps_then_is_let_go() {
    let (mut room, peers) = full_room(30);
    let asker = peers[0];
    let mut sent = Vec::new();
    let mut let_go = Vec::new();
    for n in 1..=300_u32 {
        room.receive(asker, ClientMsg::Resync);
        for peer in &peers {
            room.receive(*peer, ClientMsg::Alive);
        }
        let out = step(&mut room);
        if to(&out, asker)
            .iter()
            .any(|frame| matches!(frame, Frame::Joined { .. }))
        {
            sent.push(n);
        }
        if out.drop.contains(&asker) {
            let_go.push(n);
        }
    }
    // The join's, then one every HASH_EVERY steps, CATCH_UPS of them.
    let want: Vec<u32> = (0..=CATCH_UPS).map(|k| 1 + k * HASH_EVERY).collect();
    assert_eq!(sent, want);
    // The resync after the last catch-up is the one past CATCH_UPS: the
    // peer goes at the next step.
    assert_eq!(let_go, [want[want.len() - 1] + 1]);
    assert_eq!(room.place(asker), None);
    assert_eq!(room.seats()[0], Seat::Bot);
    assert_eq!(room.desynced, 1);
    let stats = room.stats();
    assert_eq!((stats.humans, stats.catch_ups), (7, 8 + CATCH_UPS));
}

#[test]
fn a_resync_counts_in_the_round_it_arrives_in_and_a_peer_back_starts_afresh() {
    let (mut room, peers) = full_room(31);
    let asker = peers[0];
    step(&mut room);
    for _ in 1..CATCH_UPS {
        assert!(catch_up(&mut room, &peers, asker) <= HASH_EVERY);
    }
    // The last of round 1 arrives as the round ends: every other seat
    // goes out.
    room.receive(asker, ClientMsg::Resync);
    for peer in &peers[1..] {
        room.receive(*peer, ClientMsg::Input(press(OUT)));
    }
    let mut steps = 0;
    let answered_in = loop {
        for peer in &peers {
            room.receive(*peer, ClientMsg::Alive);
        }
        let out = step(&mut room);
        if to(&out, asker)
            .iter()
            .any(|frame| matches!(frame, Frame::Joined { .. }))
        {
            break room.stats();
        }
        steps += 1;
        assert!(steps < HASH_EVERY, "a catch-up within HASH_EVERY steps");
    };
    // Sent in round 2, counted in round 1: round 2 takes CATCH_UPS more.
    assert_eq!((answered_in.round, answered_in.catch_ups), (2, 1));
    for _ in 0..CATCH_UPS {
        catch_up(&mut room, &peers, asker);
    }
    assert_eq!(room.place(asker), Some(Joined::Seat(0)));
    assert_eq!(room.stats().catch_ups, 1 + CATCH_UPS);
    room.receive(asker, ClientMsg::Resync);
    assert_eq!(step(&mut room).drop, [asker]);
    assert_eq!(room.desynced, 1);
    // Back, it starts afresh: its join's catch-up, then CATCH_UPS more.
    let place = room.join(asker).expect("its seat is the bot's");
    step(&mut room);
    for _ in 0..CATCH_UPS {
        catch_up(&mut room, &peers, asker);
    }
    assert_eq!(room.place(asker), Some(place));
    assert_eq!(room.desynced, 1);
}

#[test]
fn a_watchers_resyncs_are_bounded_too() {
    let (mut room, peers) = bots_out(32, 7);
    let watcher = PeerId(70);
    assert_eq!(room.join(watcher), Ok(Joined::Watching));
    let everyone: Vec<PeerId> = peers.iter().copied().chain([watcher]).collect();
    step(&mut room);
    for _ in 0..CATCH_UPS {
        catch_up(&mut room, &everyone, watcher);
    }
    room.receive(watcher, ClientMsg::Resync);
    assert_eq!(step(&mut room).drop, [watcher]);
    assert_eq!(room.place(watcher), None);
    assert_eq!(room.stats().watchers, 0);
}

/// `n`, an action id.
fn id(n: u16) -> ActionId {
    ActionId(n)
}

#[test]
fn a_held_set_of_ids_past_the_games_actions_keeps_only_its_actions_once_in_order() {
    let (mut room, peers) = full_room(31);
    // 250 ids: three of Dots' actions, one of them twice, among ids past
    // its last.
    let mut held: Vec<ActionId> = (Dots::ACTIONS..Dots::ACTIONS + 246).map(id).collect();
    held.insert(10, DOWN);
    held.insert(100, UP);
    held.insert(150, DOWN);
    held.insert(200, RIGHT);
    assert_eq!(held.len(), 250);
    room.receive(
        peers[2],
        ClientMsg::Input(SeatInput::new(vec![], held, vec![])),
    );
    for _ in 0..3 {
        let out = step(&mut room);
        let kept = SeatInput::new(vec![], vec![DOWN, UP, RIGHT], vec![]);
        assert_eq!(inputs(&out).seats[2], kept);
        // Every peer's step frame holds the kept set, and is short.
        let frames = to(&out, peers[0]);
        let bytes = frames.last().expect("a step frame").encode();
        assert!(bytes.len() < 64, "{} bytes", bytes.len());
    }
}

#[test]
fn ids_of_the_games_actions_pass_unchanged_repeats_aside() {
    let (mut room, peers) = full_room(32);
    let all: Vec<ActionId> = (0..Dots::ACTIONS).map(id).collect();
    let mut held = all.clone();
    held.extend(all.iter().rev());
    room.receive(
        peers[1],
        ClientMsg::Input(SeatInput::new(
            vec![LEFT, LEFT, UP],
            held,
            vec![RIGHT, DOWN, RIGHT],
        )),
    );
    let out = step(&mut room);
    assert_eq!(
        inputs(&out).seats[1],
        SeatInput::new(vec![LEFT, UP], all, vec![RIGHT, DOWN])
    );
}

/// Dots, but its bots press, hold and release ids at and past its
/// actions with its own.
struct Wild;

impl RoomGame for Wild {
    type Sim = DotsSim;
    const SEATS: usize = Dots::SEATS;
    const STEPS_PER_SECOND: u32 = Dots::STEPS_PER_SECOND;
    const MAX_ROUND_STEPS: u32 = Dots::MAX_ROUND_STEPS;
    const PAUSE_STEPS: u32 = Dots::PAUSE_STEPS;
    const ACTIONS: u16 = Dots::ACTIONS;

    fn made(&self) -> shuyi_core::Made {
        Dots.made()
    }

    fn new_round(&self, seed: u64, round: u32) -> DotsSim {
        Dots.new_round(seed, round)
    }

    fn round_winner(sim: &DotsSim) -> crate::room::RoundEnd {
        Dots::round_winner(sim)
    }

    fn seat_alive(sim: &DotsSim, seat: usize) -> bool {
        Dots::seat_alive(sim, seat)
    }

    fn bot_input(_sim: &DotsSim, _seat: usize, _rng: &mut SimRng) -> SeatInput {
        let at = id(Dots::ACTIONS);
        SeatInput::new(
            vec![at, RIGHT, at],
            vec![UP, at, id(u16::MAX)],
            vec![id(Dots::ACTIONS + 1)],
        )
    }
}

#[test]
fn a_bots_input_is_stepped_and_sent_without_ids_past_the_games_actions() {
    let mut room = Room::new(Wild, 33);
    room.join(PeerId(1)).expect("a seat");
    let mut out = Outbox::new();
    room.step(&mut out);
    let Some((_, Frame::Joined { round_start, .. })) = out.frames.first() else {
        panic!("a catch-up first, not {:?}", out.frames.first());
    };
    let Some((_, Frame::Step { inputs, .. })) = out.frames.get(1) else {
        panic!("a step, not {:?}", out.frames.get(1));
    };
    let kept = SeatInput::new(vec![RIGHT], vec![UP], vec![]);
    assert!(inputs.seats[1..].iter().all(|seat| *seat == kept));
    // The room's sim stepped with what it sent.
    assert_eq!(
        room.sim(),
        &replay(round_start, core::slice::from_ref(inputs))
    );
}

/// A game of every id: the room keeps each list to its first 255.
struct Wide;

impl RoomGame for Wide {
    type Sim = DotsSim;
    const SEATS: usize = Dots::SEATS;
    const STEPS_PER_SECOND: u32 = Dots::STEPS_PER_SECOND;
    const MAX_ROUND_STEPS: u32 = Dots::MAX_ROUND_STEPS;
    const PAUSE_STEPS: u32 = Dots::PAUSE_STEPS;
    const ACTIONS: u16 = u16::MAX;

    fn made(&self) -> shuyi_core::Made {
        Dots.made()
    }

    fn new_round(&self, seed: u64, round: u32) -> DotsSim {
        Dots.new_round(seed, round)
    }

    fn round_winner(sim: &DotsSim) -> crate::room::RoundEnd {
        Dots::round_winner(sim)
    }

    fn seat_alive(sim: &DotsSim, seat: usize) -> bool {
        Dots::seat_alive(sim, seat)
    }

    fn bot_input(_sim: &DotsSim, _seat: usize, _rng: &mut SimRng) -> SeatInput {
        // Each id twice, then 300 more: the first 255 distinct are kept.
        let ids = (0..300).flat_map(|n| [id(n), id(n)]).collect();
        SeatInput::new(Vec::new(), ids, Vec::new())
    }
}

#[test]
fn a_list_of_more_than_255_of_the_games_actions_keeps_its_first_255() {
    let mut room = Room::new(Wide, 34);
    room.join(PeerId(1)).expect("a seat");
    let mut out = Outbox::new();
    room.step(&mut out);
    let Some((_, Frame::Step { inputs, .. })) = out.frames.get(1) else {
        panic!("a step, not {:?}", out.frames.get(1));
    };
    let first: Vec<ActionId> = (0..255).map(id).collect();
    assert_eq!(inputs.seats[1].held, first);
    // The frame's bytes say the same.
    let frame = &out.frames[1].1;
    assert_eq!(Frame::decode::<Wide>(&frame.encode()).as_ref(), Ok(frame));
}
