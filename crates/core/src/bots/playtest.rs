//! A playtest runner: several named bots ([`Entrant`]s) each play a stage
//! K times from the same seeds, the game measures every try
//! ([`Measure`]), and data-file [`Check`]s say per bot whether it
//! succeeded about as often as the designer wants: ✓, ✗ too hard or
//! ⚠ too easy, or ~ maybe one of those.
//!
//! On 100 tries a share carries about ±10 points of noise, so a rate is
//! judged with its 95% interval ([`Band::interval`], a Wilson score
//! interval in whole percents): ✗ or ⚠ only when the whole interval is
//! out of the band, ~ when the share is out but the interval still
//! reaches it. A rate's floor, which blocks the run, is still judged on
//! the share itself. A [`Check::Gap`] says one bot's share is at most so
//! many points over another's (the best deck wins at most 15 points more
//! often than the starter deck); it never blocks a run.
//!
//! [`run`] does it all. It is two halves, [`play_tries`] and [`judge`], so
//! a caller with threads can play seed ranges on threads of its own and
//! judge them once: the report never depends on how the seeds were split.
//! [`play_try`] plays one seed and keeps what a tool shows of a try
//! besides: how many commands were applied, and the entrant's record of it
//! for `replay` ([`Entrant::record`]).
//!
//! Every number is an integer, so a report is the same on every machine:
//! a band compares `successes * 100` with `min * count`, the interval is
//! found by a score test in integers, a gap compares `successes × 100 ×
//! than_count` with the other side's, and the median of an even count is
//! the lower middle value.
//!
//! The checks are a flat list, or come from [`Targets`]: what each
//! entrant should achieve on a stage of each of the game's tiers, said
//! once. Given a stage's tier and the entrants that play,
//! [`Targets::checks`] gives that stage's checks, and
//! [`Targets::checks_of`] those of a stage of kinds the game names too:
//! each kind's bands lie over the tier's, and a kind can leave the medians
//! out (a hold lasts its turns however it is played), never the gaps. A
//! game reads the file itself (the core does no I/O), over its own tier
//! type:
//!
//! ```ron
//! (
//!     success: {
//!         "casual": [(measure: "won", min: Some(1))],
//!         "expert": [(measure: "won", min: Some(1)), (measure: "deaths", max: Some(0))],
//!     },
//!     bands: {
//!         Easy: {"casual": (min: 70, max: 90), "expert": (min: 80, max: 100)},
//!         Hard: {"casual": (min: 30, max: 50), "expert": (min: 50, max: 75)},
//!     },
//!     floors: {"casual": 20},
//!     medians: [(entrant: "expert", measure: "turns", want: Lower, than: "casual")],
//!     kinds: {
//!         "hold": (bands: {Hard: {"casual": (min: 40, max: 60)}}, medians: false),
//!     },
//!     gaps: [(entrant: "expert", than: "casual", success: [(measure: "won", min: Some(1))], most: 15)],
//! )
//! ```

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Write as _};
use core::ops::Range;

use serde::{Deserialize, Serialize};

use super::{Bot, PlayError, Report, Sides, play_observed, play_observed_lean};
use crate::rng::SimRng;

mod targets;
mod ticks;

pub use targets::{GapTarget, KindTargets, MedianTarget, Targets};
pub use ticks::{PlayedTicks, TickEntrant, TickMeasure, play_tick_tries, play_tick_try, run_ticks};

/// The game's measures of one try, by name. A success or a loss is a
/// measure too (`"won"` 1 or 0), so every check reads measures only.
pub type Measures = BTreeMap<String, i64>;

/// A game's measures of a try, watching it command by command.
pub trait Measure<R: Sides> {
    /// Called for every applied command: the game after it, the command
    /// and the events it gave.
    fn observe(&mut self, rules: &R, command: &R::Command, events: &[R::Event]);

    /// The measures of the try, once it has stopped at `end`.
    fn finish(self: Box<Self>, report: &Report<R>, end: &R) -> Measures;
}

/// One named bot as the runner plays it, over the stage definition `S`
/// (the data a stage is built from).
pub trait Entrant<S, R: Sides> {
    /// Its name, which checks and the report use.
    fn name(&self) -> &str;

    /// The stage as this entrant plays it (a game with modes picks this
    /// entrant's), its luck from `seed`.
    fn start(&self, stage: &S, seed: u64) -> R;

    /// One bot per side for the try of `seed`: the try's seed, the same
    /// one [`start`](Entrant::start) gets. A bot seeded from it uses
    /// [`bot_seed`]`(seed)`, so its picks don't read the stage's luck.
    fn bots(&self, seed: u64) -> Vec<(R::Side, Box<dyn Bot<R>>)>;

    /// A fresh measure for a try.
    fn measure(&self) -> Box<dyn Measure<R>>;

    /// The try of `seed` as a record in the game's own format, for
    /// `replay`, from the commands applied in order ([`play_try`]); `None`,
    /// the default, if it keeps none.
    fn record(&self, seed: u64, commands: &[R::Command]) -> Option<String> {
        let _ = (seed, commands);
        None
    }
}

