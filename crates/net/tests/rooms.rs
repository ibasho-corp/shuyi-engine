//! Rooms over the in-memory network: a host loop around a `Room` of
//! `Dots`, and `RoomClient`s that follow it under delays, loss,
//! duplicates and reordering, a joiner mid-round and a client whose
//! catch-up was spoiled on the way; then under stalls and cuts of their
//! links. And the bounds on catch-ups: a client that asks one every step,
//! one whose sim differs from the room's, and one that falls far behind.

use std::collections::BTreeMap;

use shuyi_core::tick::{ActionId, SeatInput, TickInput, TickSim};
use shuyi_core::{HashError, Made, SimRng, StateHash};
use shuyi_net::director::{Director, DirectorConfig};
use shuyi_net::room::testing::{DOWN, DotEvent, Dots, DotsSim, LEFT, OUT, RIGHT, UP};
use shuyi_net::room::wire::{ClientMsg, Frame};
use shuyi_net::room::{
    Advance, CATCH_UPS, FAR_BEHIND, HASH_EVERY, Joined, Outbox, Room, RoomClient, RoomGame,
    RoomSession, RoundEnd, Seat, SessionState, SessionWarning,
};
use shuyi_net::{
    Channel, DisconnectReason, Faults, MemoryEndpoint, MemoryNetwork, NetEvent, PeerId, Transport,
};

/// The room's sim's hash after each of its steps, by round and step.
type Hashes = BTreeMap<(u32, u32), StateHash>;

/// The server: a room and the loop around it.
struct Host {
    room: Room<Dots>,
    end: MemoryEndpoint,
    out: Outbox,
    hashes: Hashes,
    /// The links the network cut, as this end was told.
    cuts: u32,
}

impl Host {
    fn new(net: &mut MemoryNetwork, seed: u64) -> Self {
        Self {
            room: Room::new(Dots, seed),
            end: net.endpoint(),
            out: Outbox::new(),
            hashes: Hashes::new(),
            cuts: 0,
        }
    }

    /// One step of the server: what peers did, the room's step, and what
    /// it wrote sent on the reliable channel. A seat whose player's link
    /// was cut is the bot's at the step.
    fn tick(&mut self) {
        let mut cut_seats = Vec::new();
        let mut joined = Vec::new();
        for event in self.end.poll() {
            match event {
                NetEvent::Connected(peer) => {
                    let _ = self.room.join(peer);
                    joined.push(peer);
                }
                NetEvent::Message { peer, bytes, .. } => {
                    if let Ok(msg) = ClientMsg::decode(&bytes) {
                        self.room.receive(peer, msg);
                    }
                }
                NetEvent::Disconnected { peer, reason } => {
                    if matches!(reason, DisconnectReason::Error(_)) {
                        self.cuts += 1;
                        if let Some(seat) = self.room.place(peer).and_then(Joined::seat) {
                            cut_seats.push(seat);
                        }
                    }
                    self.room.leave(peer);
                }
                _ => {}
            }
        }
        self.out.clear();
        self.room.step(&mut self.out);
        for seat in cut_seats {
            let rider = self.room.seats()[seat];
            assert!(
                rider == Seat::Bot || joined.iter().any(|p| rider == Seat::Human(*p)),
                "seat {seat} of a cut link is the bot's at the step, not {rider:?}"
            );
        }
        for (peer, frame) in &self.out.frames {
            // A peer gone meanwhile leaves at the next poll.
            let _ = self.end.send(*peer, Channel::Reliable, &frame.encode());
        }
        for peer in &self.out.drop {
            self.end.disconnect(*peer);
        }
        let sim = self.room.sim();
        self.hashes.insert(
            (self.room.stats().round, sim.steps),
            sim.hash().unwrap_or_else(|e| panic!("{e}")),
        );
    }
}

