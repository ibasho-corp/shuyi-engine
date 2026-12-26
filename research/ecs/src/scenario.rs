//! The workload every candidate runs, as plain values and pure functions
//! that name no store (the kit rule the ADR writes down: a kit is plain
//! values and pure functions, and each store wraps them in its own
//! systems).
//!
//! Integers only, no floats (`AGENTS.md` rule 5). A step is, in order:
//!
//! 0. **tick:** `Clock::tick += 1`;
//! 1. **churn**, when [`churns`] (every [`CHURN_EVERY`] ticks):
//!    1. despawn every live unit for which [`despawns`] holds;
//!    2. on every surviving unit for which [`toggles`] holds, insert
//!       [`Heavy`] if it has none, remove it if it has one;
//!    3. spawn as many units as were despawned, one at a time, each with
//!       the next [`Unit`] of [`NextUnit`] and the components [`spawn`]
//!       gives it;
//! 2. **move**, every unit for which [`moves`] holds (a [`Heavy`] unit
//!    moves on even ticks only): [`advance`] gives its new [`Pos`], and a
//!    new [`Vel`] only when it bounced off an edge; the store writes `Vel`
//!    only then (change detection counts writes);
//! 3. **collide:** gather `(cell_of(pos), unit, handle)` for every unit,
//!    hand them to [`pairs`], and [`resolve`] each pair it returns, in that
//!    order (both units' `Vel` and `Hits` are written);
//! 4. **count:** a fresh [`Tally`]: [`Tally::count`] for every unit, then
//!    `heavy` (units with [`Heavy`]), `fresh_heavy` (units whose `Heavy`
//!    was inserted, by a spawn or a toggle, since the last count) and
//!    `turned` (units whose `Vel` was written, by a spawn, a bounce or a
//!    collision, since the last count). The first count, on tick 1, sees
//!    the units [`start`] spawned as inserted and written.
//!
//! Nothing here depends on the order a store iterates in: who despawns,
//! toggles and spawns is a function of the seed, the tick and the unit's
//! id, and collisions are paired in the order of `(cell, unit)`.
//!
//! A world is saved (to text) only between steps and after at least one:
//! the count, last in a step, has then seen every write, so nothing is
//! pending for change detection and the [`Dump`] carries none.

use alloc::vec;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// The side of a collision cell, and of a row of the tally, in world units.
pub const CELL: i32 = 16;
/// Every how many ticks the world churns ([`churns`]).
pub const CHURN_EVERY: u64 = 10;
/// The largest speed on one axis, in world units per tick.
pub const MAX_SPEED: i32 = 3;
/// One unit in this many is spawned [`Heavy`] ([`spawn`]).
pub const HEAVY_ONE_IN: u64 = 3;
/// One unit in about this many despawns at a churn ([`despawns`]).
pub const DESPAWN_ONE_IN: u64 = 8;
/// One surviving unit in about this many toggles [`Heavy`] at a churn
/// ([`toggles`]).
pub const TOGGLE_ONE_IN: u64 = 6;

/// A unit's position, in world units: `0 <= x < width`, `0 <= y < height`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Pos {
    /// Left to right.
    pub x: i32,
    /// Top to bottom.
    pub y: i32,
}

/// A unit's velocity, in world units per tick, each axis within
/// `-MAX_SPEED..=MAX_SPEED`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Vel {
    /// Along x.
    pub dx: i32,
    /// Along y.
    pub dy: i32,
}

/// A unit's game-level id, handed out by [`NextUnit`] and never reused.
/// Not the store's entity id: the canonical dump is sorted by it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct Unit(pub u32);

/// How many collisions a unit has been in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Hits(pub u32);

/// A marker: the unit moves on even ticks only. About a third of the
/// units hold it, so queries filter with and without it, and the churn
/// inserts and removes it (an archetype move, `Added`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Heavy;

/// A resource: the world's seed and size, fixed at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Params {
    /// What every draw is a function of.
    pub seed: u64,
    /// The world's width in world units, a multiple of [`CELL`].
    pub width: i32,
    /// The world's height in world units, a multiple of [`CELL`].
    pub height: i32,
}

/// A resource: how many steps have run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Clock {
    /// 0 at the start, 1 during and after the first step.
    pub tick: u64,
}

/// A resource: the next [`Unit`] to hand out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct NextUnit(pub u32);