/// The seed a try's bots draw from, for the try of `seed`: two
/// `next_u32` of `SimRng::new(seed)`, the high half first (ADR-0027 §6's
/// way), so the bots' stream is not the one the stage's luck is drawn
/// from.
pub fn bot_seed(seed: u64) -> u64 {
    let mut rng = SimRng::new(seed);
    let high = u64::from(rng.next_u32());
    let low = u64::from(rng.next_u32());
    (high << 32) + low
}

/// How a try the turn limit stopped is written where an outcome would
/// be.
pub const UNFINISHED: &str = "unfinished";

/// K tries from seeds `seed` to `seed + count - 1` (those that fit in a
/// `u64`), each stopped at turn `turns` if it hasn't ended. Every entrant
/// plays the same seeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Tries {
    /// How many tries.
    pub count: u32,
    /// The first try's seed.
    pub seed: u64,
    /// The turn a try stops at if it hasn't ended.
    pub turns: u32,
}

impl Tries {
    /// `count` tries from seed 0, each stopped at turn 200. Set the seed
    /// and the turn with [`with_seed`](Self::with_seed) and
    /// [`with_turns`](Self::with_turns): no constructor takes the three
    /// numbers, which a call could swap (ADR-0151).
    #[must_use]
    pub const fn new(count: u32) -> Self {
        Self {
            count,
            seed: 0,
            turns: 200,
        }
    }

    /// The same tries, the first from seed `seed`.
    #[must_use]
    pub const fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// The same tries, each stopped at turn `turns` if it hasn't ended.
    #[must_use]
    pub const fn with_turns(mut self, turns: u32) -> Self {
        self.turns = turns;
        self
    }

    /// The seeds of the tries.
    pub fn seeds(&self) -> Range<u64> {
        self.seed..self.seed.saturating_add(u64::from(self.count))
    }
}

/// One try of one entrant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Tried {
    /// Its seed.
    pub seed: u64,
    /// How the game ended, as the outcome's `Debug` writes it; `None` if
    /// the turn limit stopped it.
    pub outcome: Option<String>,
    /// The turn it stopped on (past the limit if the limit stopped it).
    pub turns: u32,
    /// The game's measures of it.
    pub measures: Measures,
}

/// One try as [`play_try`] played it: what the checks read, how many
/// commands were applied, and the entrant's record of it, if it keeps one
/// ([`Entrant::record`]). Build it with [`PlayedTry::new`] (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayedTry {
    /// What the checks read.
    pub tried: Tried,
    /// The commands applied.
    pub commands: u32,
    /// Its record, in the game's record format, for `replay`.
    pub record: Option<String>,
}

impl PlayedTry {
    /// `tried`, after `commands` commands, with no record.
    #[must_use]
    pub fn new(tried: Tried, commands: u32) -> Self {
        Self {
            tried,
            commands,
            record: None,
        }
    }
}

/// A measure within bounds, both ends inclusive. A try missing the
/// measure fails it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Condition {
    /// The measure's name.
    pub measure: String,
    /// Its least value, if it has one.
    #[serde(default)]
    pub min: Option<i64>,
    /// Its greatest value, if it has one.
    #[serde(default)]
    pub max: Option<i64>,
}

impl Condition {
    /// The measure called `measure`, with no bounds
    /// ([`with_min`](Self::with_min) and [`with_max`](Self::with_max) set
    /// them).
    pub fn new(measure: impl Into<String>) -> Self {
        Self {
            measure: measure.into(),
            min: None,
            max: None,
        }
    }

    /// The condition with its least value `min`.
    #[must_use]
    pub fn with_min(self, min: Option<i64>) -> Self {
        Self { min, ..self }
    }

    /// The condition with its greatest value `max`.
    #[must_use]
    pub fn with_max(self, max: Option<i64>) -> Self {
        Self { max, ..self }
    }

    /// Whether `measures` meet it.
    pub fn met_by(&self, measures: &Measures) -> bool {
        measures.get(&self.measure).is_some_and(|&value| {
            self.min.is_none_or(|min| value >= min) && self.max.is_none_or(|max| value <= max)
        })
    }
}

/// Whether `measures` meet every one of `conditions`.
fn meets(conditions: &[Condition], measures: &Measures) -> bool {
    conditions.iter().all(|c| c.met_by(measures))
}

/// A share of tries in percent, both ends inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Band {
    /// The least share, in percent.
    pub min: u32,
    /// The greatest share, in percent.
    pub max: u32,
}

/// Where a share of tries falls against a [`Band`], judged with its 95%
/// interval ([`Band::interval`]). More verdicts may come (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum RateVerdict {
    /// The whole interval is under the band: too hard (✗).
    Below,
    /// In the band (✓).
    Within,
    /// The whole interval is over the band: too easy (⚠).
    Above,
    /// Under the band, but its interval reaches it: maybe too hard (~).
    MaybeBelow,
    /// Over the band, but its interval reaches it: maybe too easy (~).
    MaybeAbove,
}

/// z² of a 95% interval, 1.96², in ten-thousandths.
const Z_SQUARED: u128 = 38_416;

