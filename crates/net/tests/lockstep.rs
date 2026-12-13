//! Lockstep over the in-memory network (ticket 1140): two games of
//! tic-tac-toe under seeded faults end the same, every command applied
//! once and in order; a forced desync stops both ends at its command; a
//! peer that leaves and comes back, or one that starts afresh, catches up;
//! another build is refused. Both peers run in this one process, so CI's
//! wasm32 run of this file checks the same on that target.

use proptest::prelude::*;
use shuyi_core::{ContentHash, Made, SimRng, TurnRules};
use shuyi_net::lockstep::testing::TicTacToe;
use shuyi_net::lockstep::{CommandError, LockstepSession, Parted, Refusal, Seat, Setup, Stop};
use shuyi_net::{Faults, MemoryEndpoint, MemoryNetwork, PeerId, Transport};

/// The most steps a match may take before a test gives up on it.
const MOST_STEPS: u32 = 3_000;

/// The build every end but a test's odd one is.
fn made() -> Made {
    Made::new("tic-tac-toe 1", ContentHash(0x77))
}

/// A session of `game` for seat `seat` of build `made`.
fn session(made: Made, seat: u8, game: TicTacToe) -> LockstepSession<TicTacToe> {
    let setup = Setup::new(made, 5).with_seat(Seat(seat));
    LockstepSession::new(game, setup, TicTacToe::whose_turn).unwrap_or_else(|e| panic!("{e}"))
}

/// One end of a match: its link, its session and its bot.
struct End {
    link: MemoryEndpoint,
    session: LockstepSession<TicTacToe>,
    bot: SimRng,
}

/// Two ends of tic-tac-toe over a network, and every command as its end
/// played it.
struct Match {
    net: MemoryNetwork,
    ends: Vec<End>,
    authored: Vec<u8>,
}

impl Match {
    /// X and O, playing `games`, with bots of seed `bots`, linked over a
    /// network with `faults`.
    fn new(faults: Faults, games: [TicTacToe; 2], bots: u64) -> Self {
        let mut net = MemoryNetwork::with_faults(faults);
        let ends: Vec<End> = (0..2u8)
            .zip(games)
            .map(|(seat, game)| End {
                link: net.endpoint(),
                session: session(made(), seat, game),
                bot: SimRng::new(bots.wrapping_add(u64::from(seat))),
            })
            .collect();
        net.connect(ends[0].link.id(), ends[1].link.id());
        Self {
            net,
            ends,
            authored: Vec::new(),
        }
    }

    /// One step of the network: each end reads what came, a cut link is
    /// linked again, and the end whose turn it is plays its bot's square.
    fn step(&mut self) {
        self.read();
        self.net
            .connect(self.ends[0].link.id(), self.ends[1].link.id());
        for end in &mut self.ends {
            if !end.session.my_turn() {
                continue;
            }
            let legal = end.session.rules().legal_commands();
            let at = end.bot.roll_below(u32::try_from(legal.len()).unwrap_or(1));
            let square = legal[usize::try_from(at).unwrap_or(0)];
            let played = end.session.command(&mut end.link, square);
            assert_eq!(played, Ok(vec![square]), "{}", end.session.seat());
            self.authored.push(square);
        }
    }

    /// Moves the network a step, and each end reads what came.
    fn read(&mut self) {
        self.net.step();
        for end in &mut self.ends {
            end.session.update(&mut end.link);
        }
    }

    /// Plays until both ends are over at the same turn, or both stopped.
    fn play_out(&mut self) {
        for _ in 0..MOST_STEPS {
            let [x, o] = [&self.ends[0].session, &self.ends[1].session];
            let over = |s: &LockstepSession<TicTacToe>| s.rules().outcome().is_some();
            let stopped = x.stop().is_some() && o.stop().is_some();
            if (over(x) && over(o) && x.turn() == o.turn()) || stopped {
                return;
            }
            self.step();
        }
        let [x, o] = [&self.ends[0].session, &self.ends[1].session];
        panic!(
            "no end in {MOST_STEPS} steps: X at {} {:?} peers {:?}, O at {} {:?} peers {:?}",
            x.turn(),
            x.stop(),
            x.peers(),
            o.turn(),
            o.stop(),
            o.peers()
        );
    }

    /// The commands each end applied, in order.
    fn applied(&self, end: usize) -> Vec<u8> {
        let played = self.ends[end].session.played();
        played.iter().map(|played| played.command).collect()
    }
}

/// Every fault the network has, at rates that make a match ride them all.
fn rough(seed: u64) -> Faults {
    Faults::none()
        .with_seed(seed)
        .with_loss(200)
        .with_duplicate(100)
        .with_reorder(100)
        .with_delay_min(1)
        .with_delay_max(5)
        .with_stall(30, 6)
        .with_cut(8)
}