/// A player: its end of the network, its client, and what it saw.
struct Player {
    end: MemoryEndpoint,
    server: PeerId,
    client: RoomClient<Dots>,
    /// Its presses.
    rng: SimRng,
    /// Whether to spoil the seed of the next catch-up it receives.
    spoil: bool,
    /// Its resyncs of both kinds, `Desynced` included.
    resyncs: u32,
    /// Each comparison of its sim with the room's, after an advance.
    equal: Vec<bool>,
    /// The most steps its client held waiting.
    most_behind: usize,
    /// Where each catch-up it received left its client: round and step.
    catch_ups: Vec<(u32, u32)>,
    /// The steps since its link was cut, while it is.
    cut: Option<u32>,
}

impl Player {
    fn new(net: &mut MemoryNetwork, server: PeerId, seed: u64) -> Self {
        let end = net.endpoint();
        net.connect(server, end.id());
        Self {
            end,
            server,
            client: RoomClient::new(Dots),
            rng: SimRng::new(seed),
            spoil: false,
            resyncs: 0,
            equal: Vec::new(),
            most_behind: 0,
            catch_ups: Vec::new(),
            cut: None,
        }
    }

    fn send(&mut self, bytes: &[u8]) {
        let _ = self.end.send(self.server, Channel::Reliable, bytes);
    }

    /// Hands the client each frame that arrived, and notes a cut link.
    fn receive(&mut self) {
        for event in self.end.poll() {
            let mut bytes = match event {
                NetEvent::Message { bytes, .. } => bytes,
                NetEvent::Disconnected { .. } => {
                    self.cut = Some(0);
                    continue;
                }
                _ => continue,
            };
            let catch_up = matches!(Frame::decode::<Dots>(&bytes), Ok(Frame::Joined { .. }));
            if catch_up && self.spoil {
                // The seed's first byte: after the tag, the place, the
                // roster's two bytes and the round.
                bytes[8] ^= 0xFF;
                self.spoil = false;
            }
            assert_eq!(self.client.on_frame(&bytes), Ok(()));
            if catch_up && let Some(sim) = self.client.sim() {
                self.catch_ups.push((self.client.round(), sim.steps));
            }
            self.most_behind = self.most_behind.max(self.client.steps_behind());
        }
    }

    /// The client's step: its advance, a resync sent, the player's input
    /// or an `Alive`, and its sim compared with the room's. What the
    /// advance gave.
    fn advance(&mut self, hashes: &Hashes) -> Advance {
        let advance = self.client.advance();
        match &advance {
            Advance::Resync(bytes) | Advance::Desynced(bytes) => {
                self.resyncs += 1;
                self.send(bytes);
            }
            Advance::Closed => panic!("no server closes here"),
            _ => {}
        }
        let input = self.press();
        if let Some(bytes) = self.client.input(&input) {
            self.send(&bytes);
        }
        if let Some(bytes) = self.client.alive() {
            self.send(&bytes);
        }
        if let Some(equal) = self.matches(hashes) {
            self.equal.push(equal);
        }
        advance
    }

    /// A turn now and then, and going out now and then.
    fn press(&mut self) -> SeatInput {
        let mut pressed = Vec::new();
        if self.rng.roll_below(8) == 0 {
            let turns: [ActionId; 4] = [UP, RIGHT, DOWN, LEFT];
            let turn = usize::try_from(self.rng.roll_below(4)).unwrap_or(0);
            pressed.push(turns[turn]);
        }
        if self.rng.roll_below(60) == 0 {
            pressed.push(OUT);
        }
        SeatInput::new(pressed, Vec::new(), Vec::new())
    }

    /// Whether the client's sim is the room's at the same step, when the
    /// room passed that step.
    fn matches(&self, hashes: &Hashes) -> Option<bool> {
        let sim = self.client.sim()?;
        let room = hashes.get(&(self.client.round(), sim.steps))?;
        Some(Ok(*room) == sim.hash())
    }
}

/// A network with delays of 1 to 4 steps, and loss, duplicates and
/// reordering on: they spare the reliable channel, which the frames take.
fn delaying_network(seed: u64) -> MemoryNetwork {
    let faults = Faults::none()
        .with_seed(seed)
        .with_loss(100)
        .with_duplicate(50)
        .with_reorder(50)
        .with_delay_min(1)
        .with_delay_max(4);
    MemoryNetwork::with_faults(faults)
}