impl Band {
    /// Where `successes` of `count` tries fall, compared in integers:
    /// [`Within`](RateVerdict::Within) when the share is in the band;
    /// [`Below`](RateVerdict::Below) or [`Above`](RateVerdict::Above) when
    /// the whole of its [`interval`](Self::interval) is out on that side;
    /// otherwise [`MaybeBelow`](RateVerdict::MaybeBelow) or
    /// [`MaybeAbove`](RateVerdict::MaybeAbove).
    pub fn verdict(self, successes: u32, count: u32) -> RateVerdict {
        let interval = Self::interval(successes, count);
        if below(successes, count, self.min) {
            match interval {
                Some((_, high)) if high < self.min => RateVerdict::Below,
                _ => RateVerdict::MaybeBelow,
            }
        } else if self.distance(successes, count) > 0 {
            match interval {
                Some((low, _)) if low > self.max => RateVerdict::Above,
                _ => RateVerdict::MaybeAbove,
            }
        } else {
            RateVerdict::Within
        }
    }

    /// The 95% Wilson score interval of `successes` of `count` tries, in
    /// whole percents: the lowest and the highest `k` in `0..=100` that
    /// pass the score test `(100·s − k·n)² · 10 000 ≤ 38 416 · n · k ·
    /// (100 − k)` (z² = 3.8416), in integers. 44 of 100 gives 35–53.
    ///
    /// `None` for 0 tries. If no whole percent passes (only with thousands
    /// of tries, when the interval lies between two), the share's own
    /// percent, rounded down, both ends. More successes than tries count
    /// as all of them.
    pub fn interval(successes: u32, count: u32) -> Option<(u32, u32)> {
        if count == 0 {
            return None;
        }
        let s = u128::from(successes.min(count));
        let n = u128::from(count);
        // The passing `k` form one run around the share, so the first and
        // the last that pass are its ends.
        let passes = |k: &u32| {
            let k128 = u128::from(*k);
            let off = (100 * s).abs_diff(k128 * n);
            off * off * 10_000 <= Z_SQUARED * n * k128 * (100 - k128)
        };
        let low = (0..=100).find(passes);
        let high = (0..=100).rev().find(passes);
        let own = || u32::try_from(100 * s / n).unwrap_or(100);
        Some((low.unwrap_or_else(own), high.unwrap_or_else(own)))
    }

    /// How far `successes` of `count` tries lie outside the band, 0
    /// inside: `max(0, min × count − successes × 100, successes × 100 −
    /// max × count)`, in integers. Distances of different counts don't
    /// compare.
    pub fn distance(self, successes: u32, count: u32) -> u64 {
        let (share, min) = scaled(successes, count, self.min);
        let (_, max) = scaled(successes, count, self.max);
        min.saturating_sub(share).max(share.saturating_sub(max))
    }
}

/// `successes × 100` and `bound × count`: the two sides of every
/// comparison of a share of tries with a bound in percent, in integers.
fn scaled(successes: u32, count: u32, bound: u32) -> (u64, u64) {
    (
        u64::from(successes) * 100,
        u64::from(bound) * u64::from(count),
    )
}

/// Whether `successes` of `count` tries are under `floor` percent.
fn below(successes: u32, count: u32, floor: u32) -> bool {
    let (share, floor) = scaled(successes, count, floor);
    share < floor
}

/// Which way a median should lean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Want {
    /// Strictly lower than the other entrant's.
    Lower,
    /// Strictly higher than the other entrant's.
    Higher,
}

/// How a median compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum MedianVerdict {
    /// It leans the way wanted (✓).
    Pass,
    /// It doesn't (✗).
    Fail,
    /// One side has no try to take a median of (–).
    Unknown,
}

/// A check of a run, kept as data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Check {
    /// The share of `entrant`'s tries that meet every `success` condition
    /// is within `band`. A share under `floor` percent blocks the run.
    #[non_exhaustive]
    Rate {
        /// The entrant checked.
        entrant: String,
        /// What a success is.
        success: Vec<Condition>,
        /// The share wanted.
        band: Band,
        /// The share under which the run is blocked, in percent.
        #[serde(default)]
        floor: Option<u32>,
    },
    /// The median of `measure` over `entrant`'s tries that meet `among`
    /// is lower or higher than the same median of entrant `than`.
    #[non_exhaustive]
    Median {
        /// The entrant checked.
        entrant: String,
        /// The measure.
        measure: String,
        /// Which tries count.
        #[serde(default)]
        among: Vec<Condition>,
        /// Which way it should lean.
        want: Want,
        /// The entrant compared with.
        than: String,
    },
    /// The share of `entrant`'s tries that meet every `success` condition
    /// is at most `most` percentage points over the same share of entrant
    /// `than`'s, compared in integers. It never blocks the run: a miss is
    /// ✗ in the report only.
    #[non_exhaustive]
    Gap {
        /// The entrant checked.
        entrant: String,
        /// The entrant compared with.
        than: String,
        /// What a success is, for both.
        success: Vec<Condition>,
        /// The most `entrant`'s share may be over `than`'s, in percentage
        /// points.
        most: u32,
    },
    /// The `q`-th percentile of `measure` over `entrant`'s tries that have
    /// it (nearest rank, [`quantile`]) is within `band`, in the measure's
    /// own units, not percents. No try having the measure fails it. A miss
    /// blocks the run, as a rate under its floor does: the pacing a
    /// designer pinned has moved.
    #[non_exhaustive]
    Quantile {
        /// The entrant checked.
        entrant: String,
        /// The measure.
        measure: String,
        /// The percentile, 1 to 99 (a number outside is taken as the
        /// nearer end).
        q: u8,
        /// The values wanted, both ends inclusive.
        band: Band,
    },
}