/// A resource: what the count system found, rebuilt every step.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Tally {
    /// Live units.
    pub units: u32,
    /// Live units holding [`Heavy`].
    pub heavy: u32,
    /// The sum of every live unit's [`Hits`].
    pub hits: u64,
    /// Live units whose [`Heavy`] was inserted since the last count.
    pub fresh_heavy: u32,
    /// Live units whose [`Vel`] was written since the last count.
    pub turned: u32,
    /// Live units per row of cells, top to bottom ([`row_of`]).
    pub rows: Vec<u32>,
}

impl Tally {
    /// An empty tally for a world of `params`' size.
    pub fn new(params: &Params) -> Self {
        Self {
            rows: vec![0; rows(params)],
            ..Self::default()
        }
    }

    /// Counts one live unit into `units`, `hits` and `rows`. The order
    /// units are counted in doesn't matter.
    pub fn count(&mut self, params: &Params, pos: Pos, hits: Hits) {
        self.units += 1;
        self.hits += u64::from(hits.0);
        self.rows[row_of(params, pos)] += 1;
    }
}

/// What a new unit is spawned with ([`spawn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spawn {
    /// Its id.
    pub unit: Unit,
    /// Where it starts.
    pub pos: Pos,
    /// How it moves.
    pub vel: Vel,
    /// Whether it holds [`Heavy`].
    pub heavy: bool,
}

/// A world at its start ([`start`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    /// The world's seed and size.
    pub params: Params,
    /// The next id to hand out (`units`).
    pub next_unit: NextUnit,
    /// The units, `Unit(0)` to `Unit(units - 1)`, spawned in this order.
    pub spawns: Vec<Spawn>,
}

/// One unit of the canonical dump.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Row {
    /// Its id.
    pub unit: Unit,
    /// Its position.
    pub pos: Pos,
    /// Its velocity.
    pub vel: Vel,
    /// Its collisions.
    pub hits: Hits,
    /// Whether it holds [`Heavy`].
    pub heavy: bool,
}

/// The canonical dump of a world: the resources, and every unit's
/// components sorted by [`Unit`]. Two stores agree on the game when their
/// dumps are equal; the canonical hash is its `state_hash`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Dump {
    /// The seed and size.
    pub params: Params,
    /// The tick.
    pub clock: Clock,
    /// The next id.
    pub next_unit: NextUnit,
    /// The last count.
    pub tally: Tally,
    /// Every unit, sorted by `unit`.
    pub rows: Vec<Row>,
}

impl Dump {
    /// Sorts the rows by [`Unit`], so a store may gather them in any order.
    #[must_use]
    pub fn sorted(mut self) -> Self {
        self.rows.sort_unstable_by_key(|row| row.unit);
        self
    }
}

/// One step of SplitMix64.
pub fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A draw that is a function of `a` and `b` alone.
pub fn mix(a: u64, b: u64) -> u64 {
    let mut state = a ^ b.wrapping_mul(0xd6e8_feb8_6659_fd93);
    splitmix64(&mut state)
}

/// The seed and size of a world of `units`: the smallest square of at
/// least 4 by 4 cells with at most two units per cell on average.
pub fn params(seed: u64, units: usize) -> Params {
    let mut side: usize = 4;
    while side * side * 2 < units {
        side += 1;
    }
    let size = i32::try_from(side).unwrap_or(i32::MAX / CELL) * CELL;
    Params {
        seed,
        width: size,
        height: size,
    }
}

/// How many rows of cells a world of `params` has.
pub fn rows(params: &Params) -> usize {
    usize::try_from(params.height / CELL).unwrap_or(0)
}

/// The world at its start: `units` units from `Unit(0)` up.
pub fn start(seed: u64, units: usize) -> Start {
    let params = params(seed, units);
    let count = u32::try_from(units).unwrap_or(u32::MAX);
    Start {
        params,
        next_unit: NextUnit(count),
        spawns: (0..count).map(|k| spawn(&params, Unit(k))).collect(),
    }
}

/// What unit `unit` is spawned with: a function of the seed and its id.
pub fn spawn(params: &Params, unit: Unit) -> Spawn {
    let mut state = mix(params.seed, u64::from(unit.0));
    let mut draw = |below: u64| splitmix64(&mut state) % below;
    let span = (2 * MAX_SPEED + 1) as u64;
    let x = draw(params.width as u64) as i32;
    let y = draw(params.height as u64) as i32;
    let dx = draw(span) as i32 - MAX_SPEED;
    let dy = draw(span) as i32 - MAX_SPEED;
    let heavy = draw(HEAVY_ONE_IN) == 0;
    Spawn {
        unit,
        pos: Pos { x, y },
        vel: Vel { dx, dy },
        heavy,
    }
}

