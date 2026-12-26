//! The rules under random input: 500 moves of any presses never panic,
//! and the same seed and presses give the same hash, whether stepped as a
//! [`Round`] or through [`Offline`] and its record.

use proptest::prelude::*;
use shuyi::core::prelude::{ActionId, SeatInput, TickInput, TickRecord, TickSim, tick::replay};
use trails::Own;
use trails::rules::{Offline, Round};

/// The game's own part, from its files.
fn own() -> Own {
    trails::game()
        .data()
        .unwrap_or_else(|e| panic!("{e:?}"))
        .own
}

/// A seat's input: each of the game's six actions pressed or not (`bits`).
fn seat(bits: u8) -> SeatInput {
    let pressed = (0..6)
        .filter(|i| bits & (1 << i) != 0)
        .map(ActionId)
        .collect();
    SeatInput::new(pressed, Vec::new(), Vec::new())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn random_presses_over_500_moves_never_panic_and_hash_the_same_twice(
        seed in any::<u64>(),
        moves in proptest::collection::vec(proptest::collection::vec(any::<u8>(), 8), 500),
    ) {
        let own = own();
        let play = || {
            let mut round = Round::new(&own.arena, &own.tuning, seed);
            let mut hashes = Vec::new();
            for presses in &moves {
                let input = TickInput::new(presses.iter().map(|&b| seat(b)).collect());
                round.step(&input);
                hashes.push(round.hash());
                // Every rider still riding is on a free cell of its own.
                for rider in round.riders().iter().filter(|r| r.riding) {
                    let others = round.riders().iter()
                        .filter(|o| o.riding && o.seat != rider.seat && o.pos == rider.pos)
                        .count();
                    prop_assert_eq!(others, 0);
                }
            }
            Ok(hashes)
        };
        let first = play()?;
        prop_assert_eq!(first, play()?);
    }

    #[test]
    fn a_record_replays_through_offline_to_the_same_hashes_twice(
        seed in any::<u64>(),
        presses in proptest::collection::vec(prop_oneof![7 => Just(0u8), 1 => any::<u8>()], 2_000),
    ) {
        let own = own();
        let made = trails::made();
        let mut record = TickRecord::new(made.clone(), seed);
        for &bits in &presses {
            record.push(TickInput::one(seat(bits)));
        }
        let play = || {
            let mut offline = Offline::new(&own.arena, &own.tuning, seed, 1)
                .unwrap_or_else(|e| panic!("{e}"));
            replay(&mut offline, &record, &made).unwrap_or_else(|e| panic!("{e}"))
        };
        let first = play();
        prop_assert_eq!(first.len(), presses.len());
        prop_assert_eq!(first, play());
    }
}