impl Check {
    /// A [`Rate`](Check::Rate): the share of `entrant`'s tries that meet
    /// every `success` condition is within `band`, with no floor
    /// ([`with_floor`](Self::with_floor) sets one).
    pub fn rate(entrant: impl Into<String>, success: Vec<Condition>, band: Band) -> Self {
        Check::Rate {
            entrant: entrant.into(),
            success,
            band,
            floor: None,
        }
    }

    /// A [`Median`](Check::Median): the median of `measure` over all of
    /// `entrant`'s tries leans `want` of entrant `than`'s
    /// ([`with_among`](Self::with_among) narrows the tries).
    pub fn median(
        entrant: impl Into<String>,
        measure: impl Into<String>,
        want: Want,
        than: impl Into<String>,
    ) -> Self {
        Check::Median {
            entrant: entrant.into(),
            measure: measure.into(),
            among: Vec::new(),
            want,
            than: than.into(),
        }
    }

    /// A [`Gap`](Check::Gap): the share of `entrant`'s tries that meet
    /// every `success` condition is at most `most` percentage points over
    /// entrant `than`'s.
    pub fn gap(
        entrant: impl Into<String>,
        than: impl Into<String>,
        success: Vec<Condition>,
        most: u32,
    ) -> Self {
        Check::Gap {
            entrant: entrant.into(),
            than: than.into(),
            success,
            most,
        }
    }

    /// A [`Quantile`](Check::Quantile): the `q`-th percentile of
    /// `measure` over `entrant`'s tries is within `band`.
    pub fn quantile(
        entrant: impl Into<String>,
        measure: impl Into<String>,
        q: u8,
        band: Band,
    ) -> Self {
        Check::Quantile {
            entrant: entrant.into(),
            measure: measure.into(),
            q,
            band,
        }
    }

    /// The check with its floor `floor`, if it is a rate; any other check
    /// as it was.
    #[must_use]
    pub fn with_floor(mut self, floor: Option<u32>) -> Self {
        if let Check::Rate { floor: f, .. } = &mut self {
            *f = floor;
        }
        self
    }

    /// The check over the tries that meet `among`, if it is a median; any
    /// other check as it was.
    #[must_use]
    pub fn with_among(mut self, among: Vec<Condition>) -> Self {
        if let Check::Median { among: a, .. } = &mut self {
            *a = among;
        }
        self
    }

    /// The entrants it names: a game keeps the checks whose entrants all
    /// play.
    pub fn entrants(&self) -> Vec<&str> {
        match self {
            Check::Rate { entrant, .. } | Check::Quantile { entrant, .. } => {
                alloc::vec![entrant.as_str()]
            }
            Check::Median { entrant, than, .. } | Check::Gap { entrant, than, .. } => {
                alloc::vec![entrant.as_str(), than.as_str()]
            }
        }
    }

    /// The entrant it checks, first of [`entrants`](Self::entrants).
    fn entrant(&self) -> &str {
        match self {
            Check::Rate { entrant, .. }
            | Check::Median { entrant, .. }
            | Check::Quantile { entrant, .. }
            | Check::Gap { entrant, .. } => entrant,
        }
    }
}

/// How a [`Check::Quantile`]'s value compares with its band.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum QuantileVerdict {
    /// In the band (✓).
    Within,
    /// Under it (✗).
    Below,
    /// Over it (✗).
    Above,
    /// No try has the measure (✗).
    Missing,
}

/// The `q`-th percentile of `values` by the nearest-rank rule: the value
/// at rank `ceil(q × n / 100)` (from 1) of the sorted values, in integers.
/// `q` is held to 1 to 99; `None` for no value.
pub fn quantile(values: &[i64], q: u8) -> Option<i64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    let rank = (usize::from(q.clamp(1, 99)) * n).div_ceil(100).max(1);
    sorted.get(rank.checked_sub(1)?).copied()
}

/// The p10, p50 and p90 of `values` ([`quantile`]); `None` for no value.
pub fn quantiles(values: &[i64]) -> Option<[i64; 3]> {
    Some([
        quantile(values, 10)?,
        quantile(values, 50)?,
        quantile(values, 90)?,
    ])
}

/// `measure` over the `tries` that have it.
fn values_of(tries: &[Tried], measure: &str) -> Vec<i64> {
    tries
        .iter()
        .filter_map(|t| t.measures.get(measure).copied())
        .collect()
}

/// How a gap between two entrants' shares compares with its most
/// ([`Check::Gap`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum GapVerdict {
    /// At most the most (✓).
    Within,
    /// Over it (✗).
    Over,
}

/// Whether `successes` of `count` tries are at most `most` percentage
/// points over `than_successes` of `than_count`: `successes × 100 ×
/// than_count − than_successes × 100 × count ≤ most × count × than_count`,
/// in integers. With no try on either side, it holds.
fn gap_verdict(
    (successes, count): (u32, u32),
    (than_successes, than_count): (u32, u32),
    most: u32,
) -> GapVerdict {
    let (s, n) = (u128::from(successes), u128::from(count));
    let (ts, tn) = (u128::from(than_successes), u128::from(than_count));
    if s * 100 * tn <= ts * 100 * n + u128::from(most) * n * tn {
        GapVerdict::Within
    } else {
        GapVerdict::Over
    }
}

