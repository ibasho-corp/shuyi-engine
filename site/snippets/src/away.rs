//! Chapter 7, the time away: a save that says when it was written, and the
//! seconds from then to its load as one command to the rules.

use serde::{Deserialize, Serialize};
use shuyi::assets::keymap::ActionSet;
use shuyi::core::prelude::{AwayFor, SaveFormat, WallTime};
use shuyi::prelude::{Ctx, FrameInput, GameData};
use shuyi::ui::storage::{KeepError, KeptSave};

// ANCHOR: away_rules
/// A bed of herbs that grows while the player is away.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bed {
    /// The leaves ready to pick.
    pub leaves: u64,
}

/// What can happen to the bed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// The player picks every leaf.
    Pick,
    /// The player was away this long.
    Away(AwayFor),
}

impl Bed {
    /// A leaf grows each minute: worked out from the count, with no loop.
    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Pick => self.leaves = 0,
            Command::Away(AwayFor(seconds)) => self.leaves += seconds / 60,
        }
    }
}
// ANCHOR_END: away_rules

// ANCHOR: away
/// The bed, and when it was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedSave {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The system's time then, if the platform gave one.
    pub written: Option<WallTime>,
    /// The bed.
    pub bed: Bed,
}

impl SaveFormat for BedSave {
    const NAME: &'static str = "BedSave";
    const VERSION: u32 = 1;
}

/// The longest time away that counts, in seconds: eight hours.
pub const LONGEST_AWAY: u64 = 8 * 60 * 60;

/// Saves the bed with the time.
pub fn save_bed<G: GameData>(
    kept: &mut KeptSave<BedSave>,
    ctx: &mut Ctx<G>,
    bed: &Bed,
) -> Result<(), KeepError> {
    let save = BedSave {
        version: BedSave::VERSION,
        written: ctx.wall_time(),
        bed: bed.clone(),
    };
    kept.write(&mut ctx.storage, &save)
}

/// The bed saved, and the command for the time since.
pub fn load_bed<G: GameData>(kept: &mut KeptSave<BedSave>, ctx: &Ctx<G>) -> Option<(Bed, Command)> {
    let save = kept.read(&ctx.storage).into_save()?;
    let away = ctx.away_since(save.written, LONGEST_AWAY);
    Some((save.bed, Command::Away(away)))
}
// ANCHOR_END: away

// ANCHOR: missed
/// The command for the time the running game missed, if it missed any.
pub fn missed<A: ActionSet>(input: &FrameInput<A>) -> Option<Command> {
    let away = input.away()?;
    Some(Command::Away(away.limited_to(LONGEST_AWAY)))
}
// ANCHOR_END: missed

#[cfg(test)]
mod tests {
    use shuyi::assets::keymap::UiAction;
    use shuyi::core::prelude::{Away, AwayCause};
    use shuyi::prelude::test::Harness;

    use super::*;
    use crate::game;

    // ANCHOR: test_away
    #[test]
    fn the_bed_grows_while_the_player_is_away() {
        let mut h = Harness::start(game().start()).unwrap();
        let mut kept = KeptSave::new("bed");
        h.set_wall_time(WallTime(1_800_000_000_000));
        save_bed(&mut kept, h.ctx_mut(), &Bed { leaves: 5 }).unwrap();

        // An hour later.
        h.set_wall_time(WallTime(1_800_003_600_000));
        let (mut bed, away) = load_bed(&mut kept, h.ctx()).unwrap();
        assert_eq!(away, Command::Away(AwayFor(3_600)));
        bed.apply(away);
        assert_eq!(bed.leaves, 65);
    }
    // ANCHOR_END: test_away

    #[test]
    fn a_sleep_while_the_game_runs_is_the_same_command() {
        let input = |away| FrameInput::<UiAction>::new(vec![], 0.0, vec![]).with_away(away);
        assert_eq!(missed(&input(None)), None);
        let slept = Away::new(3_600_000, AwayCause::Suspended);
        let hour = Command::Away(AwayFor(3_600));
        assert_eq!(missed(&input(Some(slept))), Some(hour));
    }

    #[test]
    fn a_week_counts_as_the_longest_time_and_picking_empties_the_bed() {
        let mut h = Harness::start(game().start()).unwrap();
        let mut kept = KeptSave::new("bed");
        assert_eq!(load_bed(&mut kept, h.ctx()), None);
        h.set_wall_time(WallTime(0));
        let mut bed = Bed { leaves: 5 };
        bed.apply(Command::Pick);
        save_bed(&mut kept, h.ctx_mut(), &bed).unwrap();
        h.set_wall_time(WallTime(7 * 24 * 3_600_000));
        let (mut bed, away) = load_bed(&mut kept, h.ctx()).unwrap();
        bed.apply(away);
        assert_eq!(bed.leaves, 480);
    }
}
