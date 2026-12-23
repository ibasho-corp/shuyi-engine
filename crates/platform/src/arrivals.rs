//! [`Arrivals`]: a load's wait for files that arrive in time (ADR-0128
//! §4). On the web the page streams a game's pack while the game already
//! runs, and a file whose bytes haven't arrived reads as missing; so a load
//! in steps ([`Start::in_steps`](crate::Start::in_steps)) polls one of these
//! before it reads, and gives what it says until everything is there.
//! [`BasicGame`](crate::BasicGame) waits so for its whole pack; a game with
//! its own load waits for what its first frame reads.

use crate::alloc_prelude::*;

use shuyi_assets::bundle::Bundle;
use shuyi_ui::GameData;

use crate::app::Progress;

/// The files and folders a load waits for, and how many have arrived.
///
/// # Example
///
/// A load that waits for its text and its title's folder, then makes the
/// game. The card counts the two as they arrive; where nothing arrives in
/// time (a desktop, a test) the wait gives nothing, and the load is one
/// step.
///
/// ```
/// use shuyi_assets::bundle::Bundle;
/// use shuyi_platform::{Arrivals, Progress};
/// use shuyi_ui::{Game, GameData};
///
/// fn steps<G: GameData>(
///     bundle: Bundle,
///     make: impl Fn(&Bundle) -> Result<Game<G>, String>,
/// ) -> impl FnMut() -> Progress<G> {
///     let mut arrivals = Arrivals::of(&["en.ron", "title/"]);
///     move || {
///         if let Some(wait) = arrivals.poll(&bundle) {
///             return wait;
///         }
///         Progress::done(make(&bundle))
///     }
/// }
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Arrivals {
    /// Those that hadn't arrived when last asked.
    waiting: Vec<String>,
    /// How many there are in all.
    of: u32,
    /// Whether the last poll gave the count, and the next one waits.
    counted: bool,
}

impl Arrivals {
    /// The wait for each of `paths`: a file (`en.ron`) or a folder with
    /// everything under it (`title/`), as [`Bundle::arrived`] takes them.
    /// Each is a unit of the count.
    #[must_use]
    pub fn of(paths: &[&str]) -> Self {
        Self {
            waiting: paths.iter().map(|&path| path.to_owned()).collect(),
            of: u32::try_from(paths.len()).unwrap_or(u32::MAX),
            counted: false,
        }
    }

    /// The wait for every file of `bundle`, each folder and each file at
    /// its root a unit of the count. Nothing to wait for, and nothing
    /// listed, when every file is there already.
    #[must_use]
    pub fn whole(bundle: &Bundle) -> Self {
        if bundle.arrived("") {
            return Self::of(&[]);
        }
        let mut paths: Vec<&str> = bundle
            .files_under("")
            .into_iter()
            .map(|path| path.split_once('/').map_or(path, |(folder, _)| folder))
            .collect();
        paths.sort_unstable();
        paths.dedup();
        Self::of(&paths)
    }

    /// What the load's step gives now, or `None` once everything has
    /// arrived in `bundle` and the load can read it. While something hasn't,
    /// by turns: how many have ([`Progress::Of`]), then a wait
    /// ([`Progress::Wait`]), so each frame that waits shows its count on
    /// the card.
    ///
    /// Should the files stop arriving (the page's fetch broke), each counts
    /// as arrived, so the load reads the missing one and says so instead of
    /// waiting on.
    pub fn poll<G: GameData>(&mut self, bundle: &Bundle) -> Option<Progress<G>> {
        self.waiting.retain(|path| !bundle.arrived(path));
        if self.waiting.is_empty() {
            return None;
        }
        self.counted = !self.counted;
        if !self.counted {
            return Some(Progress::Wait);
        }
        let left = u32::try_from(self.waiting.len()).unwrap_or(u32::MAX);
        Some(Progress::Of {
            done: self.of.saturating_sub(left),
            of: self.of,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