/// One step of everything: the server, the network, then each player.
fn tick(host: &mut Host, net: &mut MemoryNetwork, players: &mut [Player]) {
    host.tick();
    net.step();
    for player in players {
        player.receive();
        player.advance(&host.hashes);
    }
}

#[test]
fn three_clients_keep_the_rooms_hash_over_ten_rounds_on_a_delaying_network() {
    let mut net = delaying_network(11);
    let mut host = Host::new(&mut net, 21);
    let server = host.end.id();
    let mut players: Vec<Player> = (0..3).map(|n| Player::new(&mut net, server, n)).collect();
    let mut steps = 0;
    while host.room.stats().round <= 10 {
        tick(&mut host, &mut net, &mut players);
        steps += 1;
        assert!(steps < 20_000, "ten rounds end well before");
    }
    // A few steps more, so the clients see the eleventh round's start.
    for _ in 0..8 {
        tick(&mut host, &mut net, &mut players);
    }
    for player in &players {
        assert_eq!(player.resyncs, 0, "every check passed");
        assert!(player.equal.iter().all(|equal| *equal));
        assert!(player.equal.len() > 500);
        assert_eq!(player.client.round(), 11);
        assert_eq!(player.client.wins(), host.room.wins());
        assert!(player.client.my_seat().is_some());
    }
}

#[test]
fn a_client_that_joins_mid_round_reaches_the_rooms_state_and_passes_its_next_check_on_a_delaying_network()
 {
    let mut net = delaying_network(12);
    let mut host = Host::new(&mut net, 22);
    let server = host.end.id();
    let mut players: Vec<Player> = (0..2).map(|n| Player::new(&mut net, server, n)).collect();
    while host.room.stats().step < 2 * HASH_EVERY + 7 {
        tick(&mut host, &mut net, &mut players);
    }
    assert_eq!(host.room.stats().round, 1);
    let mut joiner = Player::new(&mut net, server, 9);
    // Until its catch-up arrives.
    while joiner.client.sim().is_none() {
        tick(&mut host, &mut net, &mut players);
        joiner.receive();
    }
    let round = joiner.client.round();
    let caught_up = joiner.client.sim().map_or(0, |sim| sim.steps);
    assert!(caught_up > 2 * HASH_EVERY);
    assert_eq!(joiner.matches(&host.hashes), Some(true));
    joiner.advance(&host.hashes);
    // Past its next check.
    let check = (caught_up / HASH_EVERY + 1) * HASH_EVERY;
    let past = |joiner: &Player| {
        joiner.client.round() > round || joiner.client.sim().is_some_and(|sim| sim.steps > check)
    };
    for _ in 0..200 {
        if past(&joiner) {
            break;
        }
        tick(&mut host, &mut net, &mut players);
        joiner.receive();
        joiner.advance(&host.hashes);
    }
    assert!(past(&joiner));
    assert_eq!(joiner.resyncs, 0);
    assert!(joiner.equal.iter().all(|equal| *equal));
    assert!(players.iter().all(|player| player.resyncs == 0));
}

#[test]
fn a_client_whose_catch_up_was_spoiled_resyncs_and_is_equal_after_on_a_delaying_network() {
    let mut net = delaying_network(13);
    let mut host = Host::new(&mut net, 23);
    let server = host.end.id();
    let mut players: Vec<Player> = (0..3).map(|n| Player::new(&mut net, server, n)).collect();
    players[2].spoil = true;
    for _ in 0..6 * HASH_EVERY {
        tick(&mut host, &mut net, &mut players);
    }
    let [honest @ .., spoiled] = players.as_slice() else {
        unreachable!("three players");
    };
    for player in honest {
        assert_eq!(player.resyncs, 0);
        assert!(player.equal.iter().all(|equal| *equal));
    }
    // Its sim differed until the check at step 15 and the catch-up it
    // asked for; then it was the room's at every step.
    assert_eq!(spoiled.resyncs, 1);
    let differed = spoiled.equal.iter().take_while(|equal| !**equal).count();
    assert!(differed >= 10);
    let after = &spoiled.equal[differed..];
    assert!(after.len() > 3 * usize::try_from(HASH_EVERY).unwrap_or(0));
    assert!(after.iter().all(|equal| *equal));
}