/// What a check found. More kinds may come (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Found {
    /// A [`Check::Rate`]'s numbers.
    Rate {
        /// The tries that succeeded.
        successes: u32,
        /// The tries.
        count: u32,
        /// Where the share falls.
        verdict: RateVerdict,
        /// Whether it is under the floor.
        blocked: bool,
        /// Its 95% interval in whole percents ([`Band::interval`]); `None`
        /// for 0 tries, and in a report kept before it was measured.
        #[serde(default)]
        interval: Option<(u32, u32)>,
    },
    /// A [`Check::Median`]'s numbers.
    Median {
        /// The entrant's median, if it has a try to take it of.
        median: Option<i64>,
        /// The other entrant's.
        than: Option<i64>,
        /// How they compare.
        verdict: MedianVerdict,
    },
    /// A [`Check::Quantile`]'s numbers.
    Quantile {
        /// The entrant's value at the percentile, if a try has the
        /// measure.
        value: Option<i64>,
        /// The tries that have the measure.
        count: u32,
        /// How the value compares with the band.
        verdict: QuantileVerdict,
    },
    /// A [`Check::Gap`]'s numbers.
    Gap {
        /// The entrant's tries that succeeded.
        successes: u32,
        /// The entrant's tries.
        count: u32,
        /// The other entrant's tries that succeeded.
        than_successes: u32,
        /// The other entrant's tries.
        than_count: u32,
        /// How the gap compares with its most.
        verdict: GapVerdict,
    },
}

/// A check and what it found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Judged {
    /// The check.
    pub check: Check,
    /// What it found.
    pub found: Found,
}

/// One entrant's tries, in seed order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct EntrantTries {
    /// Its name.
    pub name: String,
    /// Its tries.
    pub tries: Vec<Tried>,
}

/// What a playtest found. Its `Display` is the table people read; a game
/// adds its own lines from the data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct PlaytestReport {
    /// Every entrant's tries, in the order given.
    pub entrants: Vec<EntrantTries>,
    /// Every check, in the order given, and what it found.
    pub checks: Vec<Judged>,
    /// Whether a rate fell under its floor, or a quantile fell out of its
    /// band.
    pub blocked: bool,
}

/// A check names an entrant that isn't in the run. Build it with
/// [`UnknownEntrant::new`] (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnknownEntrant {
    /// The check's place in the list, from 0.
    pub check: usize,
    /// The name.
    pub entrant: String,
}

impl UnknownEntrant {
    /// Check `check` (from 0) names `entrant`.
    pub fn new(check: usize, entrant: impl Into<String>) -> Self {
        Self {
            check,
            entrant: entrant.into(),
        }
    }
}

impl fmt::Display for UnknownEntrant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "check {} names `{}`, who isn't in the run",
            self.check + 1,
            self.entrant
        )
    }
}

impl core::error::Error for UnknownEntrant {}

/// Why a playtest stopped. More reasons may come (ADR-0039).
#[non_exhaustive]
pub enum PlaytestError<R: Sides> {
    /// A check names an entrant that isn't in the run.
    UnknownEntrant(UnknownEntrant),
    /// A bot's command was refused: a bug in a bot, never skipped. Build
    /// it with [`PlaytestError::play`].
    #[non_exhaustive]
    Play {
        /// The entrant whose bot it was.
        entrant: String,
        /// The refusal.
        error: PlayError<R>,
    },
}

impl<R: Sides> PlaytestError<R> {
    /// `entrant`'s bot's command was refused with `error`.
    pub fn play(entrant: impl Into<String>, error: PlayError<R>) -> Self {
        PlaytestError::Play {
            entrant: entrant.into(),
            error,
        }
    }
}

impl<R: Sides> From<UnknownEntrant> for PlaytestError<R> {
    fn from(e: UnknownEntrant) -> Self {
        PlaytestError::UnknownEntrant(e)
    }
}

impl<R: Sides> fmt::Debug for PlaytestError<R>
where
    R::Command: fmt::Debug,
    R::Error: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaytestError::UnknownEntrant(e) => f.debug_tuple("UnknownEntrant").field(e).finish(),
            PlaytestError::Play { entrant, error } => f
                .debug_struct("Play")
                .field("entrant", entrant)
                .field("error", error)
                .finish(),
        }
    }
}

impl<R: Sides> fmt::Display for PlaytestError<R>
where
    R::Command: fmt::Debug,
    R::Error: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaytestError::UnknownEntrant(e) => e.fmt(f),
            PlaytestError::Play { entrant, error } => write!(f, "{entrant}: {error}"),
        }
    }
}

/// The first check that names an entrant not in `names`.
fn unknown_entrant(names: &[&str], checks: &[Check]) -> Option<UnknownEntrant> {
    checks.iter().enumerate().find_map(|(i, check)| {
        check
            .entrants()
            .into_iter()
            .find(|name| !names.contains(name))
            .map(|name| UnknownEntrant {
                check: i,
                entrant: name.to_string(),
            })
    })
}

/// `entrant` plays `stage` once from each of `seeds`, each try stopped at
/// turn `turns`: its tries in seed order.
pub fn play_tries<S, R: Sides>(
    stage: &S,
    entrant: &dyn Entrant<S, R>,
    seeds: Range<u64>,
    turns: u32,
) -> Result<Vec<Tried>, PlayError<R>>
where
    R::Command: Clone,
    R::Outcome: fmt::Debug,
{
    seeds
        .map(|seed| tried(stage, entrant, seed, turns).map(|(tried, _)| tried))
        .collect()
}

