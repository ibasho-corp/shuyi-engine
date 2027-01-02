//! The toy dot's golden table (ticket 2137), `tests/golden/tick.ron`: a
//! record of the dot, held, tapped and turned, written as a game writes
//! one, and the state's hash after each of its steps through
//! `tick::replay`. CI checks it natively on x64 and ARM64 (`test`) and on
//! wasm32 under wasmtime (`determinism`): a record made on one replays the
//! same on the others.
//!
//! The record's stamp is a fixed one, so the table moves only when the
//! dot's rules, the record's text or the hash do, never at a release.
//!
//! The numbers' golden table (ticket 2139), `tests/golden/fx.ron`: each
//! operator of `Fixed<F>` at its edges, square roots, lengths, `normalize`,
//! `atan2`, `acos`, the `Fx` sine and `Lerp`, as raw integers, checked on
//! the same three targets. Ticket 2172 added the products toward zero and
//! moved the sine, `from_angle` and `normalize` onto them (ADR-0199).
//!
//! The arena's rows in the same table (ticket 2170): the `state_hash` of
//! the dump and of the RON of an arena after a fixed script of inserts and
//! removes, so its ids, its order and its saved form are the same on all
//! three.
//!
//! The large numbers' rows (ticket 2798): each operation of `BigNum` where it
//! cuts, and a count that grows as an idle game's does.

use shuyi_core::fx::int::atan2_turn16;
use shuyi_core::made::Made;
use shuyi_core::tick::{self, ActionId, SeatInput, TickInput, TickRecord, TickSim};
use shuyi_core::toy::{DOWN, Dot, LEFT, RIGHT, UP};
use shuyi_core::{Angle, Arena, BigNum, Fixed, Fx, FxVec2, Id, Lerp, state_hash};

/// The record's stamp, of no real build.
const STAMP: &str = r#"(engine:"golden",game:"dot",content:"0000000000000000")"#;

/// One step's input of seat 0.
fn step(pressed: &[ActionId], held: &[ActionId], released: &[ActionId]) -> TickInput {
    TickInput::one(SeatInput::new(
        pressed.to_vec(),
        held.to_vec(),
        released.to_vec(),
    ))
}

/// The record: Right held 20 steps, an Up tapped, Down held and Left
/// pressed over it, then let go one at a time.
fn record(made: Made) -> TickRecord {
    let mut record = TickRecord::new(made, 1);
    let mut steps = |n: usize, input: TickInput| {
        for _ in 0..n {
            record.push(input.clone());
        }
    };
    steps(1, step(&[RIGHT], &[RIGHT], &[]));
    steps(19, step(&[], &[RIGHT], &[]));
    steps(1, step(&[], &[], &[RIGHT]));
    steps(1, step(&[UP], &[], &[]));
    steps(1, step(&[], &[], &[UP]));
    steps(1, step(&[DOWN], &[DOWN], &[]));
    steps(6, step(&[], &[DOWN], &[]));
    steps(1, step(&[LEFT], &[LEFT, DOWN], &[]));
    steps(4, step(&[], &[LEFT, DOWN], &[]));
    steps(1, step(&[], &[DOWN], &[LEFT]));
    steps(4, step(&[], &[DOWN], &[]));
    steps(1, step(&[], &[], &[DOWN]));
    steps(3, step(&[], &[], &[]));
    record
}

#[test]
fn the_dots_record_replays_to_its_golden_hashes() {
    let made: Made = ron::from_str(STAMP).unwrap_or_else(|e| panic!("{e}"));
    let record = record(made.clone());
    let mut golden = shuyi_assets::golden!("tests/golden/tick.ron");
    let text = ron::to_string(&record).unwrap_or_else(|e| panic!("{e}"));
    golden.check("record", text);
    let mut dot = Dot::default();
    let hashes = tick::replay(&mut dot, &record, &made).unwrap_or_else(|e| panic!("{e}"));
    golden.check("step 000", Dot::default().hash().unwrap());
    for (i, hash) in hashes.iter().enumerate() {
        golden.check(format!("step {:03}", i + 1), hash);
    }
    golden.check("end", &dot);
    golden.assert();
}

/// Raw values at the edges and between them.
const EDGES: [i32; 9] = [
    i32::MIN,
    -1_000_000_007,
    -384,
    -1,
    0,
    1,
    385,
    999_999_937,
    i32::MAX,
];

