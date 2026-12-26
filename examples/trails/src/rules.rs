//! The rules of trails, pure and deterministic over the engine's
//! [`TickSim`] (ADR-0148): riders on a grid arena, each leaving a solid
//! trail behind it, the last one riding winning the round. No clock, no
//! I/O and no float.
//!
//! They come in two speeds:
//!
//! - [`Round`]: one round, a `TickSim` in which **each step moves every
//!   living rider one cell**. A room on a server steps it 15 times a
//!   second, and so does a client following one.
//! - [`Offline`]: a `TickSim` for one machine, stepped 60 times a second
//!   by the engine's `TickDriver`. It latches the players' turns at each of
//!   its steps, fills the other seats with [`bot_input`] and steps its
//!   `Round` once every `60 / moves_per_second` of them, runs the pause
//!   between rounds and counts the wins. Its luck is its own seeded
//!   [`SimRng`], so a record of seat 0's steps replays exactly.
#![deny(clippy::float_arithmetic)]

use serde::{Deserialize, Serialize};
use shuyi::assets::format::AssetKind;
use shuyi::core::STEPS_PER_SECOND;
use shuyi::core::prelude::{
    ActionId, Dir, Grid, Pos, SeatInput, SimRng, TerrainId, TickInput, TickSim, tick,
};
use shuyi::prelude::UiAction;
use shuyi::prelude::grid::{GridMap, MapFeature, MapFormat, grid_map};
use shuyi::ui::tick::ActionIds;

use crate::bots::bot_input;

/// Floor: riders ride on it.
pub const FLOOR: TerrainId = TerrainId(0);
/// A wall: a rider crashes on it.
pub const WALL: TerrainId = TerrainId(1);

/// Each terrain's id in a `.map` legend, by [`TerrainId`].
pub const TERRAIN_NAMES: [&str; 2] = ["floor", "wall"];

/// The widest arena: 64 cells of 6 pixels, 384 of the screen's 400.
pub const MAX_WIDTH: u16 = 64;
/// The tallest arena: 36 cells of 6 pixels, 216 of the screen's 240 under
/// the line of wins.
pub const MAX_HEIGHT: u16 = 36;

/// The terrain a legend's id names.
pub fn terrain_named(name: &str) -> Option<TerrainId> {
    let index = TERRAIN_NAMES.iter().position(|&n| n == name)?;
    u16::try_from(index).ok().map(TerrainId)
}

/// What a `.map` tile may hold besides its terrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feature {
    /// The rider of this seat (0 to 7) starts here, facing the arena's
    /// middle.
    Spawn(u8),
}

impl MapFeature for Feature {}

/// The `.map` format of an arena: one tile look, at most 64 tiles a side
/// (the rules then hold it to [`MAX_WIDTH`] × [`MAX_HEIGHT`]).
pub const FORMAT: MapFormat<'static> = MapFormat::new(&[grid_map::DEFAULT_TILES], 64);

/// An arena as its file reads.
pub type ArenaMap = GridMap<TerrainId, Feature>;

/// The numbers of the game, `files/tuning.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "tools", derive(schemars::JsonSchema))]
pub struct Tuning {
    /// The moves a rider makes a second: a divisor of 60.
    pub moves_per_second: u32,
    /// The moves after which a round ends with no winner.
    pub max_round_steps: u32,
    /// The moves between the end of a round and the next.
    pub pause_steps: u32,
    /// Whether a crashed rider's trail vanishes at once.
    pub clear_on_crash: bool,
    /// The most cells a bot's flood fill counts.
    pub bot_look: u32,
    /// How often, in a thousand moves, a bot picks at random among its
    /// safe moves instead of the best.
    pub bot_mistake_per_mille: u32,
}

impl Tuning {
    /// Whether these numbers make a game: `moves_per_second` divides 60, a
    /// round lasts at least a move, and a bot errs at most a thousand
    /// times in a thousand.
    pub fn check(&self) -> Result<(), String> {
        let mps = self.moves_per_second;
        if mps == 0 || !STEPS_PER_SECOND.is_multiple_of(mps) {
            return Err(format!(
                // check-text: not player text, an error in the game's files for its author
                "moves_per_second is {mps}: it must divide {STEPS_PER_SECOND} (5, 6, 10, 12, 15, 20, 30 or 60)"
            ));
        }
        if self.max_round_steps == 0 {
            // check-text: not player text, an error in the game's files for its author
            return Err("max_round_steps must be at least 1".to_owned());
        }
        if self.bot_mistake_per_mille > 1000 {
            return Err(format!(
                // check-text: not player text, an error in the game's files for its author
                "bot_mistake_per_mille is {}: at most 1000",
                self.bot_mistake_per_mille
            ));
        }
        Ok(())
    }

