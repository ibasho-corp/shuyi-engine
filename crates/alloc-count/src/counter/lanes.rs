//! How threads count at once without waiting for each other (ADR-0263).
//!
//! Each thread counts in a **lane** of its own, on cache lines no other
//! thread writes, with plain loads and stores. A reading adds the lanes
//! up. A thread that ends leaves its counts in its lane, and the next one
//! to take the lane goes on from them, so every sum stays exact, also when
//! a block is freed on another thread than it was made on: one lane goes
//! below zero, and the sum doesn't.
//!
//! **The live bytes and their peak** need more than a sum, as the most at
//! once of each lane says nothing of the most at once of all. So a lane
//! holds only the last few bytes of change ([`Part`], under [`STEP`]
//! either way) and moves them to a [`Level`] the threads share when they
//! come to more: rarely for small blocks, at each call for one of `STEP`
//! bytes or more. A peak is looked for then and at each reading, from the
//! lane's own highest point since. It is exact while one thread allocates
//! and frees between two readings, and otherwise within two `STEP`s for each
//! thread that does.
//!
//! How far a peak can be off: a lane's highest point is known, and not
//! when it was. Another thread that allocated or freed since then moved the
//! bytes it is added to, by under two `STEP`s before a reading or a move
//! settles them.
//!
//! There are [`LANES`]: one for each thread at once, and the last for the
//! threads past those and for a thread being torn down. That one is
//! shared, so its words are changed atomically. Without `std`, and on the
//! web, there is that one alone.

use super::Word;

/// The most bytes a lane holds back from its level, either way.
pub(super) const STEP: usize = 32 * 1024;

// Where threads may count at once: one lane for each, and a shared one.
#[cfg(all(
    feature = "std",
    target_has_atomic = "ptr",
    not(target_family = "wasm")
))]
#[path = "lanes/many.rs"]
mod claims;
// Without `std` no thread can be told from another, and the web has one:
// one lane, for all there are.
#[cfg(not(all(
    feature = "std",
    target_has_atomic = "ptr",
    not(target_family = "wasm")
)))]
#[path = "lanes/one.rs"]
mod claims;

#[cfg(feature = "std")]
pub(super) use claims::release;
pub(super) use claims::{LANES, Tables, claim, used};

/// The lane a thread counts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Claim(usize);

impl Claim {
    pub(super) const fn of(lane: usize) -> Self {
        Self(lane)
    }

    /// The lane of a thread that has none of its own.
    pub(super) const fn shared() -> Self {
        Self(claims::SHARED)
    }

    pub(super) const fn lane(self) -> usize {
        self.0
    }

    /// Whether other threads may count in it at the same time.
    pub(super) const fn is_shared(self) -> bool {
        claims::is_shared(self.0)
    }

    /// Adds `n`, wrapping, to `word` of this lane, and gives the new count.
    pub(super) fn add(self, word: &Word, n: usize) -> usize {
        if self.is_shared() {
            return word.add(n);
        }
        let new = word.get().wrapping_add(n);
        word.set(new);
        new
    }
}

/// One of `T` for each lane, each on cache lines of its own: 128 bytes, as
/// some processors fetch lines in pairs.
#[derive(Debug)]
pub(super) struct Lanes<T>(pub(super) [Lane<T>; LANES]);

/// One lane's `T`.
#[derive(Debug)]
#[cfg_attr(feature = "std", repr(align(128)))]
pub(super) struct Lane<T>(pub(super) T);

impl<T> Lanes<T> {
    /// `claim`'s.
    pub(super) fn of(&self, claim: Claim) -> &T {
        &self.0[claim.0].0
    }

    /// Those that may hold a count.
    pub(super) fn used(&self) -> impl Iterator<Item = &T> + Clone {
        used().map(|lane| &self.0[lane].0)
    }

    /// `word` of each lane, added up, wrapping.
    pub(super) fn sum(&self, word: impl Fn(&T) -> &Word) -> usize {
        self.used()
            .fold(0, |sum, lane| sum.wrapping_add(word(lane).get()))
    }
}

/// One lane's part of some live bytes: what it hasn't moved to their
/// [`Level`] yet. Both are signed, held as a word's two's complement.
#[derive(Debug)]
pub(super) struct Part {
    /// The bytes since the last move, under [`STEP`] either way.
    live: Word,
    /// The most `live` was since the last move or reading.
    high: Word,
}