#[test]
fn the_numbers_give_their_golden_values() {
    let mut golden = shuyi_assets::golden!("tests/golden/fx.ron");
    for (i, &a) in EDGES.iter().enumerate() {
        let x = Fx::from_raw(a);
        let row = |op: &str| format!("fx {i} {op}");
        golden.check(row("neg"), (-x).raw());
        golden.check(row("abs"), x.abs().raw());
        golden.check(
            row("floor ceil round"),
            format_args!("{} {} {}", x.floor().raw(), x.ceil().raw(), x.round().raw()),
        );
        golden.check(row("sqrt"), x.sqrt().raw());
        golden.check(
            row("sqrt at 12 bits"),
            Fixed::<12>::from_raw(a).sqrt().raw(),
        );
        golden.check(
            row("to 12 and 4 bits"),
            format_args!("{} {}", x.convert::<12>().raw(), x.convert::<4>().raw()),
        );
        golden.check(row("acos"), Angle::acos(x).steps());
        for (j, &b) in EDGES.iter().enumerate() {
            let y = Fx::from_raw(b);
            let quotient = x
                .checked_div(y)
                .map_or(String::from("none"), |q| q.raw().to_string());
            golden.check(
                format!("fx {i} {j} + - * /"),
                format_args!(
                    "{} {} {} {} {quotient}",
                    (x + y).raw(),
                    (x - y).raw(),
                    (x * y).raw(),
                    x.saturating_div(Fx::from_raw(b | 1)).raw()
                ),
            );
            golden.check(
                format!("fx {i} {j} toward zero * /"),
                format_args!(
                    "{} {}",
                    x.mul_toward_zero(y).raw(),
                    x.div_toward_zero(Fx::from_raw(b | 1)).raw()
                ),
            );
            let v = FxVec2::new(x, y);
            golden.check(
                format!("vec {i} {j} length normalize angle"),
                format_args!(
                    "{} {:?} {} {}",
                    v.length().raw(),
                    v.normalize(Fx::from_px(3)).floor_px(),
                    v.angle().steps(),
                    atan2_turn16(b.into(), a.into())
                ),
            );
            golden.check(
                format!("mix {i} {j}"),
                format_args!(
                    "{} {}",
                    Fx::mix(x, y, 21_845).raw(),
                    Fx::mix(x, y, -9_000).raw()
                ),
            );
        }
    }
    for a in (0..=255).map(Angle::new) {
        golden.check(
            format!("angle {:03}", a.steps()),
            format_args!(
                "{} {} {:?}",
                a.sin_fx().raw(),
                a.cos_fx().raw(),
                FxVec2::from_angle(a, Fx::from_px(1000)).floor_px()
            ),
        );
    }
    arena_rows(&mut golden);
    golden.assert();
}

/// A thing of the arena's script.
#[derive(Debug, serde::Serialize)]
struct Mote {
    at: FxVec2,
    hp: i32,
}

/// The arena's rows, in the numbers' table.
fn arena_rows(golden: &mut shuyi_assets::golden::Golden) {
    let mut arena = Arena::new();
    let mut ids: Vec<Id<Mote>> = Vec::new();
    // Ninety-two steps: an insert each, but every fourth removes the
    // oldest live value, and the 42nd clears them all.
    for step in 0..92_i32 {
        if step == 41 {
            arena.clear();
            ids.clear();
        } else if step % 4 == 3 && !ids.is_empty() {
            let id = ids.remove(0);
            arena.remove(id);
        } else {
            let at = FxVec2::new(Fx::from_px(step), Fx::from_raw(step * -37));
            ids.push(arena.insert(Mote { at, hp: step * 3 }));
        }
    }
    let hash = |value: &str| state_hash(value).unwrap_or_else(|e| panic!("{e}"));
    let dump = arena.dump();
    let text = ron::to_string(&arena).unwrap_or_else(|e| panic!("{e}"));
    golden.check(
        "arena script",
        format_args!(
            "{} live, next {:?}",
            arena.len(),
            arena.insert(Mote {
                at: FxVec2::ZERO,
                hp: 0
            })
        ),
    );
    golden.check("arena dump hash", hash(&dump));
    golden.check("arena ron hash", hash(&text));
}

#[test]
fn large_numbers_cut_to_their_golden_values() {
    let mut golden = shuyi_assets::golden!("tests/golden/bignum.ron");
    let n = |digits: i64, power: i32| BigNum::from((digits, power));
    let (a, b) = (
        n(987_654_321_987_654_321, 281),
        n(-123_456_789_012_345_678, 270),
    );
    for (name, value) in [
        ("sum", a + b),
        ("difference", a - b),
        ("product", a * b),
        ("quotient", a / b),
        ("power", n(115, -2).pow(1_000)),
        ("largest", a.pow(u32::MAX)),
    ] {
        golden.check(name, format_args!("{value} {:?}", value.parts()));
    }
    // A thousand steps, each 7% more than the last and a little over.
    let mut count = BigNum::ONE;
    for step in 1..=1_000 {
        count = count * n(107, -2) + BigNum::ONE / BigNum::new(step);
    }
    golden.check("grown", format_args!("{:?}", count.parts()));
    let hash = state_hash(&count).unwrap_or_else(|e| panic!("{e}"));
    golden.check("grown hash", hash);
    golden.assert();
}