#[test]
fn two_games_under_seeded_faults_play_to_the_end_and_end_identical() {
    for seed in 0..12 {
        let mut game = Match::new(rough(seed), [TicTacToe::new(), TicTacToe::new()], seed);
        game.play_out();
        let [x, o] = [&game.ends[0].session, &game.ends[1].session];
        assert_eq!(x.stop(), None, "seed {seed}");
        assert_eq!(o.stop(), None, "seed {seed}");
        assert!(x.rules().outcome().is_some(), "seed {seed}");
        assert_eq!(x.rules(), o.rules(), "seed {seed}");
        assert_eq!(x.hashes(), o.hashes(), "seed {seed}");
        assert_eq!(x.played(), o.played(), "seed {seed}");
        assert_eq!(x.hashes().len(), x.played().len() + 1, "seed {seed}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Whatever the faults, each end applies every command once, in the
    /// order played.
    #[test]
    fn every_command_is_applied_once_and_in_order(
        seed in any::<u64>(),
        bots in any::<u64>(),
        delay_max in 1u32..8,
        stall in 0u16..100,
        cut in 0u16..30,
    ) {
        let faults = rough(seed)
            .with_delay_max(delay_max)
            .with_stall(stall, 4)
            .with_cut(cut);
        let mut game = Match::new(faults, [TicTacToe::new(), TicTacToe::new()], bots);
        game.play_out();
        prop_assert_eq!(game.ends[0].session.stop(), None);
        prop_assert_eq!(game.applied(0), game.authored.clone());
        prop_assert_eq!(game.applied(1), game.authored.clone());
    }
}

#[test]
fn a_turn_played_on_a_relinked_pair_before_its_hello_comes_again_by_the_catch_up() {
    // The case the property test found: a cut pair is linked again, and O
    // plays on the new link before it knows it is new, so before its
    // hello. X drops that turn, and O's catch-up brings it again.
    let faults = rough(1_340_118_333_460_160_395)
        .with_delay_max(6)
        .with_stall(1, 4)
        .with_cut(16);
    let mut game = Match::new(faults, [TicTacToe::new(), TicTacToe::new()], 0);
    game.play_out();
    assert_eq!(game.ends[0].session.stop(), None);
    assert_eq!(game.applied(0), game.authored);
    assert_eq!(game.applied(1), game.authored);
}

#[test]
fn a_forced_desync_stops_both_ends_at_the_first_command_whose_result_differs() {
    // A glitch on the end that plays the turn, then on the end that
    // receives it.
    for (glitched, turn) in [(0usize, 3u32), (1, 3), (1, 4)] {
        let mut games = [TicTacToe::new(), TicTacToe::new()];
        games[glitched] = TicTacToe::new().with_glitch(turn);
        let mut game = Match::new(Faults::none(), games, 9);
        game.play_out();
        for end in &game.ends {
            let desync = end.session.desync().unwrap_or_else(|| {
                panic!(
                    "{} didn't stop at a desync: {:?}",
                    end.session.seat(),
                    end.session.stop()
                )
            });
            assert_eq!(desync.turn, turn, "{}", end.session.seat());
            assert_eq!(
                desync.command,
                Some(game.authored[usize::try_from(turn - 1).unwrap_or(0)])
            );
            assert_eq!(
                end.session.turn(),
                turn,
                "{}: nothing after it",
                end.session.seat()
            );
        }
        // The end that applied it to another hash found it; the other was
        // told.
        let parted: Vec<Parted> = game
            .ends
            .iter()
            .filter_map(|e| e.session.desync())
            .map(|d| d.parted)
            .collect();
        assert!(
            matches!(
                parted.as_slice(),
                [Parted::Hashes { .. }, Parted::Told] | [Parted::Told, Parted::Hashes { .. }]
            ),
            "{parted:?}"
        );
    }
}

/// Moves the network `steps` steps, each end reading what came, without a
/// move.
fn settle(
    net: &mut MemoryNetwork,
    ends: &mut [(&mut MemoryEndpoint, &mut LockstepSession<TicTacToe>)],
    steps: u32,
) {
    for _ in 0..steps {
        net.step();
        for (link, session) in ends.iter_mut() {
            session.update(&mut **link);
        }
    }
}

#[test]
fn a_peer_that_leaves_and_comes_back_or_starts_afresh_catches_up() {
    for afresh in [false, true] {
        let mut net = MemoryNetwork::new();
        let (mut x_end, mut o_end) = (net.endpoint(), net.endpoint());
        let mut x = session(made(), 0, TicTacToe::new());
        let mut o = session(made(), 1, TicTacToe::new());
        net.connect(x_end.id(), o_end.id());
        settle(
            &mut net,
            &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
            2,
        );
        x.command(&mut x_end, 4).expect("X's turn");
        settle(
            &mut net,
            &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
            1,
        );
        o.command(&mut o_end, 0).expect("O's turn");
        settle(
            &mut net,
            &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
            1,
        );

        // O leaves; X plays on to a link that is gone.
        o_end.disconnect(x_end.id());
        settle(
            &mut net,
            &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
            2,
        );
        assert!(x.peers().is_empty(), "afresh {afresh}");
        x.command(&mut x_end, 8).expect("X's turn");
        assert_eq!((x.turn(), o.turn()), (3, 2));

        // O comes back on a new link: as it was, or as a new session.
        if afresh {
            o = session(made(), 1, TicTacToe::new());
        }
        let mut o_back = net.endpoint();
        net.connect(x_end.id(), o_back.id());
        settle(
            &mut net,
            &mut [(&mut x_end, &mut x), (&mut o_back, &mut o)],
            3,
        );
        assert_eq!(x.peers(), [(o_back.id(), Seat(1))], "afresh {afresh}");
        assert_eq!(o.turn(), 3, "afresh {afresh}");
        assert_eq!(o.hashes(), x.hashes(), "afresh {afresh}");
        assert!(o.my_turn(), "afresh {afresh}");
        o.command(&mut o_back, 2).expect("O's turn");
        settle(
            &mut net,
            &mut [(&mut x_end, &mut x), (&mut o_back, &mut o)],
            1,
        );
        assert_eq!((x.turn(), x.hashes()), (4, o.hashes()));
        assert_eq!(x.rules(), o.rules());
    }
}

#[test]
fn a_session_started_afresh_on_its_turn_waits_for_its_catch_up() {
    // X and O play two turns, then X's machine starts again, X to play.
    let mut net = MemoryNetwork::new();
    let (mut x_end, mut o_end) = (net.endpoint(), net.endpoint());
    let mut x = session(made(), 0, TicTacToe::new());
    let mut o = session(made(), 1, TicTacToe::new());
    net.connect(x_end.id(), o_end.id());
    settle(
        &mut net,
        &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
        2,
    );
    x.command(&mut x_end, 4).expect("X's turn");
    settle(
        &mut net,
        &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
        1,
    );
    o.command(&mut o_end, 0).expect("O's turn");
    settle(
        &mut net,
        &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
        1,
    );
    x_end.disconnect(o_end.id());
    settle(
        &mut net,
        &mut [(&mut x_end, &mut x), (&mut o_end, &mut o)],
        2,
    );

    let mut x = session(made(), 0, TicTacToe::new());
    let mut back = net.endpoint();
    net.connect(back.id(), o_end.id());
    // Its board is empty and X moves first, but it hasn't heard from O,
    // then has heard O played two turns it lacks: it waits.
    for step in 0..2 {
        settle(
            &mut net,
            &mut [(&mut back, &mut x), (&mut o_end, &mut o)],
            1,
        );
        assert!(!x.my_turn(), "step {step}");
        assert_eq!(
            x.command(&mut back, 1),
            Err(CommandError::Waiting),
            "step {step}"
        );
    }
    settle(
        &mut net,
        &mut [(&mut back, &mut x), (&mut o_end, &mut o)],
        1,
    );
    assert_eq!((x.turn(), x.hashes()), (2, o.hashes()));
    assert!(x.my_turn());
    x.command(&mut back, 8).expect("X's turn, caught up");
    settle(
        &mut net,
        &mut [(&mut back, &mut x), (&mut o_end, &mut o)],
        1,
    );
    assert_eq!((o.turn(), o.hashes()), (3, x.hashes()));
    assert_eq!(o.stop(), None);
}

#[test]
fn another_build_is_refused_on_both_ends_naming_what_differs() {
    let mut net = MemoryNetwork::new();
    let (mut a, mut b) = (net.endpoint(), net.endpoint());
    let mut x = session(made(), 0, TicTacToe::new());
    let mut o = session(
        Made::new("tic-tac-toe 2", ContentHash(0x77)),
        1,
        TicTacToe::new(),
    );
    net.connect(a.id(), b.id());
    settle(&mut net, &mut [(&mut a, &mut x), (&mut b, &mut o)], 2);
    let refused = |session: &LockstepSession<TicTacToe>, peer: PeerId| match session.stop() {
        Some(Stop::Refused {
            peer: by,
            why: Refusal::Build(mismatch),
        }) if *by == peer => mismatch.to_string(),
        other => panic!("not refused for its build: {other:?}"),
    };
    assert_eq!(
        refused(&x, b.id()),
        "made with game \"tic-tac-toe 2\"; this build: game \"tic-tac-toe 1\""
    );
    assert_eq!(
        refused(&o, a.id()),
        "made with game \"tic-tac-toe 1\"; this build: game \"tic-tac-toe 2\""
    );
    assert!(x.command(&mut a, 4).is_err());
}