/// `entrant` plays `stage` once from `seed`, stopped at turn `turns`: the
/// try, the commands applied, and the entrant's record of it
/// ([`Entrant::record`]).
pub fn play_try<S, R: Sides>(
    stage: &S,
    entrant: &dyn Entrant<S, R>,
    seed: u64,
    turns: u32,
) -> Result<PlayedTry, PlayError<R>>
where
    R::Command: Clone,
    R::Outcome: fmt::Debug,
{
    let (tried, report) = tried(stage, entrant, seed, turns)?;
    Ok(PlayedTry {
        tried,
        commands: u32::try_from(report.commands.len()).unwrap_or(u32::MAX),
        record: entrant.record(seed, &report.commands),
    })
}

/// [`play_try`] keeping no command, only how many were applied: the try
/// costs no memory for its length, and has no record (a record is made
/// from the commands). A measure reads the commands through
/// [`Measure::observe`], not the report's, which is empty here.
pub fn play_try_lean<S, R: Sides>(
    stage: &S,
    entrant: &dyn Entrant<S, R>,
    seed: u64,
    turns: u32,
) -> Result<PlayedTry, PlayError<R>>
where
    R::Outcome: fmt::Debug,
{
    let mut rules = entrant.start(stage, seed);
    let mut bots = entrant.bots(seed);
    let mut by_side: Vec<(R::Side, &mut dyn Bot<R>)> = bots
        .iter_mut()
        .map(|(side, bot)| (*side, bot.as_mut() as &mut dyn Bot<R>))
        .collect();
    let mut measure = entrant.measure();
    let (report, commands) = play_observed_lean(&mut rules, &mut by_side, turns, |r, c, e| {
        measure.observe(r, c, e);
    })?;
    let tried = Tried {
        seed,
        outcome: report.outcome.as_ref().map(|o| format!("{o:?}")),
        turns: report.turns,
        measures: measure.finish(&report, &rules),
    };
    Ok(PlayedTry::new(tried, commands))
}

/// `entrant`'s try of `seed` on `stage`, and the play's report.
fn tried<S, R: Sides>(
    stage: &S,
    entrant: &dyn Entrant<S, R>,
    seed: u64,
    turns: u32,
) -> Result<(Tried, Report<R>), PlayError<R>>
where
    R::Command: Clone,
    R::Outcome: fmt::Debug,
{
    let mut rules = entrant.start(stage, seed);
    let mut bots = entrant.bots(seed);
    let mut by_side: Vec<(R::Side, &mut dyn Bot<R>)> = bots
        .iter_mut()
        .map(|(side, bot)| (*side, bot.as_mut() as &mut dyn Bot<R>))
        .collect();
    let mut measure = entrant.measure();
    let report = play_observed(&mut rules, &mut by_side, turns, |r, c, e| {
        measure.observe(r, c, e);
    })?;
    let tried = Tried {
        seed,
        outcome: report.outcome.as_ref().map(|o| format!("{o:?}")),
        turns: report.turns,
        measures: measure.finish(&report, &rules),
    };
    Ok((tried, report))
}

/// The median of `values`: the lower middle one of an even count.
fn median(mut values: Vec<i64>) -> Option<i64> {
    values.sort_unstable();
    let middle = values.len().checked_sub(1)? / 2;
    values.get(middle).copied()
}

/// The median of `measure` over `tries` that meet `among` (a try missing
/// the measure doesn't count).
fn median_of(tries: &[Tried], measure: &str, among: &[Condition]) -> Option<i64> {
    median(
        tries
            .iter()
            .filter(|t| meets(among, &t.measures))
            .filter_map(|t| t.measures.get(measure).copied())
            .collect(),
    )
}

/// How many of `tries` meet every `success` condition, and how many
/// there are.
fn succeeded(tries: &[Tried], success: &[Condition]) -> (u32, u32) {
    let successes = tries.iter().filter(|t| meets(success, &t.measures)).count();
    (
        u32::try_from(successes).unwrap_or(u32::MAX),
        u32::try_from(tries.len()).unwrap_or(u32::MAX),
    )
}