    /// The platform's steps between two moves.
    pub fn steps_per_move(&self) -> u32 {
        STEPS_PER_SECOND / self.moves_per_second.max(1)
    }
}

impl AssetKind for Tuning {
    const NAME: &'static str = "tuning";
}

/// The four direction actions and their directions.
fn turns_of() -> [(ActionId, Dir); 4] {
    [
        (UiAction::Up.id(), Dir::Up),
        (UiAction::Down.id(), Dir::Down),
        (UiAction::Left.id(), Dir::Left),
        (UiAction::Right.id(), Dir::Right),
    ]
}

/// The direction `action` turns a rider, if it is a direction.
pub fn dir_of(action: ActionId) -> Option<Dir> {
    turns_of()
        .iter()
        .find(|(id, _)| *id == action)
        .map(|&(_, dir)| dir)
}

/// The action that turns a rider `dir`.
pub fn action_of(dir: Dir) -> ActionId {
    let action = match dir {
        Dir::Up => UiAction::Up,
        Dir::Down => UiAction::Down,
        Dir::Left => UiAction::Left,
        Dir::Right => UiAction::Right,
    };
    action.id()
}

/// A seat's input that presses `dir`.
pub fn press(dir: Dir) -> SeatInput {
    SeatInput::new(vec![action_of(dir)], Vec::new(), Vec::new())
}

/// Where a rider starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "tools", derive(schemars::JsonSchema))]
pub struct Spawn {
    /// Its cell.
    pub pos: Pos,
    /// Its heading: towards the arena's middle.
    pub heading: Dir,
}

/// An arena the rules can ride: its terrain and a spawn for each seat
/// from 0, checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Arena {
    tiles: Grid<TerrainId>,
    spawns: Vec<Spawn>,
}

/// The heading from `pos` towards the middle of a `width × height` arena:
/// along the axis it is further from the middle on (across, on a tie).
fn inwards(pos: Pos, width: u16, height: u16) -> Dir {
    // Twice the offsets, to stay in whole numbers.
    let dx = i32::from(width) - 1 - 2 * pos.x;
    let dy = i32::from(height) - 1 - 2 * pos.y;
    if dx.abs() >= dy.abs() {
        if dx >= 0 { Dir::Right } else { Dir::Left }
    } else if dy >= 0 {
        Dir::Down
    } else {
        Dir::Up
    }
}

impl Arena {
    /// The arena of `map`. Fails unless it fits [`MAX_WIDTH`] ×
    /// [`MAX_HEIGHT`], has between 2 and 8 spawns, one for each seat from
    /// 0, each on floor whose next cell inwards is floor too.
    pub fn new(map: &ArenaMap) -> Result<Self, String> {
        let (width, height) = (map.tiles.width(), map.tiles.height());
        if width > MAX_WIDTH || height > MAX_HEIGHT {
            return Err(format!(
                // check-text: not player text, an error in the game's files for its author
                "the arena is {width} × {height} cells: at most {MAX_WIDTH} × {MAX_HEIGHT} fit the screen"
            ));
        }
        let mut seats: Vec<(u8, Pos)> = map
            .features
            .iter()
            .map(|(&pos, &Feature::Spawn(seat))| (seat, pos))
            .collect();
        seats.sort_unstable();
        let count = seats.len();
        if !(2..=tick::MAX_SEATS).contains(&count) {
            return Err(format!(
                // check-text: not player text, an error in the game's files for its author
                "the arena has {count} spawns: from 2 to {}",
                tick::MAX_SEATS
            ));
        }
        let mut spawns = Vec::with_capacity(count);
        for (n, &(seat, pos)) in seats.iter().enumerate() {
            if usize::from(seat) != n {
                return Err(format!(
                    // check-text: not player text, an error in the game's files for its author
                    "the spawns' seats must be 0 to {}, each once: seat {n} has none",
                    count - 1
                ));
            }
            let heading = inwards(pos, width, height);
            for cell in [pos, pos.step(heading)] {
                if map.tiles.get(cell) != Some(&FLOOR) {
                    return Err(format!(
                        // check-text: not player text, an error in the game's files for its author
                        "seat {seat}'s spawn at ({}, {}) needs floor on ({}, {})",
                        pos.x, pos.y, cell.x, cell.y
                    ));
                }
            }
            spawns.push(Spawn { pos, heading });
        }
        Ok(Self {
            tiles: map.tiles.clone(),
            spawns,
        })
    }