/// `n` as a count.
fn count(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

#[test]
fn a_client_that_asks_a_resync_every_step_gets_its_catch_ups_spaced_then_is_let_go() {
    let mut director = Director::new(DirectorConfig::new(), Dots, Dots.made(), 5);
    let say = |director: &mut Director<Dots>, peer: PeerId, msg: &ClientMsg| {
        director.on_event(NetEvent::Message {
            peer,
            channel: Channel::Reliable,
            bytes: msg.encode(),
        });
    };
    // Eight players fill a room, so its round outlasts the 300 steps.
    let peers: Vec<PeerId> = (0..8).map(PeerId).collect();
    for &peer in &peers {
        director.on_event(NetEvent::Connected(peer));
        say(&mut director, peer, &ClientMsg::hello(Dots.made()));
        say(&mut director, peer, &ClientMsg::Play);
    }
    let asker = peers[0];
    let id = director.room_of(asker).expect("seated");
    let seat = director
        .room(id)
        .and_then(|room| room.place(asker))
        .and_then(Joined::seat)
        .expect("a seat");
    let mut out = Outbox::new();
    let mut catch_ups = Vec::new();
    let (mut catch_up_bytes, mut largest, mut step_bytes, mut other_bytes) = (0, 0, 0, 0);
    let mut dropped = 0;
    for n in 0..300_u32 {
        say(&mut director, asker, &ClientMsg::Resync);
        for &peer in &peers[1..] {
            say(&mut director, peer, &ClientMsg::Alive);
        }
        out.clear();
        director.step(&mut out);
        for (_, frame) in out.frames.iter().filter(|(p, _)| *p == asker) {
            let bytes = frame.encode().len();
            match frame {
                Frame::Joined { .. } => {
                    catch_ups.push(n);
                    catch_up_bytes += bytes;
                    largest = largest.max(bytes);
                }
                Frame::Step { .. } => step_bytes += bytes,
                _ => other_bytes += bytes,
            }
        }
        dropped += out.drop.iter().filter(|p| **p == asker).count();
    }
    // The join's catch-up, then one every HASH_EVERY steps.
    assert_eq!(catch_ups.len(), count(CATCH_UPS) + 1);
    assert!(catch_ups.windows(2).all(|w| w[1] - w[0] >= HASH_EVERY));
    // At most CATCH_UPS + 1 catch-ups and its steps: the rest is the
    // handshake's welcome.
    assert!(catch_up_bytes <= (count(CATCH_UPS) + 1) * largest);
    assert!(other_bytes <= Frame::Welcome.encode().len());
    // A catch-up a step would have cost about 300 of them.
    assert!(catch_up_bytes + step_bytes + other_bytes < 20 * largest);
    // Let go once: its seat the bot's, counted by the director.
    assert_eq!(dropped, 1);
    assert_eq!(director.room_of(asker), None);
    assert_eq!(
        director.room(id).map(|room| room.seats()[seat]),
        Some(Seat::Bot)
    );
    assert_eq!(director.stats().refused.desynced, 1);
}

/// Dots whose bots never act, so a round runs to its longest, and whose
/// sim built for a client adds 1 to its hash from step 20 on: a client
/// whose sim differs from the room's, honestly; or whose sim can't be
/// hashed.
#[derive(Debug, Clone, Copy)]
struct Skewed {
    client: bool,
    sealed: bool,
}

/// A round of [`Skewed`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct SkewedSim {
    dots: DotsSim,
    client: bool,
    sealed: bool,
}

impl Skewed {
    fn new(client: bool, sealed: bool) -> Self {
        Self { client, sealed }
    }
}

impl TickSim for SkewedSim {
    type Event = DotEvent;

    fn step(&mut self, input: &TickInput) -> Vec<DotEvent> {
        self.dots.step(input)
    }

    fn hash(&self) -> Result<StateHash, HashError> {
        if self.sealed {
            return Err(HashError("sealed".to_owned()));
        }
        let skew = u64::from(self.client && self.dots.steps >= 20);
        Ok(StateHash(self.dots.hash()?.0.wrapping_add(skew)))
    }
}

