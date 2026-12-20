//! A moving look's stills by graphics tier (ticket 2288): a look that
//! moves by itself (a tile that loops through frames, drifting
//! particles) says, in its data file, the lowest [`GraphicsTier`] it
//! moves at and what it shows standing on each tier below. A skin asks
//! [`Motion::drawn`] what to draw on its target's tier; a game's content
//! check hands every such look to [`check`], which reports a tier left
//! without a still and lists the stills still to do.
//!
//! In a data file, beside the look's frames (a platformer's waterfall
//! that holds its first frame on a handheld):
//!
//! ```ron
//! motion: (
//!     // Moves at `Full` only, unless said: `lowest: Reduced`.
//!     stills: {
//!         Reduced: (show: FirstFrame),
//!         Minimal: (show: FirstFrame, todo: "a one-bit waterfall"),
//!     },
//! ),
//! ```
//!
//! A falling-leaves effect that is left out altogether below `Full`:
//! `(stills: { Reduced: (show: Nothing), Minimal: (show: Nothing) })`.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::GraphicsTier;

/// How a moving look shows on each graphics tier: moving at
/// [`lowest`](Self::lowest) and above, a [`Still`] on each tier below.
///
/// Plain data that may grow (ADR-0039): built with [`Motion::new`] and
/// [`Motion::with_still`], or read from RON as the module's doc shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Motion {
    /// The lowest tier it moves at: [`GraphicsTier::Full`] unless said.
    #[serde(default)]
    pub lowest: GraphicsTier,
    /// What it shows on each tier below [`lowest`](Self::lowest): one for
    /// every such tier, [`check`] says.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stills: BTreeMap<GraphicsTier, Still>,
}

impl Motion {
    /// A look that moves from `lowest` up, with no still yet.
    pub fn new(lowest: GraphicsTier) -> Self {
        Self {
            lowest,
            stills: BTreeMap::new(),
        }
    }

    /// It, showing `still` on `tier`.
    #[must_use]
    pub fn with_still(mut self, tier: GraphicsTier, still: Still) -> Self {
        self.stills.insert(tier, still);
        self
    }

    /// What a skin draws of the look at `tier`: the look moving at its
    /// [`lowest`](Self::lowest) tier and above ([`GraphicsTier::plays`]),
    /// its still below. A still left out (which [`check`] reports) is its
    /// first frame, never a crash.
    pub fn drawn(&self, tier: GraphicsTier) -> Drawn {
        if tier.plays(self.lowest) {
            return Drawn::Moving;
        }
        Drawn::Still(
            self.stills
                .get(&tier)
                .map_or(Show::FirstFrame, |still| still.show),
        )
    }
}

/// A moving look's still, on one tier.
///
/// Plain data that may grow (ADR-0039): [`Still::new`] and
/// [`Still::with_todo`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Still {
    /// What is drawn.
    pub show: Show,
    /// What is still to do for this tier, when the still drawn stands in
    /// for one not made yet (a lighter one-bit picture): [`check`] lists
    /// it, never as an error. Written as the text alone
    /// (`todo: "a one-bit tile"`).
    #[serde(default, deserialize_with = "written")]
    pub todo: Option<String>,
}

impl Still {
    /// A still that shows `show`, with nothing left to do.
    pub fn new(show: Show) -> Self {
        Self { show, todo: None }
    }

    /// It, with `todo` left to do for its tier ([`Still::todo`]).
    #[must_use]
    pub fn with_todo(mut self, todo: impl Into<String>) -> Self {
        self.todo = Some(todo.into());
        self
    }
}

/// A field that may be left out, written as its text: `Some` of it,
/// whether or not the reader turned RON's `implicit_some` on.
fn written<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

/// Written as it reads back: `todo` as the text alone, and left out
/// when there is none.
impl Serialize for Still {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut still = s.serialize_struct("Still", 2)?;
        still.serialize_field("show", &self.show)?;
        match &self.todo {
            Some(todo) => still.serialize_field("todo", todo)?,
            None => still.skip_field("todo")?,
        }
        still.end()
    }
}

/// What a moving look shows standing.
///
/// A set that grows (ADR-0039 kind 6): a later frame by its number, or a
/// picture by its name, is another variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Show {
    /// Its first frame (a tile's frame 0), held.
    FirstFrame,
    /// Nothing: the look is left out (an effect over the screen).
    Nothing,
}

/// What a skin draws of a moving look on a tier ([`Motion::drawn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Drawn {
    /// The look, moving.
    Moving,
    /// Its still.
    Still(Show),
}

/// What [`check`] found, each line naming its look as the caller did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct StillsReport {
    /// A tier below a look's lowest with no still, or a still on a tier
    /// the look moves at: each a problem.
    pub problems: Vec<String>,
    /// Each still's [`todo`](Still::todo), for later: never a problem.
    pub todo: Vec<String>,
}

