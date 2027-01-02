//! `RoomSession`s against a `Director` of `Dots` rooms over the in-memory
//! network: riding together on a bad network, waiting for a full server,
//! being refused, being cut off, and a server that falls silent.

use std::collections::BTreeMap;

use shuyi_core::tick::{ActionId, SeatInput, TickSim};
use shuyi_core::{ContentHash, Made, RandomSource, SimRng, StateHash};
use shuyi_net::director::{Director, DirectorConfig};
use shuyi_net::room::testing::{DOWN, Dots, LEFT, OUT, RIGHT, UP};
use shuyi_net::room::wire::Refusal;
use shuyi_net::room::{HASH_EVERY, Lost, Outbox, RoomGame, RoomSession, SessionState};
use shuyi_net::{
    Channel, DisconnectReason, Faults, MemoryEndpoint, MemoryNetwork, PeerId, Transport,
};

/// A server of one director and its players, on one network.
struct World {
    net: MemoryNetwork,
    end: MemoryEndpoint,
    director: Director<Dots>,
    players: Vec<Player>,
}

/// A player's end and its session.
struct Player {
    end: MemoryEndpoint,
    session: RoomSession<Dots>,
}

impl World {
    fn new(net: MemoryNetwork, config: DirectorConfig, made: Made, players: usize) -> Self {
        let mut net = net;
        let end = net.endpoint();
        let mut world = Self {
            net,
            end,
            director: Director::new(config, Dots, made, 11),
            players: Vec::new(),
        };
        for _ in 0..players {
            world.add();
        }
        world
    }

    fn add(&mut self) {
        let end = self.net.endpoint();
        self.net.connect(self.end.id(), end.id());
        let session = RoomSession::new(Dots);
        self.players.push(Player { end, session });
    }

    /// A step of the server, of the network, then of each player with what
    /// `input` gives it.
    fn step(&mut self, mut input: impl FnMut(usize) -> SeatInput) {
        for event in self.end.poll() {
            self.director.on_event(event);
        }
        let mut out = Outbox::new();
        self.director.step(&mut out);
        for (peer, frame) in &out.frames {
            let _ = self.end.send(*peer, Channel::Reliable, &frame.encode());
        }
        for peer in &out.drop {
            self.end.disconnect(*peer);
        }
        self.net.step();
        for (n, player) in self.players.iter_mut().enumerate() {
            player.session.update(&mut player.end, &input(n));
        }
    }

    fn state(&self, player: usize) -> &SessionState {
        self.players[player].session.state()
    }

    fn peer(&self, player: usize) -> PeerId {
        self.players[player].end.id()
    }
}

fn still(_: usize) -> SeatInput {
    SeatInput::default()
}

fn in_a_room(state: &SessionState) -> bool {
    matches!(state, SessionState::Riding { .. } | SessionState::Watching)
}

#[test]
fn on_a_network_with_no_faults_every_call_steps_once_after_the_buffer_filled() {
    let mut world = World::new(MemoryNetwork::new(), DirectorConfig::new(), Dots.made(), 1);
    let steps = |world: &World| {
        let session = &world.players[0].session;
        session.sim().map(|sim| (session.round(), sim.steps))
    };
    let mut last = None;
    let mut counted = 0;
    for _ in 0..40 {
        world.step(still);
        let now = steps(&world);
        if let (Some((round, before)), Some((now_round, after))) = (last, now)
            && round == now_round
        {
            // The catch-up's step shows first; the buffer fills for one.
            if counted > 0 || after > before {
                assert_eq!(after, before + 1);
                counted += 1;
            }
        }
        last = now;
    }
    assert!(counted > 20, "{counted}");
}

/// What a run of the three players gave: each one's states as they changed,
/// and its last sim's hash.
type Run = Vec<(Vec<SessionState>, Option<StateHash>)>;

/// Three players on a network of `seed`'s faults, for 900 steps.
fn ride(seed: u64) -> Run {
    let faults = Faults::none()
        .with_seed(seed)
        .with_loss(100)
        .with_duplicate(50)
        .with_reorder(50)
        .with_delay_min(1)
        .with_delay_max(4);
    let mut world = World::new(
        MemoryNetwork::with_faults(faults),
        DirectorConfig::new(),
        Dots.made(),
        3,
    );
    let mut rng = SimRng::new(seed);
    let mut hashes = BTreeMap::new();
    let mut states: Vec<Vec<SessionState>> = (0..3).map(|n| vec![world.state(n).clone()]).collect();
    let mut checked = [0_u32; 3];
    for _ in 0..900 {
        world.step(|_| {
            let turns: [ActionId; 4] = [UP, RIGHT, DOWN, LEFT];
            let mut pressed = Vec::new();
            if rng.roll_below(8) == 0 {
                pressed.extend(rng.pick(&turns).copied());
            }
            if rng.roll_below(60) == 0 {
                pressed.push(OUT);
            }
            SeatInput::new(pressed, Vec::new(), Vec::new())
        });
        for (_, room) in world.director.rooms() {
            let sim = room.sim();
            hashes.insert((room.stats().round, sim.steps), sim.hash());
        }
        for (n, player) in world.players.iter().enumerate() {
            let session = &player.session;
            if states[n].last() != Some(session.state()) {
                states[n].push(session.state().clone());
            }
            assert_eq!(session.warning(), None);
            if let Some(sim) = session.sim()
                && let Some(hash) = hashes.get(&(session.round(), sim.steps))
            {
                assert_eq!(sim.hash(), *hash);
                checked[n] += u32::from(sim.steps.is_multiple_of(HASH_EVERY));
            }
        }
    }
    assert_eq!(world.director.stats().rooms, 1);
    let room = world.director.room_of(world.peer(0));
    assert!(room.is_some());
    assert!((1..3).all(|n| world.director.room_of(world.peer(n)) == room));
    assert!(checked.iter().all(|n| *n > 10), "{checked:?}");
    let hash = |player: &Player| player.session.sim().and_then(|sim| sim.hash().ok());
    states
        .into_iter()
        .zip(world.players.iter().map(hash))
        .collect()
}