    /// Its terrain.
    pub fn tiles(&self) -> &Grid<TerrainId> {
        &self.tiles
    }

    /// Each seat's spawn, by seat.
    pub fn spawns(&self) -> &[Spawn] {
        &self.spawns
    }

    /// Its seats: one a spawn.
    pub fn seats(&self) -> usize {
        self.spawns.len()
    }
}

/// What a cell of a round holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "tools", derive(schemars::JsonSchema))]
pub enum Cell {
    /// Open floor.
    Floor,
    /// A wall.
    Wall,
    /// The trail of this seat's rider.
    Trail(u8),
}

/// A rider: its seat, its head's cell, its heading, and whether it still
/// rides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "tools", derive(schemars::JsonSchema))]
pub struct Rider {
    /// Its seat, from 0.
    pub seat: u8,
    /// Its head's cell.
    pub pos: Pos,
    /// Where it heads.
    pub heading: Dir,
    /// Whether it still rides.
    pub riding: bool,
}

/// What happened in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// This seat's rider crashed.
    Crashed {
        /// The seat.
        seat: u8,
    },
    /// The round is over: this seat won it, or nobody did.
    RoundOver {
        /// The winner, if one rider was left.
        winner: Option<u8>,
    },
    /// A round began (only [`Offline`] says so): its number, from 1.
    RoundStart {
        /// The round, from 1.
        round: u32,
    },
}

/// One round: every cell, every rider, the moves made, the tuning, the
/// seed it was made with and, once over, who won. It serializes for its
/// state hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Round {
    cells: Grid<Cell>,
    riders: Vec<Rider>,
    step: u32,
    tuning: Tuning,
    seed: u64,
    /// Whether the round is over.
    over: bool,
    /// Its winner, once over, if one rider was left.
    won: Option<u8>,
}

impl Round {
    /// The round of `arena` with `tuning`, the riders on their spawns. Its
    /// `seed` is kept for those who play it: the server's bots draw from
    /// it (2789).
    pub fn new(arena: &Arena, tuning: &Tuning, seed: u64) -> Round {
        let tiles = arena.tiles();
        let cells = tiles
            .cells()
            .iter()
            .map(|&t| if t == FLOOR { Cell::Floor } else { Cell::Wall })
            .collect();
        let cells = Grid::from_cells(tiles.width(), tiles.height(), cells)
            .unwrap_or_else(|| Grid::filled(tiles.width(), tiles.height(), Cell::Wall));
        let riders = (0..)
            .zip(arena.spawns())
            .map(|(seat, spawn)| Rider {
                seat,
                pos: spawn.pos,
                heading: spawn.heading,
                riding: true,
            })
            .collect();
        Round {
            cells,
            riders,
            step: 0,
            tuning: *tuning,
            seed,
            over: false,
            won: None,
        }
    }

    /// Every cell.
    pub fn cells(&self) -> &Grid<Cell> {
        &self.cells
    }

    /// What `pos` holds: a wall off the arena.
    pub fn cell(&self, pos: Pos) -> Cell {
        self.cells.get(pos).copied().unwrap_or(Cell::Wall)
    }

    /// Every rider, by seat.
    pub fn riders(&self) -> &[Rider] {
        &self.riders
    }

    /// Seat `seat`'s rider.
    pub fn rider(&self, seat: usize) -> Option<&Rider> {
        self.riders.get(seat)
    }

    /// Whether seat `seat`'s rider still rides.
    pub fn riding(&self, seat: usize) -> bool {
        self.rider(seat).is_some_and(|r| r.riding)
    }

    /// The moves made.
    pub fn steps(&self) -> u32 {
        self.step
    }

    /// The tuning it rides with.
    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    /// The seed it was made with.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// `None` while riders ride; once over, `Some` of the winner, or of
    /// `None` for a draw.
    pub fn winner(&self) -> Option<Option<u8>> {
        self.over.then_some(self.won)
    }