impl StillsReport {
    /// Whether it found no problem (a still to do is none).
    pub fn is_ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// Every moving look of `looks`, each named as a message shows it
/// (`tileset "river", tile 4`), checked over every tier of
/// [`GraphicsTier::ALL`]: a tier below its lowest with no still, or a
/// still on a tier it moves at, is a problem, and a still's `todo` is
/// listed. A game's content check calls it with its own looks.
pub fn check<'a>(looks: impl IntoIterator<Item = (String, &'a Motion)>) -> StillsReport {
    let mut report = StillsReport::default();
    for (name, motion) in looks {
        let lowest = motion.lowest;
        for tier in GraphicsTier::ALL {
            match (tier.plays(lowest), motion.stills.get(&tier)) {
                (false, None) => report.problems.push(format!(
                    "{name}: no still for {tier}, where it doesn't move (it moves from {lowest})"
                )),
                (true, Some(_)) => report.problems.push(format!(
                    "{name}: a still for {tier}, where it moves (from {lowest})"
                )),
                (false, Some(still)) => {
                    if let Some(todo) = &still.todo {
                        report.todo.push(format!("{name}: {tier}: {todo}"));
                    }
                }
                (true, None) => {}
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::ron::parse_ron;
    use GraphicsTier::{Full, Minimal, Reduced};

    fn motion(source: &str) -> Motion {
        parse_ron("motion.ron", source).unwrap_or_else(|e| panic!("{e}"))
    }

    /// A waterfall that loops, with the stills `stills` (as written).
    fn waterfall(stills: &str) -> (String, Motion) {
        (
            "tileset \"river\", tile 4".to_owned(),
            motion(&format!("(stills: {{{stills}}})")),
        )
    }

    #[test]
    fn drawn_moves_from_lowest_up_and_shows_the_still_below_on_every_tier() {
        let stills = Motion::new(Full)
            .with_still(Minimal, Still::new(Show::Nothing))
            .with_still(Reduced, Still::new(Show::Nothing));
        for lowest in GraphicsTier::ALL {
            let look = Motion {
                lowest,
                ..stills.clone()
            };
            for tier in GraphicsTier::ALL {
                let want = if tier >= lowest {
                    Drawn::Moving
                } else {
                    Drawn::Still(Show::Nothing)
                };
                assert_eq!(look.drawn(tier), want, "lowest {lowest}, tier {tier}");
            }
        }
    }

    #[test]
    fn a_missing_still_is_drawn_as_the_first_frame() {
        for lowest in GraphicsTier::ALL {
            let bare = Motion::new(lowest);
            for tier in GraphicsTier::ALL {
                let want = if tier >= lowest {
                    Drawn::Moving
                } else {
                    Drawn::Still(Show::FirstFrame)
                };
                assert_eq!(bare.drawn(tier), want, "lowest {lowest}, tier {tier}");
            }
        }
    }

    #[test]
    fn a_moving_look_with_no_still_fails_the_check() {
        let (name, bare) = waterfall("");
        let report = check([(name, &bare)]);
        assert_eq!(
            report.problems,
            [
                "tileset \"river\", tile 4: no still for Minimal, where it doesn't move (it moves from Full)",
                "tileset \"river\", tile 4: no still for Reduced, where it doesn't move (it moves from Full)",
            ]
        );
        assert_eq!(report.todo, Vec::<String>::new());
        assert!(!report.is_ok());
    }

    #[test]
    fn a_still_to_do_is_listed_not_a_problem() {
        let (name, todo) = waterfall(
            "Reduced: (show: FirstFrame), \
             Minimal: (show: FirstFrame, todo: \"a one-bit waterfall\")",
        );
        let report = check([(name, &todo)]);
        assert!(report.is_ok(), "{:?}", report.problems);
        assert_eq!(
            report.todo,
            ["tileset \"river\", tile 4: Minimal: a one-bit waterfall"]
        );
    }

    #[test]
    fn a_still_where_the_look_moves_is_a_problem() {
        let wheat = Motion::new(Reduced).with_still(Minimal, Still::new(Show::FirstFrame));
        assert_eq!(
            check([("wheat".to_owned(), &wheat)]),
            StillsReport::default()
        );
        let extra = wheat.with_still(Reduced, Still::new(Show::FirstFrame));
        assert_eq!(
            check([("wheat".to_owned(), &extra)]).problems,
            ["wheat: a still for Reduced, where it moves (from Reduced)"]
        );
    }

    #[test]
    fn ron_reads_lowest_as_full_when_left_out_and_writes_back_the_same() {
        let read = motion("(stills: { Reduced: (show: FirstFrame) })");
        assert_eq!(
            read,
            Motion::new(Full).with_still(Reduced, Still::new(Show::FirstFrame))
        );
        let todo = Motion::new(Reduced).with_still(
            Minimal,
            Still::new(Show::Nothing).with_todo("a one-bit leaf"),
        );
        for look in [read, todo] {
            let text = ::ron::to_string(&look).unwrap();
            assert_eq!(motion(&text), look, "{text}");
        }
    }

    #[test]
    fn a_wrong_tier_show_or_field_is_refused_with_where() {
        for source in [
            "(lowest: Low)",
            "(stills: {Reduced: (show: Frame0)})",
            "(speed: 2)",
            "(stills: {Reduced: (show: Nothing, colour: 1)})",
        ] {
            let error = parse_ron::<Motion>("motion.ron", source).unwrap_err();
            assert!(error.to_string().starts_with("motion.ron:1:"), "{error}");
        }
    }

    proptest! {
        /// For every lowest tier, the look moves at `Full` exactly when
        /// `Full` plays it, whatever its stills.
        #[test]
        fn drawn_at_full_moves_exactly_when_full_plays_lowest(
            lowest in 0..GraphicsTier::ALL.len(),
            shows in proptest::collection::vec(any::<bool>(), 3),
        ) {
            let lowest = GraphicsTier::ALL[lowest];
            let mut look = Motion::new(lowest);
            for (tier, nothing) in GraphicsTier::ALL.into_iter().zip(shows) {
                let show = if nothing { Show::Nothing } else { Show::FirstFrame };
                look = look.with_still(tier, Still::new(show));
            }
            prop_assert_eq!(look.drawn(Full) == Drawn::Moving, Full.plays(lowest));
        }
    }
}
