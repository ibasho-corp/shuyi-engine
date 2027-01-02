//! Trails online without a socket (2790): a `Director<Trails>` and the
//! engine's `RoomSession`s over the in-memory network, riding one room on a
//! bad network, and what a seat becomes as its player comes and goes. Pure,
//! so it runs wherever the rules do.

use std::collections::BTreeMap;

use shuyi::core::prelude::{SeatInput, SimRng, TickSim};
use shuyi::net::director::{Director, DirectorConfig};
use shuyi::net::room::{HASH_EVERY, Outbox, Room, RoomGame, RoomSession, Seat, SessionState};
use shuyi::net::{Channel, Faults, MemoryEndpoint, MemoryNetwork, Transport};
use trails::room::Trails;

/// The steps of silence after which the room lets a player go: 5 seconds.
const SILENCE: u32 = 5 * Trails::STEPS_PER_SECOND;

/// The room of the game's files.
fn trails() -> Trails {
    Trails::load().unwrap_or_else(|e| panic!("{e}"))
}

/// A server, its network and its players.
struct World {
    net: MemoryNetwork,
    end: MemoryEndpoint,
    director: Director<Trails>,
    players: Vec<Player>,
}

/// A player's end, its session, and whether it still plays.
struct Player {
    end: MemoryEndpoint,
    session: RoomSession<Trails>,
    playing: bool,
    rng: SimRng,
}

impl Player {
    /// A step of its own: it rides as the game's bot would.
    fn step(&mut self) {
        let ride = match (self.session.sim(), self.session.state()) {
            (Some(sim), SessionState::Riding { seat, .. }) => {
                Trails::bot_input(sim, *seat, &mut self.rng)
            }
            _ => SeatInput::default(),
        };
        self.session.update(&mut self.end, &ride);
        assert_eq!(self.session.warning(), None);
    }

    fn seat(&self) -> Option<usize> {
        match self.session.state() {
            SessionState::Riding { seat, .. } => Some(*seat),
            _ => None,
        }
    }
}

impl World {
    fn new(faults: Faults) -> Self {
        let mut net = MemoryNetwork::with_faults(faults);
        let end = net.endpoint();
        let director = Director::new(DirectorConfig::new(), trails(), trails().made(), 3);
        Self {
            net,
            end,
            director,
            players: Vec::new(),
        }
    }

    fn join(&mut self) {
        let end = self.net.endpoint();
        self.net.connect(self.end.id(), end.id());
        let seed = u64::try_from(self.players.len()).unwrap_or(0);
        self.players.push(Player {
            end,
            session: RoomSession::new(trails()),
            playing: true,
            rng: SimRng::new(seed),
        });
    }

    /// The server's half of a step.
    fn serve(&mut self) {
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
    }

    /// A step of the server, then of each player that still plays.
    fn step(&mut self) {
        self.serve();
        (self.players.iter_mut())
            .filter(|player| player.playing)
            .for_each(Player::step);
    }

    fn steps(&mut self, steps: u32) {
        (0..steps).for_each(|_| self.step());
    }

    /// The one room.
    fn room(&self) -> &Room<Trails> {
        let mut rooms = self.director.rooms();
        let (_, room) = rooms.next().unwrap_or_else(|| panic!("no room"));
        assert!(rooms.next().is_none(), "one room");
        room
    }

    fn humans(&self) -> Vec<usize> {
        (self.room().seats().iter().enumerate())
            .filter(|(_, kind)| matches!(kind, Seat::Human(_)))
            .map(|(seat, _)| seat)
            .collect()
    }
}

#[test]
fn three_players_ride_one_room_on_a_bad_network_and_every_hash_is_the_servers() {
    let faults = Faults::none()
        .with_seed(17)
        .with_loss(100)
        .with_duplicate(50)
        .with_reorder(50)
        .with_delay_min(1)
        .with_delay_max(4);
    let mut world = World::new(faults);
    (0..3).for_each(|_| world.join());
    let mut hashes = BTreeMap::new();
    let mut checked = [0_u32; 3];
    for _ in 0..1500 {
        world.step();
        let room = world.room();
        hashes.insert((room.stats().round, room.sim().steps()), room.sim().hash());
        for (n, player) in world.players.iter().enumerate() {
            let Some(sim) = player.session.sim() else {
                continue;
            };
            let at = (player.session.round(), sim.steps());
            if sim.steps().is_multiple_of(HASH_EVERY)
                && let Some(hash) = hashes.get(&at)
            {
                assert_eq!(sim.hash(), *hash, "player {n} at {at:?}");
                checked[n] += 1;
            }
        }
    }
    assert_eq!(world.humans().len(), 3);
    assert!(checked.iter().all(|&n| n > 20), "{checked:?}");
}

#[test]
fn a_joiner_takes_the_lowest_living_bots_seat_and_leaving_gives_it_back() {
    let mut world = World::new(Faults::none());
    // Into a round under way, its first bots crashed or not.
    world.steps(200);
    let lowest = |world: &World, taken: &[usize]| {
        (0..Trails::SEATS).find(|&s| world.room().sim().riding(s) && !taken.contains(&s))
    };
    world.join();
    let mut expected = None;
    while world.humans().is_empty() {
        expected = lowest(&world, &[]);
        world.step();
    }
    assert!(expected.is_some(), "a bot rides");
    world.steps(6);
    assert_eq!(world.players[0].seat(), expected);

    let player = &mut world.players[0];
    player.session.leave(&mut player.end);
    player.playing = false;
    assert_eq!(*player.session.state(), SessionState::Left);
    // The message's way there, and the next step has the bot.
    world.steps(2);
    assert_eq!(world.humans(), Vec::<usize>::new());
}

#[test]
fn a_silent_player_is_a_bot_again_after_the_timeout() {
    let mut world = World::new(Faults::none());
    world.join();
    world.steps(20);
    assert_eq!(world.humans().len(), 1);
    world.players[0].playing = false;
    world.steps(SILENCE - 15);
    assert_eq!(world.humans().len(), 1, "not yet");
    world.steps(17);
    assert_eq!(world.humans(), Vec::<usize>::new());
}

#[test]
fn with_no_living_bot_a_joiner_watches_until_the_next_round() {
    let mut world = World::new(Faults::none());
    world.join();
    world.steps(20);
    // Until a round ends with no bot alive: a draw, or the player's win.
    let bot_rides = |world: &World| {
        let humans = world.humans();
        (0..Trails::SEATS).any(|s| world.room().sim().riding(s) && !humans.contains(&s))
    };
    let mut steps = 0;
    while world.room().sim().winner().is_none() || bot_rides(&world) {
        world.step();
        steps += 1;
        assert!(
            steps < 20 * Trails::MAX_ROUND_STEPS,
            "a bot won every round"
        );
    }
    let round = world.room().stats().round;
    world.join();
    world.steps(5);
    assert_eq!(*world.players[1].session.state(), SessionState::Watching);
    while world.players[1].session.round() == round || world.players[1].session.round() == 0 {
        world.step();
    }
    world.step();
    assert!(
        world.players[1].seat().is_some(),
        "{:?}",
        world.players[1].session.state()
    );
}