/// What `check` found, `of` giving an entrant's tries.
fn found<'t>(check: &Check, of: &dyn Fn(&str) -> &'t [Tried]) -> Found {
    match check {
        Check::Rate {
            entrant,
            success,
            band,
            floor,
        } => {
            let (successes, count) = succeeded(of(entrant), success);
            let blocked = floor.is_some_and(|floor| below(successes, count, floor));
            Found::Rate {
                successes,
                count,
                verdict: band.verdict(successes, count),
                blocked,
                interval: Band::interval(successes, count),
            }
        }
        Check::Median {
            entrant,
            measure,
            among,
            want,
            than,
        } => {
            let median = median_of(of(entrant), measure, among);
            let other = median_of(of(than), measure, among);
            let verdict = match (median, other, want) {
                (Some(m), Some(o), Want::Lower) if m < o => MedianVerdict::Pass,
                (Some(m), Some(o), Want::Higher) if m > o => MedianVerdict::Pass,
                (Some(_), Some(_), _) => MedianVerdict::Fail,
                _ => MedianVerdict::Unknown,
            };
            Found::Median {
                median,
                than: other,
                verdict,
            }
        }
        Check::Quantile {
            entrant,
            measure,
            q,
            band,
        } => {
            let values = values_of(of(entrant), measure);
            let value = quantile(&values, *q);
            let verdict = match value {
                None => QuantileVerdict::Missing,
                Some(v) if v < i64::from(band.min) => QuantileVerdict::Below,
                Some(v) if v > i64::from(band.max) => QuantileVerdict::Above,
                Some(_) => QuantileVerdict::Within,
            };
            Found::Quantile {
                value,
                count: u32::try_from(values.len()).unwrap_or(u32::MAX),
                verdict,
            }
        }
        Check::Gap {
            entrant,
            than,
            success,
            most,
        } => {
            let (successes, count) = succeeded(of(entrant), success);
            let (than_successes, than_count) = succeeded(of(than), success);
            Found::Gap {
                successes,
                count,
                than_successes,
                than_count,
                verdict: gap_verdict((successes, count), (than_successes, than_count), *most),
            }
        }
    }
}

/// The tries of every entrant (its name and its tries, in any seed
/// order, in any number of parts) judged by `checks`.
pub fn judge(
    tries: Vec<(String, Vec<Tried>)>,
    checks: &[Check],
) -> Result<PlaytestReport, UnknownEntrant> {
    let mut entrants: Vec<EntrantTries> = Vec::new();
    for (name, mut part) in tries {
        if let Some(e) = entrants.iter_mut().find(|e| e.name == name) {
            e.tries.append(&mut part);
        } else {
            entrants.push(EntrantTries { name, tries: part });
        }
    }
    for e in &mut entrants {
        e.tries.sort_by_key(|t| t.seed);
    }
    let names: Vec<&str> = entrants.iter().map(|e| e.name.as_str()).collect();
    if let Some(e) = unknown_entrant(&names, checks) {
        return Err(e);
    }
    let of = |name: &str| -> &[Tried] {
        entrants
            .iter()
            .find(|e| e.name == name)
            .map_or(&[], |e| &e.tries)
    };
    let checks: Vec<Judged> = checks
        .iter()
        .map(|check| {
            let found = found(check, &of);
            Judged {
                check: check.clone(),
                found,
            }
        })
        .collect();
    let blocked = checks.iter().any(|j| {
        matches!(
            j.found,
            Found::Rate { blocked: true, .. }
                | Found::Quantile {
                    verdict: QuantileVerdict::Below
                        | QuantileVerdict::Above
                        | QuantileVerdict::Missing,
                    ..
                }
        )
    });
    Ok(PlaytestReport {
        entrants,
        checks,
        blocked,
    })
}

/// Every one of `entrants` plays `stage` as `tries` says, and `checks`
/// judge their tries. A check naming an entrant not in the run fails
/// before any try is played; a refused command stops the run.
pub fn run<S, R: Sides>(
    stage: &S,
    entrants: &[&dyn Entrant<S, R>],
    tries: &Tries,
    checks: &[Check],
) -> Result<PlaytestReport, PlaytestError<R>>
where
    R::Command: Clone,
    R::Outcome: fmt::Debug,
{
    let names: Vec<&str> = entrants.iter().map(|e| e.name()).collect();
    if let Some(e) = unknown_entrant(&names, checks) {
        return Err(e.into());
    }
    let mut played = Vec::new();
    for entrant in entrants {
        let name = entrant.name().to_string();
        match play_tries(stage, *entrant, tries.seeds(), tries.turns) {
            Ok(t) => played.push((name, t)),
            Err(error) => {
                return Err(PlaytestError::Play {
                    entrant: name,
                    error,
                });
            }
        }
    }
    Ok(judge(played, checks)?)
}

/// `n` or a dash.
fn or_dash(n: Option<i64>) -> String {
    n.map_or_else(|| "–".to_string(), |n| n.to_string())
}

/// A [`Check::Median`]'s line: its entrant, measure, the other entrant
/// and the way wanted, then both medians and the verdict.
fn median_line(
    width: usize,
    (entrant, measure, other, want): (&str, &str, &str, Want),
    (median, than, verdict): (Option<i64>, Option<i64>, MedianVerdict),
) -> (String, String) {
    let mark = match verdict {
        MedianVerdict::Pass => "✓",
        MedianVerdict::Fail => "✗",
        MedianVerdict::Unknown => "–",
    };
    let want = match want {
        Want::Lower => "lower",
        Want::Higher => "higher",
    };
    (
        format!(
            "{entrant:<width$} · {measure} median {} ({other} {})",
            or_dash(median),
            or_dash(than)
        ),
        format!("{want} {mark}"),
    )
}

/// A [`Check::Quantile`]'s line: its entrant, measure, percentile and
/// band, then its value, the tries that have it and its verdict.
fn quantile_line(
    width: usize,
    (entrant, measure, q, band): (&str, &str, u8, Band),
    (value, count, verdict): (Option<i64>, u32, QuantileVerdict),
) -> (String, String) {
    let mark = match verdict {
        QuantileVerdict::Within => "✓",
        QuantileVerdict::Below => "✗ under",
        QuantileVerdict::Above => "✗ over",
        QuantileVerdict::Missing => "✗ no try has it",
    };
    (
        format!(
            "{entrant:<width$} · {measure} p{q} {} ({count} tries)",
            or_dash(value)
        ),
        format!("band {}–{}   {mark}", band.min, band.max),
    )
}

