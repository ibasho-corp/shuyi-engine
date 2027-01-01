//! `playtest --part 2/3`: one of the equal shares a run's tries are cut
//! into, for a run split over several jobs that `--merge` then judges.

use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_core::bots::playtest::Tries;

/// One of a run's equal parts, `nth` of `of`: each plays its share of
/// every stage's tries. Written `2/3`, in the contract too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
#[non_exhaustive]
pub struct PlaytestPart {
    /// Which part, from 1.
    pub nth: u32,
    /// How many parts the run is cut into.
    pub of: u32,
}

impl PlaytestPart {
    /// This part's seeds of a run of `tries`: the seeds cut into runs as
    /// even as they go, the first ones a try longer when they don't
    /// divide. Or why there is no such part.
    pub(super) fn share(self, tries: &Tries) -> Result<Tries, String> {
        let Self { nth, of } = self;
        if nth == 0 || nth > of {
            return Err(format!("part: 1/{of} to {of}/{of}, not {self}"));
        }
        if of > tries.count {
            return Err(format!(
                "part: {} tries can't be cut into {of} parts",
                tries.count
            ));
        }
        let (each, longer) = (tries.count / of, tries.count % of);
        let before = nth - 1;
        let first = u64::from(before * each + before.min(longer));
        Ok(Tries::new(each + u32::from(nth <= longer))
            .with_seed(tries.seed + first)
            .with_turns(tries.turns))
    }
}

impl fmt::Display for PlaytestPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.nth, self.of)
    }
}

impl FromStr for PlaytestPart {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        text.split_once('/')
            .and_then(|(nth, of)| {
                Some(Self {
                    nth: nth.parse().ok()?,
                    of: of.parse().ok()?,
                })
            })
            .ok_or_else(|| format!("not a part, such as 2/3: {text}"))
    }
}

impl TryFrom<String> for PlaytestPart {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

impl From<PlaytestPart> for String {
    fn from(part: PlaytestPart) -> Self {
        part.to_string()
    }
}

#[cfg(test)]
mod tests;