/// Whether this tick churns.
pub fn churns(clock: &Clock) -> bool {
    clock.tick.is_multiple_of(CHURN_EVERY)
}

/// Whether `unit` despawns at this tick's churn.
pub fn despawns(params: &Params, clock: &Clock, unit: Unit) -> bool {
    mix(mix(params.seed, clock.tick), u64::from(unit.0)).is_multiple_of(DESPAWN_ONE_IN)
}

/// Whether surviving `unit` toggles [`Heavy`] at this tick's churn.
pub fn toggles(params: &Params, clock: &Clock, unit: Unit) -> bool {
    let salt = 0x7067_6c65_6176_7900;
    mix(mix(params.seed ^ salt, clock.tick), u64::from(unit.0)).is_multiple_of(TOGGLE_ONE_IN)
}

/// Whether a unit moves this tick: a [`Heavy`] one on even ticks only.
pub fn moves(clock: &Clock, heavy: bool) -> bool {
    !heavy || clock.tick.is_multiple_of(2)
}

/// One axis of [`advance`]: the new coordinate and speed, and whether it
/// bounced.
fn advance_axis(at: i32, speed: i32, size: i32) -> (i32, i32, bool) {
    let next = at + speed;
    if next < 0 {
        (-next, -speed, true)
    } else if next >= size {
        (2 * (size - 1) - next, -speed, true)
    } else {
        (next, speed, false)
    }
}

/// A unit's move: its new position, and its new velocity if it bounced
/// off an edge (`None` when its velocity is unchanged and not written).
pub fn advance(params: &Params, pos: Pos, vel: Vel) -> (Pos, Option<Vel>) {
    let (x, dx, bounced_x) = advance_axis(pos.x, vel.dx, params.width);
    let (y, dy, bounced_y) = advance_axis(pos.y, vel.dy, params.height);
    let bounced = bounced_x || bounced_y;
    (Pos { x, y }, bounced.then_some(Vel { dx, dy }))
}

/// The cell a position is in, row-major.
pub fn cell_of(params: &Params, pos: Pos) -> u32 {
    let per_row = params.width / CELL;
    u32::try_from((pos.y / CELL) * per_row + pos.x / CELL).unwrap_or(u32::MAX)
}

/// The row of cells a position is in, for [`Tally::rows`].
pub fn row_of(params: &Params, pos: Pos) -> usize {
    let row = usize::try_from(pos.y / CELL).unwrap_or(0);
    row.min(rows(params).saturating_sub(1))
}

/// The colliding pairs among `occupants`, each `(cell, unit, handle)`
/// where `handle` is the store's own (an entity, an index): sorts them by
/// `(cell, unit)` and pairs neighbours within a cell, the first with the
/// second, the third with the fourth, and so on; an odd one out is left
/// alone. So the pairs, and their order, never depend on the order the
/// store gathered them in.
pub fn pairs<H: Copy>(occupants: &mut [(u32, Unit, H)]) -> Vec<(H, H)> {
    occupants.sort_unstable_by_key(|&(cell, unit, _)| (cell, unit));
    let mut found = Vec::new();
    let mut k = 0;
    while k + 1 < occupants.len() {
        let (cell_a, _, a) = occupants[k];
        let (cell_b, _, b) = occupants[k + 1];
        if cell_a == cell_b {
            found.push((a, b));
            k += 2;
        } else {
            k += 1;
        }
    }
    found
}

/// One collision: the two units swap velocities and each gains a hit.
/// Both units' `Vel` and `Hits` count as written.
pub fn resolve(a: (&mut Vel, &mut Hits), b: (&mut Vel, &mut Hits)) {
    core::mem::swap(a.0, b.0);
    a.1.0 += 1;
    b.1.0 += 1;
}

/// [`resolve`] over values, for a store that can't lend two units' parts
/// at once: what `a` and `b` become.
pub fn resolved(a: (Vel, Hits), b: (Vel, Hits)) -> ((Vel, Hits), (Vel, Hits)) {
    ((b.0, Hits(a.1.0 + 1)), (a.0, Hits(b.1.0 + 1)))
}