    /// Whether a rider moving onto `pos` this move would find it free:
    /// floor, and no living rider's head.
    pub fn is_free(&self, pos: Pos) -> bool {
        self.cell(pos) == Cell::Floor && !self.riders.iter().any(|r| r.riding && r.pos == pos)
    }

    /// The heading seat `seat`'s presses in `input` give a rider heading
    /// `heading`: the last direction pressed that isn't straight back.
    fn turned(input: &TickInput, seat: usize, heading: Dir) -> Dir {
        let Some(seat) = input.seat(seat) else {
            return heading;
        };
        seat.pressed
            .iter()
            .filter_map(|&action| dir_of(action))
            .rfind(|&dir| dir != heading.opposite())
            .unwrap_or(heading)
    }
}

impl TickSim for Round {
    type Event = Event;

    /// Each living rider turns as its seat pressed and moves one cell,
    /// leaving its old cell as its trail. Then, all at once, a rider whose
    /// target is a wall, a trail or a living rider's head crashes, and so
    /// do two riders that target the same cell (a head-on swap targets
    /// each other's old cells, trails by then). A crashed rider stays where
    /// it was, and its trail vanishes when the tuning says so.
    fn step(&mut self, input: &TickInput) -> Vec<Event> {
        let mut events = Vec::new();
        if self.over {
            return events;
        }
        self.step += 1;
        let targets: Vec<Option<Pos>> = (self.riders.iter_mut().enumerate())
            .map(|(seat, rider)| {
                rider.riding.then(|| {
                    rider.heading = Self::turned(input, seat, rider.heading);
                    rider.pos.step(rider.heading)
                })
            })
            .collect();
        for rider in self.riders.iter().filter(|r| r.riding) {
            if let Some(cell) = self.cells.get_mut(rider.pos) {
                *cell = Cell::Trail(rider.seat);
            }
        }
        let crashed: Vec<bool> = (targets.iter().enumerate())
            .map(|(seat, target)| {
                target.is_some_and(|target| {
                    let shared = (targets.iter().enumerate())
                        .any(|(other, t)| other != seat && *t == Some(target));
                    shared || !self.is_free(target)
                })
            })
            .collect();
        for (rider, (target, crashed)) in self.riders.iter_mut().zip(targets.iter().zip(crashed)) {
            let Some(target) = *target else {
                continue;
            };
            if crashed {
                rider.riding = false;
                events.push(Event::Crashed { seat: rider.seat });
            } else {
                rider.pos = target;
            }
        }
        if self.tuning.clear_on_crash {
            for event in &events {
                if let &Event::Crashed { seat } = event {
                    clear_trail(&mut self.cells, seat);
                }
            }
        }
        let riding: Vec<u8> = (self.riders.iter().filter(|r| r.riding))
            .map(|r| r.seat)
            .collect();
        let over = match riding[..] {
            [] => Some(None),
            [seat] => Some(Some(seat)),
            _ => (self.step >= self.tuning.max_round_steps).then_some(None),
        };
        if let Some(winner) = over {
            self.over = true;
            self.won = winner;
            events.push(Event::RoundOver { winner });
        }
        events
    }

    fn hash(&self) -> u64 {
        shuyi::core::prelude::state_hash(self).map_or(0, |hash| hash.0)
    }
}

/// Turns seat `seat`'s trail back to floor.
fn clear_trail(cells: &mut Grid<Cell>, seat: u8) {
    for pos in cells.positions() {
        if let Some(cell) = cells.get_mut(pos)
            && *cell == Cell::Trail(seat)
        {
            *cell = Cell::Floor;
        }
    }
}

/// A seed drawn from `rng`: two of its draws, the first the high half.
fn next_seed(rng: &mut SimRng) -> u64 {
    let high = u64::from(rng.next_u32());
    // The halves never overlap: `+` is their union.
    (high << 32) + u64::from(rng.next_u32())
}

/// Rounds of trails on one machine, stepped 60 times a second: seats
/// `0..players` read the input, the rest are bots. Between two moves it
/// holds each player's last turn pressed, and after a round it waits
/// `pause_steps` moves before the next, whose seed its own [`SimRng`]
/// draws. It counts each seat's wins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offline {
    arena: Arena,
    tuning: Tuning,
    players: u8,
    rng: SimRng,
    round: Round,
    number: u32,
    /// The platform's steps since the last move.
    phase: u32,
    /// Each player's last turn pressed since the last move.
    latched: Vec<Option<Dir>>,
    /// The moves left of the pause after a round, while it lasts.
    pause: Option<u32>,
    wins: Vec<u32>,
    steps: u64,
}

