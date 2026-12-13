//! Two copies of the stage played in lockstep over the in-memory network
//! (ticket 1140): the commands of a whole play, a random bot's against the
//! chaser's, each played by the end whose side moves, under seeded faults
//! that delay, stall and cut the link. Both ends end with the same hashes,
//! the last the hash of the stage the commands leave when replayed alone.

use hello_grid::Hello;
use hello_grid::rules::{Chase, Command, Side, Stage};
use shuyi::core::prelude::{Bot, RandomBot, Sides, TurnRules, play, state_hash};
use shuyi::net::lockstep::{LockstepSession, Seat, Setup};
use shuyi::net::{Faults, MemoryNetwork};

/// The most steps of the network a play may take.
const MOST_STEPS: u32 = 5_000;

/// Your piece is seat 0, the foe seat 1.
fn whose_turn(stage: &Stage) -> Seat {
    match stage.side_to_move() {
        Side::Hero => Seat(0),
        Side::Foe => Seat(1),
    }
}

/// Stage `seed` and the commands of a whole play of it.
fn scripted(seed: u64) -> (Stage, Vec<Command>) {
    let game = Hello::load().unwrap_or_else(|e| panic!("{e:?}"));
    let stage = Stage::new(&game.stage_map, seed).unwrap_or_else(|e| panic!("{e}"));
    let mut hero = RandomBot::new(seed);
    let mut bots: [(Side, &mut dyn Bot<Stage>); 2] =
        [(Side::Hero, &mut hero), (Side::Foe, &mut Chase)];
    let commands = play(&mut stage.clone(), &mut bots, 200)
        .unwrap_or_else(|e| panic!("seed {seed}: {e}"))
        .commands;
    (stage, commands)
}

#[test]
fn two_stages_in_lockstep_under_faults_end_with_the_same_hashes() {
    for seed in [1, 2, 3] {
        let (stage, script) = scripted(seed);
        let faults = Faults::none()
            .with_seed(seed)
            .with_delay_max(4)
            .with_stall(30, 5)
            .with_cut(10);
        let mut net = MemoryNetwork::with_faults(faults);
        let (mut a, mut b) = (net.endpoint(), net.endpoint());
        let setup = Setup::new(hello_grid::made(), seed);
        let session = |setup| LockstepSession::new(stage.clone(), setup, whose_turn);
        let mut hero = session(setup.clone()).unwrap_or_else(|e| panic!("{e}"));
        let mut foe = session(setup.with_seat(Seat(1))).unwrap_or_else(|e| panic!("{e}"));
        let mut to_play = script.iter().copied().peekable();
        for _ in 0..MOST_STEPS {
            net.step();
            hero.update(&mut a);
            foe.update(&mut b);
            // A cut link is linked again.
            net.connect(a.id(), b.id());
            let Some(&command) = to_play.peek() else {
                if foe.turn() == hero.turn() {
                    break;
                }
                continue;
            };
            let played = if hero.my_turn() {
                hero.command(&mut a, command)
            } else if foe.my_turn() {
                foe.command(&mut b, command)
            } else {
                continue;
            };
            played.unwrap_or_else(|e| panic!("seed {seed}: {command:?}: {e}"));
            to_play.next();
        }

        assert_eq!(to_play.peek(), None, "seed {seed}: the play didn't end");
        assert_eq!((hero.stop(), foe.stop()), (None, None), "seed {seed}");
        assert_eq!(hero.hashes(), foe.hashes(), "seed {seed}");
        let played: Vec<Command> = foe.played().iter().map(|p| p.command).collect();
        assert_eq!(played, script, "seed {seed}");
        let mut alone = stage.clone();
        for command in &script {
            alone
                .apply(command)
                .unwrap_or_else(|e| panic!("{command:?}: {e}"));
        }
        assert_eq!(
            hero.hashes().last(),
            state_hash(&alone).ok().as_ref(),
            "seed {seed}"
        );
        assert!(foe.rules().outcome().is_some(), "seed {seed}");
    }
}
