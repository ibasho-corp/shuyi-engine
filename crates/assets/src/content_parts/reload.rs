//! Reading again what a changed file touches ([`Loaded::reload`]).

use core::any::{Any, TypeId};

use super::{ContentLoad, LoadProblems, Loaded, PartType, Ran};
use crate::bundle::Bundle;
use crate::hot::Reload;
use crate::prelude::*;

/// The values a [`Loaded::reload`] made anew, for the game to take over
/// those it can.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct NewValues(Vec<PartType>);

impl NewValues {
    /// Whether nothing was read again.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether the part of type `T` is new.
    #[must_use]
    pub fn has<T: Any>(&self) -> bool {
        self.0.iter().any(|key| key.id == TypeId::of::<T>())
    }

    /// The new parts, by their types' names, in the list's order.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.0.iter().map(|key| key.name)
    }
}

/// How a [`Loaded::reload`] went, as a [`Hot`](crate::hot::Hot) value says
/// it: what `Ctx::note_reload` takes.
impl From<&Result<NewValues, LoadProblems>> for Reload {
    fn from(reload: &Result<NewValues, LoadProblems>) -> Self {
        match reload {
            Ok(new) if new.is_empty() => Self::Unchanged,
            Ok(_) => Self::Reloaded,
            Err(problems) => Self::Failed(problems.errors.clone()),
        }
    }
}

impl Loaded {
    /// Runs again the parts that read a file among `changed` (paths in the
    /// bundle, as [`Bundle::bytes`] takes them), and every part and check
    /// that reads one of those, from `bundle`; and says which values are
    /// new. A part's files are those it asked `bundle` for, found or not, so
    /// one that appears is a change. A file new in a folder a part listed
    /// isn't, nor one a part only asked [`Bundle::has`] about.
    ///
    /// A module's `reloaded` hook calls it, in a debug build.
    ///
    /// ```
    /// use std::collections::BTreeMap;
    ///
    /// use shuyi_assets::ContentError;
    /// use shuyi_assets::bundle::{Bundle, Layer};
    /// use shuyi_assets::content_parts::ContentParts;
    ///
    /// struct Motto(String);
    ///
    /// fn motto(bundle: &Bundle) -> Result<Motto, Vec<ContentError>> {
    ///     let (_, text) = bundle.source("motto.txt").map_err(|e| vec![e])?;
    ///     Ok(Motto(text.into_owned()))
    /// }
    ///
    /// let files = BTreeMap::from([("motto.txt".to_owned(), b"Sow".to_vec())]);
    /// let bundle = Bundle::new(vec![Layer::owned("files".to_owned(), files).unwrap()]);
    /// let parts = ContentParts::new().part(motto).build().unwrap();
    /// let mut loaded = parts.load(&bundle).unwrap();
    ///
    /// bundle.replace("motto.txt", b"Reap".to_vec());
    /// let new = loaded.reload(&bundle, &["motto.txt".to_owned()]).unwrap();
    /// assert!(new.has::<Motto>());
    /// assert_eq!(loaded.get::<Motto>().0, "Reap");
    /// ```
    ///
    /// # Errors
    ///
    /// The problems of what it ran again. Every old value then stays, and
    /// the files of `changed` count as changed at the next reload too, until
    /// one is good.
    pub fn reload(
        &mut self,
        bundle: &Bundle,
        changed: &[String],
    ) -> Result<NewValues, LoadProblems> {
        // No change is no reason to read a broken file again each frame.
        if changed.is_empty() {
            return Ok(NewValues::default());
        }
        self.missed.extend(changed.iter().cloned());
        let mut values = self.values.clone();
        let mut ran = self.ran.clone();
        let mut todo = Vec::new();
        for &at in &self.plan.order {
            let node = &self.plan.nodes[at];
            let touched = !ran[at].reads.is_disjoint(&self.missed);
            // The values of what runs again are gone from `values` already.
            if touched || node.reads.iter().any(|key| !values.0.contains_key(&key.id)) {
                if let Some(key) = node.makes {
                    values.0.remove(&key.id);
                }
                ran[at] = Ran::default();
                todo.push(at);
            }
        }
        let mut again = todo.clone();
        again.sort_unstable();
        let load = ContentLoad {
            plan: self.plan.clone(),
            bundle: bundle.clone(),
            values,
            ran,
            todo,
            done: 0,
            steps: None,
        };
        *self = load.finish()?;
        let made = again.iter().filter_map(|&at| self.plan.nodes[at].makes);
        Ok(NewValues(made.collect()))
    }
}
