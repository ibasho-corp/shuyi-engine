//! The golden tables. The floors' (ticket 2119), `tests/golden/carve.ron`,
//! holds the state hash of the rooms of a few seeds.
//!
//! The noise's golden table (ticket 2118), `tests/golden/noise.ron`: 12 × 12
//! samples from `(-6, -6)` of each kind, with one octave and four, at
//! periods 8 and 13, for two seeds. CI checks it natively on x64 and ARM64
//! (`test`) and on wasm32 under wasmtime (`determinism`): a seed gives the
//! same map on every target.
//!
//! A row that moves is a break (ADR-0185): a game's seeded map would come
//! out another way. Its PR blesses the table with `cargo xtask golden
//! --bless` and carries a `Breaking:` line.

use shuyi_core::grid::Pos;
use shuyi_core::{SimRng, state_hash};
use shuyi_procgen::{Noise, NoiseKind, RoomRules, rooms};

#[test]
fn the_noise_gives_its_golden_samples() {
    let mut golden = shuyi_assets::golden!("tests/golden/noise.ron");
    for seed in [0u64, 0xDEAD_BEEF] {
        for (kind, name) in [
            (NoiseKind::Value, "value"),
            (NoiseKind::Gradient, "gradient"),
        ] {
            for octaves in [1u8, 4] {
                for period in [8u16, 13] {
                    let noise = Noise::new(kind, period)
                        .and_then(|n| n.with_octaves(octaves))
                        .and_then(|n| n.with_gain_percent(50))
                        .unwrap_or_else(|e| panic!("{e}"));
                    let grid = noise.grid(seed, Pos::new(-6, -6), 12, 12);
                    // A sample's raw value, as its serde writes it: the table
                    // didn't move when samples became `Fixed<16>`.
                    let samples: Vec<String> =
                        grid.cells().iter().map(|n| n.raw().to_string()).collect();
                    golden.check(
                        format!("{seed:016x} {name} octaves {octaves} period {period:02}"),
                        samples.join(" "),
                    );
                }
            }
        }
    }
    golden.assert();
}

#[test]
fn the_rooms_give_their_golden_floors() {
    let mut golden = shuyi_assets::golden!("tests/golden/carve.ron");
    for seed in 1u64..=4 {
        let made = rooms(48, 32, &RoomRules::default(), &mut SimRng::new(seed));
        let hash = state_hash(&made).unwrap_or_else(|e| panic!("{e}"));
        golden.check(format!("rooms seed {seed}"), hash.to_string());
    }
    golden.assert();
}