impl Offline {
    /// Rounds of `arena` with `tuning`, their luck seeded with `seed`, with
    /// `players` seats read from the input (0 is all bots). Fails when the
    /// tuning doesn't make a game ([`Tuning::check`]).
    pub fn new(arena: &Arena, tuning: &Tuning, seed: u64, players: u8) -> Result<Self, String> {
        tuning.check()?;
        let mut rng = SimRng::new(seed);
        let round = Round::new(arena, tuning, next_seed(&mut rng));
        let players = players.min(u8::try_from(arena.seats()).unwrap_or(u8::MAX));
        Ok(Self {
            arena: arena.clone(),
            tuning: *tuning,
            players,
            rng,
            round,
            number: 1,
            phase: 0,
            latched: vec![None; usize::from(players)],
            pause: None,
            wins: vec![0; arena.seats()],
            steps: 0,
        })
    }

    /// The round being ridden, or just over.
    pub fn round(&self) -> &Round {
        &self.round
    }

    /// The round's number, from 1.
    pub fn number(&self) -> u32 {
        self.number
    }

    /// Each seat's wins, by seat.
    pub fn wins(&self) -> &[u32] {
        &self.wins
    }

    /// The seats read from the input.
    pub fn players(&self) -> u8 {
        self.players
    }

    /// The moves left before the next round, between two rounds.
    pub fn pause(&self) -> Option<u32> {
        self.pause
    }

    /// The platform's steps run.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Player `seat`'s turn waiting for the next move.
    pub fn latched(&self, seat: usize) -> Option<Dir> {
        self.latched.get(seat).copied().flatten()
    }

    /// Latches the turns the players pressed in `input`: each the last
    /// direction that isn't straight back from its rider's heading.
    fn latch(&mut self, input: &TickInput) {
        for (seat, latched) in self.latched.iter_mut().enumerate() {
            let Some(rider) = self.round.rider(seat).filter(|r| r.riding) else {
                continue;
            };
            let pressed = input.seat(seat).map_or(&[][..], |s| &s.pressed[..]);
            let back = rider.heading.opposite();
            let last = (pressed.iter().filter_map(|&a| dir_of(a))).rfind(|&dir| dir != back);
            if last.is_some() {
                *latched = last;
            }
        }
    }

    /// One move: the players' latched turns and the bots' choices, in seat
    /// order from one state, then the round's step; or a move of the pause.
    fn advance(&mut self, events: &mut Vec<Event>) {
        if let Some(left) = self.pause {
            self.latched.fill(None);
            if left > 0 {
                self.pause = Some(left - 1);
                return;
            }
            self.pause = None;
            self.number += 1;
            self.round = Round::new(&self.arena, &self.tuning, next_seed(&mut self.rng));
            events.push(Event::RoundStart { round: self.number });
            return;
        }
        let seats = (0..self.arena.seats())
            .map(|seat| match self.latched.get_mut(seat) {
                Some(latched) => latched.take().map_or_default(press),
                None => bot_input(&self.round, seat, &mut self.rng),
            })
            .collect();
        let stepped = self.round.step(&TickInput::new(seats));
        for event in &stepped {
            if let &Event::RoundOver { winner } = event {
                if let Some(wins) = winner.and_then(|w| self.wins.get_mut(usize::from(w))) {
                    *wins += 1;
                }
                self.pause = Some(self.tuning.pause_steps);
            }
        }
        events.extend(stepped);
    }
}

impl TickSim for Offline {
    type Event = Event;

    /// Latches the players' turns, and every `60 / moves_per_second`
    /// steps makes a move. Its first step says
    /// the first round started.
    fn step(&mut self, input: &TickInput) -> Vec<Event> {
        let mut events = Vec::new();
        if self.steps == 0 {
            events.push(Event::RoundStart { round: 1 });
        }
        self.steps += 1;
        self.latch(input);
        self.phase += 1;
        if self.phase >= self.tuning.steps_per_move() {
            self.phase = 0;
            self.advance(&mut events);
        }
        events
    }

    fn hash(&self) -> u64 {
        shuyi::core::prelude::state_hash(self).map_or(0, |hash| hash.0)
    }
}

#[cfg(test)]
pub(crate) mod tests;