impl RoomGame for Skewed {
    type Sim = SkewedSim;
    const SEATS: usize = Dots::SEATS;
    const STEPS_PER_SECOND: u32 = Dots::STEPS_PER_SECOND;
    const MAX_ROUND_STEPS: u32 = Dots::MAX_ROUND_STEPS;
    const PAUSE_STEPS: u32 = Dots::PAUSE_STEPS;

    fn made(&self) -> Made {
        Dots.made()
    }

    fn new_round(&self, seed: u64, round: u32) -> SkewedSim {
        SkewedSim {
            dots: Dots.new_round(seed, round),
            client: self.client,
            sealed: self.sealed,
        }
    }

    fn round_winner(sim: &SkewedSim) -> RoundEnd {
        Dots::round_winner(&sim.dots)
    }

    fn seat_alive(sim: &SkewedSim, seat: usize) -> bool {
        Dots::seat_alive(&sim.dots, seat)
    }

    fn bot_input(_sim: &SkewedSim, _seat: usize, _rng: &mut SimRng) -> SeatInput {
        SeatInput::default()
    }
}

/// The first advance of a client of a room, each with a sim sealed or not,
/// that neither steps nor waits, and what the room wrote at the step
/// before it; none in the first `HASH_EVERY + 3` steps of the room.
fn first_news(room: bool, client: bool) -> (Room<Skewed>, Vec<(Advance, Outbox)>) {
    let me = PeerId(1);
    let mut room = Room::new(Skewed::new(false, room), 9);
    assert_eq!(room.join(me), Ok(Joined::Seat(0)));
    let mut client = RoomClient::new(Skewed::new(false, client));
    let mut news = Vec::new();
    let mut last = Outbox::new();
    for _ in 0..HASH_EVERY + 3 {
        let mut out = Outbox::new();
        room.step(&mut out);
        for (_, frame) in &out.frames {
            client
                .on_frame(&frame.encode())
                .unwrap_or_else(|e| panic!("{e:?}"));
        }
        if !out.failed.is_empty() {
            last = out;
        }
        match client.advance() {
            Advance::Stepped(_) | Advance::Waiting => {}
            other => news.push((other, last.clone())),
        }
    }
    (room, news)
}

#[test]
fn a_sim_that_cant_be_hashed_ends_its_round_with_the_error_on_both_ends() {
    let error = HashError("sealed".to_owned());
    let (room, news) = first_news(true, true);
    let [(advance, out)] = &news[..] else {
        panic!("one failure: {news:?}");
    };
    assert_eq!(advance, &Advance::Failed(error.clone()));
    let [failed] = &out.failed[..] else {
        panic!("one round failed: {out:?}");
    };
    assert_eq!((failed.round, failed.step), (1, HASH_EVERY));
    assert_eq!(failed.error, error);
    assert_eq!(
        failed.to_string(),
        "round 1 ended at step 15: the state could not be hashed: sealed"
    );
    // The step goes out with no hash, never a 0, then the round's end: a
    // draw, so no one's win.
    let sent: Vec<&Frame> = out.frames.iter().map(|(_, frame)| frame).collect();
    assert!(
        matches!(
            sent[..],
            [
                Frame::Step { hash: None, .. },
                Frame::RoundOver { winner: None, .. }
            ]
        ),
        "{sent:?}"
    );
    assert!(room.wins().iter().all(|&wins| wins == 0));
    // Cleared with the rest.
    let mut out = out.clone();
    out.clear();
    assert_eq!(out, Outbox::new());
}

#[test]
fn a_sim_only_one_end_can_hash_never_matches() {
    // The client's can't be: it says so, and the room plays on.
    let (room, news) = first_news(false, true);
    let said: Vec<&Advance> = news.iter().map(|(advance, _)| advance).collect();
    assert_eq!(said, [&Advance::Failed(HashError("sealed".to_owned()))]);
    assert_eq!(room.stats().step, HASH_EVERY + 3);
    // The room's can't be: the client's sim differs from it.
    let (_, news) = first_news(true, false);
    assert!(
        matches!(news[..], [(Advance::Resync(_), _)]),
        "a step with no hash where one is due: {news:?}"
    );
}