impl Part {
    pub(super) const fn new() -> Self {
        Self {
            live: Word::new(),
            high: Word::new(),
        }
    }

    /// The bytes it holds.
    #[cfg(all(test, not(target_family = "wasm")))]
    pub(super) fn held(&self) -> usize {
        self.live.get()
    }
}

/// Some live bytes and their peak: the whole heap's, or one tag's. They
/// are what the threads share, plus each lane's [`Part`].
#[derive(Debug)]
pub(super) struct Level {
    /// The bytes the lanes moved here, signed: below zero when a lane that
    /// freed moved before the one that allocated.
    base: Word,
    peak: Word,
}

/// `word` as the signed number it holds.
fn signed(word: usize) -> isize {
    word.cast_signed()
}

impl Level {
    pub(super) const fn new() -> Self {
        Self {
            base: Word::new(),
            peak: Word::new(),
        }
    }

    /// The live bytes: at a moment when another thread counts, without
    /// what it is moving.
    pub(super) fn live<'a>(&self, parts: impl Iterator<Item = &'a Part>) -> usize {
        let base = self.base.get();
        let live = parts.fold(base, |sum, part| sum.wrapping_add(part.live.get()));
        usize::try_from(signed(live)).unwrap_or(0)
    }

    /// `more` bytes (signed) counted in the lane `claim`, whose part is
    /// `part`, one of `all`.
    pub(super) fn change<'a, I: Iterator<Item = &'a Part>>(
        &self,
        claim: Claim,
        part: &Part,
        more: isize,
        all: impl FnOnce() -> I,
    ) {
        let more = more.cast_unsigned();
        if claim.is_shared() {
            if signed(more).unsigned_abs() >= STEP {
                // Never put in the part, where a reading could take so many
                // bytes for its highest point just as they move on.
                let held = part.live.get();
                let now = signed(held.wrapping_add(more));
                let high = signed(part.high.replace(held)).max(now);
                self.moved(more, high.cast_unsigned(), part, all());
                return;
            }
            let live = signed(claim.add(&part.live, more));
            // Two threads here at once may leave the lower of theirs.
            let high = signed(part.high.get()).max(live);
            part.high.set(high.cast_unsigned());
            if live.unsigned_abs() >= STEP {
                let (live, high) = (part.live.replace(0), part.high.replace(0));
                self.moved(live, high, part, all());
            }
            return;
        }
        let live = part.live.get().wrapping_add(more);
        let high = signed(part.high.get()).max(signed(live)).cast_unsigned();
        if signed(live).unsigned_abs() < STEP {
            part.live.set(live);
            part.high.set(high);
        } else {
            part.live.set(0);
            part.high.set(0);
            self.moved(live, high, part, all());
        }
    }

    /// Takes `live` bytes that aren't in `part`, and raises the peak to the
    /// most there was before they came here, when `part` was at `high`.
    #[cold]
    fn moved<'a>(
        &self,
        live: usize,
        high: usize,
        part: &Part,
        all: impl Iterator<Item = &'a Part>,
    ) {
        let others = all
            .filter(|other| !core::ptr::eq(*other, part))
            .fold(0usize, |sum, other| sum.wrapping_add(other.live.get()));
        let before = self.base.add(live).wrapping_sub(live);
        self.raise(before.wrapping_add(others).wrapping_add(high));
    }

    /// Raises the peak to `most`, a signed number.
    fn raise(&self, most: usize) {
        self.peak.max(usize::try_from(signed(most)).unwrap_or(0));
    }

    /// The most live at once, `parts` looked at now. Each part's highest
    /// point starts again from here, so one reached before this reading
    /// never adds to what another thread does after it.
    pub(super) fn peak<'a>(&self, parts: impl Iterator<Item = &'a Part> + Clone) -> usize {
        let base = self.base.get();
        let live = parts
            .clone()
            .fold(base, |sum, part| sum.wrapping_add(part.live.get()));
        for part in parts {
            let (now, high) = (part.live.get(), part.high.get());
            self.raise(live.wrapping_sub(now).wrapping_add(high));
            // Its thread may be writing it too, and then puts there a
            // number of bytes it does hold: either is right.
            part.high.set(now);
        }
        self.peak.get()
    }

    /// Starts the peak again from the bytes live now.
    pub(super) fn reset_peak<'a>(&self, parts: impl Iterator<Item = &'a Part> + Clone) {
        self.peak(parts.clone());
        self.peak.set(self.live(parts));
    }
}