/// A [`Check::Gap`]'s line: its entrant, the other and its most, then
/// each side's successes of its tries and the verdict.
fn gap_line(
    width: usize,
    (entrant, other, most): (&str, &str, u32),
    ((successes, count), (than_successes, than_count), verdict): (
        (u32, u32),
        (u32, u32),
        GapVerdict,
    ),
) -> (String, String) {
    let mark = match verdict {
        GapVerdict::Within => "✓",
        GapVerdict::Over => "✗",
    };
    (
        format!(
            "{entrant:<width$} · {successes}/{count} succeed \
             ({other} {than_successes}/{than_count})"
        ),
        format!("at most {most} points over {mark}"),
    )
}

impl PlaytestReport {
    /// A check's line: what it measured, and how it went.
    fn line(judged: &Judged, width: usize) -> (String, String) {
        match (&judged.check, &judged.found) {
            (
                Check::Rate {
                    entrant,
                    band,
                    floor,
                    ..
                },
                Found::Rate {
                    successes,
                    count,
                    verdict,
                    blocked,
                    interval,
                },
            ) => {
                let mark = match verdict {
                    RateVerdict::Within => "✓",
                    RateVerdict::Below => "✗ too hard",
                    RateVerdict::Above => "⚠ too easy",
                    RateVerdict::MaybeBelow => "~ maybe too hard",
                    RateVerdict::MaybeAbove => "~ maybe too easy",
                };
                let mut how = format!("band {}–{}%", band.min, band.max);
                if let Some((low, high)) = interval {
                    // Writing to a `String` can't fail.
                    let _ = write!(how, " · 95% {low}–{high}%");
                }
                how.push_str("   ");
                how.push_str(mark);
                if *blocked {
                    // Writing to a `String` can't fail.
                    let _ = write!(how, " · blocked: under the {}% floor", floor.unwrap_or(0));
                }
                (
                    format!("{entrant:<width$} · {successes}/{count} succeed"),
                    how,
                )
            }
            (
                Check::Median {
                    entrant,
                    measure,
                    want,
                    than: other,
                    ..
                },
                Found::Median {
                    median,
                    than,
                    verdict,
                },
            ) => median_line(
                width,
                (entrant, measure, other, *want),
                (*median, *than, *verdict),
            ),
            (
                Check::Quantile {
                    entrant,
                    measure,
                    q,
                    band,
                },
                Found::Quantile {
                    value,
                    count,
                    verdict,
                },
            ) => quantile_line(
                width,
                (entrant, measure, *q, *band),
                (*value, *count, *verdict),
            ),
            (
                Check::Gap {
                    entrant,
                    than,
                    most,
                    ..
                },
                Found::Gap {
                    successes,
                    count,
                    than_successes,
                    than_count,
                    verdict,
                },
            ) => gap_line(
                width,
                (entrant, than, *most),
                (
                    (*successes, *count),
                    (*than_successes, *than_count),
                    *verdict,
                ),
            ),
            // A check with another check's numbers: only a hand-made report.
            (check, found) => (format!("{check:?}"), format!("{found:?}")),
        }
    }

    /// The table without its line per try: how many tries from which
    /// seeds, and a line per check.
    pub fn brief(&self) -> String {
        let mut out = String::new();
        // Writing to a `String` can't fail.
        let _ = self.write_table(&mut out, false);
        out
    }

    /// The table into `f`, with every try's line if `tries`.
    fn write_table(&self, f: &mut impl fmt::Write, tries: bool) -> fmt::Result {
        let first = self.entrants.first().map_or(&[][..], |e| &e.tries);
        match (first.first(), first.last()) {
            (Some(a), Some(b)) => {
                writeln!(f, "{} tries (seeds {}–{})", first.len(), a.seed, b.seed)?;
            }
            _ => writeln!(f, "0 tries")?,
        }
        let width = self
            .checks
            .iter()
            .map(|j| j.check.entrant().chars().count())
            .max()
            .unwrap_or(0);
        let lines: Vec<(String, String)> =
            self.checks.iter().map(|j| Self::line(j, width)).collect();
        let left = lines
            .iter()
            .map(|(l, _)| l.chars().count())
            .max()
            .unwrap_or(0);
        if !lines.is_empty() {
            writeln!(f)?;
        }
        for (what, how) in &lines {
            let pad = left - what.chars().count() + 4;
            writeln!(f, "{what}{:pad$}{how}", "")?;
        }
        if !tries {
            return Ok(());
        }
        if self.entrants.iter().any(|e| !e.tries.is_empty()) {
            writeln!(f)?;
        }
        for entrant in &self.entrants {
            for t in &entrant.tries {
                write!(
                    f,
                    "try {} · {} · {} · turns {}",
                    t.seed,
                    entrant.name,
                    t.outcome.as_deref().unwrap_or(UNFINISHED),
                    t.turns
                )?;
                for (name, value) in &t.measures {
                    write!(f, " · {name} {value}")?;
                }
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// The table: how many tries from which seeds, a line per check, then
/// every try of every entrant.
impl fmt::Display for PlaytestReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_table(f, true)
    }
}

#[cfg(test)]
mod tests;
