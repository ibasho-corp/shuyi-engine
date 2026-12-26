//! The bots of trails, pure and without floats: [`bot_input`] picks a
//! rider's next move from the round as it stands, with a seeded RNG. The
//! same function plays the empty seats offline ([`Offline`]'s RNG) and on
//! a server (2789).
//!
//! [`Offline`]: crate::rules::Offline
#![deny(clippy::float_arithmetic)]

use shuyi::core::prelude::{Dir, Pos, RandomSource, SeatInput, SimRng};

use crate::rules::{Rider, Round, press};

/// A rider heading `heading`'s three moves: on, and a turn either way
/// (never straight back), in that order.
pub fn moves(heading: Dir) -> [Dir; 3] {
    let at = Dir::ALL.iter().position(|&d| d == heading).unwrap_or(0);
    let turn = |by: usize| Dir::ALL[(at + by) % Dir::ALL.len()];
    [heading, turn(1), turn(3)]
}

/// Whether `rider` moving onto `target` is safe this move: the cell is
/// free, and no other living rider's head could move onto it too.
pub fn is_safe(round: &Round, rider: &Rider, target: Pos) -> bool {
    round.is_free(target)
        && !(round.riders().iter())
            .filter(|other| other.riding && other.seat != rider.seat)
            .any(|other| {
                moves(other.heading)
                    .iter()
                    .any(|&d| other.pos.step(d) == target)
            })
}

/// The free cells reachable from `from` over free cells, `from` counted,
/// up to `look` of them: the room a rider moving there has.
pub fn room(round: &Round, from: Pos, look: u32) -> u32 {
    let cells = round.cells();
    let width = usize::from(cells.width());
    let index = |p: Pos| -> Option<usize> {
        if !cells.in_bounds(p) {
            return None;
        }
        Some(usize::try_from(p.y).ok()? * width + usize::try_from(p.x).ok()?)
    };
    let mut seen = vec![false; cells.cells().len()];
    let mut queue = Vec::new();
    if let Some(i) = index(from).filter(|_| round.is_free(from)) {
        seen[i] = true;
        queue.push(from);
    }
    let mut next = 0;
    let mut count = 0;
    while next < queue.len() && count < look {
        let pos = queue[next];
        next += 1;
        count += 1;
        for dir in Dir::ALL {
            let to = pos.step(dir);
            if let Some(i) = index(to)
                && !seen[i]
                && round.is_free(to)
            {
                seen[i] = true;
                queue.push(to);
            }
        }
    }
    count
}

/// What seat `seat`'s bot presses this move of `round`, drawing from
/// `rng`. Of its three moves, the safe ones ([`is_safe`]); of those, the
/// one with the most [`room`], up to the tuning's `bot_look` cells: on
/// when straight on ties for the most, else the tied turns picked with
/// `rng`; one move in a thousand of `bot_mistake_per_mille`,
/// any safe one. With none safe it keeps straight. It presses only a turn,
/// so its input is empty most moves.
pub fn bot_input(round: &Round, seat: usize, rng: &mut SimRng) -> SeatInput {
    let Some(rider) = round.rider(seat).filter(|r| r.riding) else {
        return SeatInput::default();
    };
    if round.winner().is_some() {
        return SeatInput::default();
    }
    let tuning = round.tuning();
    let safe: Vec<(Dir, u32)> = (moves(rider.heading).into_iter())
        .map(|dir| (dir, rider.pos.step(dir)))
        .filter(|&(_, target)| is_safe(round, rider, target))
        .map(|(dir, target)| (dir, room(round, target, tuning.bot_look)))
        .collect();
    if safe.is_empty() {
        return SeatInput::default();
    }
    let pick = if rng.chance(tuning.bot_mistake_per_mille, 1000) {
        rng.pick(&safe).map(|&(dir, _)| dir)
    } else {
        let most = safe.iter().map(|&(_, room)| room).max().unwrap_or(0);
        let best: Vec<Dir> = (safe.iter().filter(|&&(_, room)| room == most))
            .map(|&(dir, _)| dir)
            .collect();
        // Straight on when it is among the best: in open floor every move
        // finds `bot_look` cells, and a bot turning at random there would
        // coil round itself.
        match best[..] {
            [only] => Some(only),
            _ if best.contains(&rider.heading) => Some(rider.heading),
            _ => rng.pick(&best).copied(),
        }
    };
    match pick {
        Some(dir) if dir != rider.heading => press(dir),
        _ => SeatInput::default(),
    }
}

#[cfg(test)]
mod tests;