#[test]
fn an_honest_client_whose_sim_differs_is_warned_at_its_catch_ups_then_let_go() {
    let me = PeerId(1);
    let mut room = Room::new(Skewed::new(false, false), 9);
    assert_eq!(room.join(me), Ok(Joined::Seat(0)));
    let mut client = RoomClient::new(Skewed::new(true, false));
    let mut out = Outbox::new();
    let mut said = Vec::new();
    let mut let_go = false;
    for _ in 0..200 {
        room.receive(me, ClientMsg::Alive);
        out.clear();
        room.step(&mut out);
        if out.drop.contains(&me) {
            let_go = true;
            break;
        }
        for (_, frame) in out.frames.iter().filter(|(p, _)| *p == me) {
            assert_eq!(client.on_frame(&frame.encode()), Ok(()));
        }
        let bytes = match client.advance() {
            Advance::Resync(bytes) => {
                said.push("resync");
                bytes
            }
            Advance::Desynced(bytes) => {
                said.push("desynced");
                bytes
            }
            _ => continue,
        };
        room.receive(me, ClientMsg::decode(&bytes).expect("a resync"));
    }
    // Resyncs at its first mismatches, the warning at the CATCH_UPS-th,
    // and the room lets it go at the next.
    let mut want = vec!["resync"; count(CATCH_UPS) - 1];
    want.extend(["desynced", "desynced"]);
    assert_eq!(said, want);
    assert!(let_go);
    assert_eq!(room.place(me), None);
    assert_eq!(room.seats()[0], Seat::Bot);
}

#[test]
fn a_client_whose_link_stalls_ten_seconds_resyncs_far_behind_and_is_equal_after() {
    let mut net = delaying_network(14);
    let mut host = Host::new(&mut net, 24);
    let server = host.end.id();
    let mut players = vec![Player::new(&mut net, server, 4)];
    for _ in 0..40 {
        tick(&mut host, &mut net, &mut players);
    }
    assert!(players[0].client.sim().is_some());
    // Ten seconds of steps on the server's way to the player: the host's
    // first send draws it, and the player's way runs on.
    let calm = net.faults();
    let stall = calm.with_stall(1_000, 10 * Dots::STEPS_PER_SECOND);
    loop {
        net.set_faults(stall);
        host.tick();
        net.set_faults(calm);
        let stalled = !host.out.frames.is_empty();
        net.step();
        for player in &mut players {
            player.receive();
            player.advance(&host.hashes);
        }
        if stalled {
            break;
        }
    }
    for _ in 0..15 * Dots::STEPS_PER_SECOND {
        tick(&mut host, &mut net, &mut players);
    }
    let player = &players[0];
    assert_eq!(player.resyncs, 1, "one resync, for falling behind");
    assert_eq!(
        player.most_behind,
        count(FAR_BEHIND),
        "its queue full, never more"
    );
    assert!(player.equal.iter().all(|equal| *equal));
    // It passed a check after the catch-up: a failed one would resync.
    let &(round, step) = player.catch_ups.last().expect("caught up");
    let past = |sim: &DotsSim| sim.steps >= (step / HASH_EVERY + 1) * HASH_EVERY;
    assert!(player.client.round() > round || player.client.sim().is_some_and(past));
    assert!(host.room.place(player.end.id()).is_some());
}