#[test]
fn three_players_ride_one_room_on_a_bad_network_and_the_same_seed_runs_the_same() {
    let run = ride(31);
    for (states, _) in &run {
        assert_eq!(
            states[..2],
            [SessionState::Connecting, SessionState::Finding]
        );
        assert!(states[2..].iter().all(in_a_room));
        assert!(
            states
                .iter()
                .any(|state| matches!(state, SessionState::Riding { .. }))
        );
    }
    assert_eq!(ride(31), run);
}

#[test]
fn with_every_room_full_a_player_waits_stays_welcome_and_is_seated_once_one_leaves() {
    // A wait longer than the five seconds of silence the server allows.
    let config = DirectorConfig::new()
        .with_rooms_max(1)
        .with_retry_after_s(8);
    let wait = 8 * Dots::STEPS_PER_SECOND;
    let mut world = World::new(MemoryNetwork::new(), config, Dots.made(), Dots::SEATS);
    for _ in 0..10 {
        world.step(still);
    }
    assert!((0..Dots::SEATS).all(|n| in_a_room(world.state(n))));
    let late = Dots::SEATS;
    world.add();
    while !matches!(world.state(late), SessionState::Busy { .. }) {
        world.step(still);
        assert!(world.net.steps() < 30, "{:?}", world.state(late));
    }
    // It waits the whole time twice: nobody left at the first.
    for turn in 0..2 {
        let SessionState::Busy { steps_left, .. } = *world.state(late) else {
            panic!("{:?}", world.state(late));
        };
        assert_eq!(steps_left, wait);
        if turn == 1 {
            let first = &mut world.players[0];
            first.session.leave(&mut first.end);
        }
        for _ in 0..wait {
            assert!(matches!(world.state(late), SessionState::Busy { .. }));
            world.step(still);
        }
        for _ in 0..4 {
            if *world.state(late) == SessionState::Finding {
                world.step(still);
            }
        }
    }
    assert!(in_a_room(world.state(late)), "{:?}", world.state(late));
    assert!(world.director.room_of(world.peer(late)).is_some());
    assert_eq!(world.director.room_of(world.peer(0)), None);
    // And it rides, in this round or the next.
    for _ in 0..=Dots::MAX_ROUND_STEPS + Dots::PAUSE_STEPS {
        world.step(still);
    }
    assert!(matches!(world.state(late), SessionState::Riding { .. }));
}

#[test]
fn another_build_is_refused_and_sends_only_its_hello() {
    let theirs = Made::new("another build", ContentHash(1));
    let mut world = World::new(
        MemoryNetwork::new(),
        DirectorConfig::new(),
        theirs.clone(),
        1,
    );
    for _ in 0..100 {
        world.step(still);
    }
    let why = Refusal::OtherBuild { theirs };
    assert_eq!(*world.state(0), SessionState::Refused(why));
    assert_eq!(world.players[0].end.stats().messages_out(), 1);
}

#[test]
fn when_the_link_closes_the_state_is_lost_and_the_last_sim_stays() {
    let mut world = World::new(MemoryNetwork::new(), DirectorConfig::new(), Dots.made(), 1);
    for _ in 0..12 {
        world.step(still);
    }
    assert!(in_a_room(world.state(0)));
    let peer = world.peer(0);
    world.end.disconnect(peer);
    while !world.state(0).is_over() {
        world.step(still);
        assert!(world.net.steps() < 30);
    }
    let lost = SessionState::Lost(Lost::Link(DisconnectReason::Closed));
    assert_eq!(*world.state(0), lost);
    let kept = world.players[0].session.sim().cloned();
    assert!(kept.as_ref().is_some_and(|sim| sim.steps > 0));
    for _ in 0..10 {
        world.step(still);
    }
    assert_eq!(world.players[0].session.sim(), kept.as_ref());
}

#[test]
fn when_the_servers_way_stalls_the_state_is_lost_though_the_link_never_closes() {
    let mut world = World::new(MemoryNetwork::new(), DirectorConfig::new(), Dots.made(), 1);
    for _ in 0..12 {
        world.step(still);
    }
    assert!(in_a_room(world.state(0)));
    // Every send of the server draws a stall, longer than the test.
    world
        .net
        .set_faults(Faults::none().with_stall(1_000, 10_000));
    let heard = |world: &World| world.players[0].end.stats().messages_in();
    // The last step, which heard the server, is the first of the count.
    let (mut last, mut unheard) = (heard(&world), 1);
    while !world.state(0).is_over() {
        world.step(still);
        if heard(&world) > last {
            (last, unheard) = (heard(&world), 0);
        }
        unheard += 1;
        assert!(world.net.steps() < 200, "{:?}", world.state(0));
    }
    assert_eq!(*world.state(0), SessionState::Lost(Lost::Silent));
    assert_eq!(unheard, Dots::PAUSE_STEPS + 5 * Dots::STEPS_PER_SECOND);
    assert!(world.players[0].session.sim().is_some());
}