#[test]
fn three_clients_keep_the_rooms_hash_over_ten_rounds_on_a_network_that_stalls_and_cuts() {
    let faults = delaying_network(15)
        .faults()
        .with_stall(2, 2 * HASH_EVERY)
        .with_cut(1);
    let mut net = MemoryNetwork::with_faults(faults);
    let mut host = Host::new(&mut net, 25);
    let server = host.end.id();
    let mut players: Vec<Player> = (0..3).map(|n| Player::new(&mut net, server, n)).collect();
    let mut steps = 0;
    let mut cut = 0;
    while host.room.stats().round <= 10 {
        tick(&mut host, &mut net, &mut players);
        for player in &mut players {
            // A cut link is linked again a second later, with a new client.
            let Some(waited) = player.cut.as_mut() else {
                continue;
            };
            *waited += 1;
            if *waited >= Dots::STEPS_PER_SECOND {
                cut += 1;
                net.connect(server, player.end.id());
                player.client = RoomClient::new(Dots);
                player.cut = None;
            }
        }
        steps += 1;
        assert!(steps < 20_000, "ten rounds end well before");
    }
    // The host's tick checked each cut seat was the bot's at the step.
    assert!(
        host.cuts > 0 && cut > 0,
        "{} cuts at the host, {cut} at the players",
        host.cuts
    );
    // A stall held a player's frames.
    let most = players.iter().map(|p| p.most_behind).max();
    assert!(
        most.is_some_and(|most| most > count(HASH_EVERY)),
        "{most:?}"
    );
    for player in &players {
        assert!(player.equal.iter().all(|equal| *equal));
        assert!(player.equal.len() > 500);
        assert_ne!(player.catch_ups, []);
    }
}

#[test]
fn a_session_whose_sim_cant_be_hashed_warns_and_plays_on() {
    let mut net = MemoryNetwork::new();
    let (mut server, mut link) = (net.endpoint(), net.endpoint());
    net.connect(server.id(), link.id());
    let game = Skewed::new(false, false);
    let mut director = Director::new(DirectorConfig::new(), game, game.made(), 9);
    let mut session = RoomSession::new(Skewed::new(false, true));
    let mut warnings = Vec::new();
    for _ in 0..2 * HASH_EVERY {
        for event in server.poll() {
            director.on_event(event);
        }
        let mut out = Outbox::new();
        director.step(&mut out);
        for (peer, frame) in &out.frames {
            let _ = server.send(*peer, Channel::Reliable, &frame.encode());
        }
        net.step();
        session.update(&mut link, &SeatInput::default());
        warnings.extend(session.warning().cloned());
    }
    let failed = SessionWarning::Failed(HashError("sealed".to_owned()));
    assert_eq!(warnings, [failed]);
    assert!(matches!(session.state(), SessionState::Riding { .. }));
}

#[test]
fn a_stalled_link_is_silent_at_its_advance_never_in_a_pause_and_steps_again_after() {
    let mut net = MemoryNetwork::new();
    let mut host = Host::new(&mut net, 26);
    let server = host.end.id();
    let mut player = Player::new(&mut net, server, 5);
    // The advances since a frame came, and what each gave: silent at the
    // one the pause and five seconds give, and not one sooner.
    let silence = Dots::PAUSE_STEPS + 5 * Dots::STEPS_PER_SECOND;
    let mut unheard = 0;
    let mut turn = |host: &mut Host, net: &mut MemoryNetwork, faults: Faults| {
        net.set_faults(faults);
        host.tick();
        net.set_faults(Faults::none());
        let before = player.end.stats().messages_in();
        net.step();
        player.receive();
        if player.end.stats().messages_in() > before {
            unheard = 0;
        }
        unheard += 1;
        let advance = player.advance(&host.hashes);
        let silent = player.client.sim().is_some() && unheard >= silence;
        assert_eq!(advance == Advance::Silent, silent, "{unheard}: {advance:?}");
        advance
    };
    while host.room.stats().round < 4 {
        assert_ne!(turn(&mut host, &mut net, Faults::none()), Advance::Silent);
    }
    // The server's way stalls at its next send, for longer than that.
    let stall = Faults::none().with_stall(1_000, 2 * silence);
    while turn(&mut host, &mut net, stall) != Advance::Waiting || host.out.frames.is_empty() {}
    let mut given = Vec::new();
    for _ in 0..4 * silence {
        given.push(turn(&mut host, &mut net, Faults::none()));
    }
    let first = given.iter().position(|a| *a == Advance::Silent);
    let last = given.iter().rposition(|a| *a == Advance::Silent);
    let (Some(first), Some(last)) = (first, last) else {
        panic!("never silent: {given:?}");
    };
    assert!(given[first..=last].iter().all(|a| *a == Advance::Silent));
    assert!(given[last..].contains(&Advance::Stepped(1)));
    assert!(player.equal.iter().all(|equal| *equal));
}
