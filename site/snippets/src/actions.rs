//! Chapter 4, actions, never keys: the help line that names the player's
//! own keys, and an action set of a game's own, for a game that needs
//! more than the six moves of `UiAction`: written by `action_set!`, and
//! by hand, the long form.

use shuyi::assets::keymap::Chord;
use shuyi::prelude::text::StyledText;
use shuyi::prelude::*;
use shuyi::ui::input::help_keys::{HelpBar, key_name};

use crate::Data;
use crate::assets::Plan;

// ANCHOR: key_name
/// "Enter plants", or whichever key the player put on Confirm: text built
/// in code names a key through the player's keymap, never by its name.
pub fn plant_hint(ctx: &Ctx<Data>) -> String {
    let key = key_name(ctx.help_keys(), UiAction::Confirm);
    ctx.text_with("hint.plant", &[("key", &key)])
}
// ANCHOR_END: key_name

// ANCHOR: styled
/// The garden's help line on row `y`, each key in a key span: printed in
/// the palette's `key` colours, so the keys stand out, once the palette
/// has them; in the dim text's colour until then.
pub fn paint_help(ctx: &Ctx<Data>, buf: &mut GlyphBuffer, y: i32) {
    let help = ctx.text_styled("garden.help", &[]);
    let dim = ctx.palette.engine(EngineColor::TextDim);
    let panel = ctx.palette.engine(EngineColor::Panel);
    buf.print_styled(1, y, &help, ctx.palette.text_colors_on(dim, panel));
}
// ANCHOR_END: styled

// ANCHOR: help_bar
/// The garden's help line: "plant" only while there are seeds left, and
/// "leave" always.
pub fn garden_bar(ctx: &Ctx<Data>, seeds_left: bool) -> StyledText {
    HelpBar::new()
        .hint_if("garden.hint.plant", seeds_left)
        .hint("garden.hint.leave")
        .line(ctx)
}
// ANCHOR_END: help_bar

// ANCHOR: action_set_macro
shuyi::action_set! {
    /// The six moves, and a watering can on top.
    pub enum FarmAction: UiAction + {
        /// Water the plot, again and again while the key is held.
        Water: repeat,
        /// Look at the whole garden: a shortcut, which the player may
        /// leave with no key.
        Overview: optional,
    }
}
// ANCHOR_END: action_set_macro

// ANCHOR: no_controller
/// Moon Garden for a keyboard and a mouse alone: the same game, saying
/// that it takes no controller.
pub fn keys_only_game() -> BasicGame<UiAction, Plan> {
    crate::game().no_controller()
}
// ANCHOR_END: no_controller

// ANCHOR: action_set
/// The actions of a garden game that needs more than the six moves: a
/// watering can, and a key to leave with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GardenAction {
    /// Walk left.
    Left,
    /// Walk right.
    Right,
    /// Plant a seed.
    Plant,
    /// Water the plot: optional, so a player may leave it with no key.
    Water,
    /// Leave the garden.
    Leave,
}

impl ActionSet for GardenAction {
    /// No two actions share a key.
    type Group = ();

    const ALL: &'static [Self] = &[
        Self::Left,
        Self::Right,
        Self::Plant,
        Self::Water,
        Self::Leave,
    ];

    /// Its name in the keymap file and the player's saved keys.
    fn name(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Plant => "Plant",
            Self::Water => "Water",
            Self::Leave => "Leave",
        }
    }

    /// Walking repeats while the key is held.
    fn is_repeatable(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    /// Every action but watering must keep a key and a button.
    fn is_required(self) -> bool {
        self != Self::Water
    }

    fn is_rebindable(self) -> bool {
        true
    }

    fn group(self) {}

    /// What the engine's menus and screens take each for.
    fn ui(self) -> Option<UiAction> {
        match self {
            Self::Left => Some(UiAction::Left),
            Self::Right => Some(UiAction::Right),
            Self::Plant => Some(UiAction::Confirm),
            Self::Leave => Some(UiAction::Cancel),
            Self::Water => None,
        }
    }

    /// No key that the player can't move.
    fn fixed_keys() -> &'static [(Chord, Self)] {
        &[]
    }
}
// ANCHOR_END: action_set

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use shuyi::assets::keymap::KeymapDef;
    use shuyi::prelude::{Bundle, Layer};

    use super::*;
    use crate::game;

    #[test]
    fn the_hint_and_the_help_name_the_players_keys() {
        let h = game().harness();
        assert_eq!(plant_hint(h.ctx()), "Enter plants");
        assert_eq!(
            h.ctx().text_with("title.help", &[]),
            "Enter plant · Backspace leave"
        );
    }

    #[test]
    fn the_help_bar_leaves_out_what_does_nothing() {
        let h = game().harness();
        assert_eq!(
            garden_bar(h.ctx(), true).plain(),
            "Enter plant · Backspace leave"
        );
        assert_eq!(garden_bar(h.ctx(), false).plain(), "Backspace leave");
    }

    #[test]
    fn the_help_line_is_printed_with_its_keys_in_their_colours() {
        let h = game().harness();
        let ctx = h.ctx();
        let black = Rgb::new(0, 0, 0);
        let mut buf = GlyphBuffer::new(60, 2, Cell::new(' ', black, black));
        paint_help(ctx, &mut buf, 1);
        let help = ctx.text_with("garden.help", &[]);
        let row: String = (1..=help.chars().count())
            .map(|x| buf.get(i32::try_from(x).unwrap(), 1).unwrap().glyph)
            .collect();
        assert_eq!(row, help);
        // With no `key` in the palette, keys and words are the dim text's.
        let dim = ctx.palette.engine(EngineColor::TextDim);
        let panel = ctx.palette.engine(EngineColor::Panel);
        assert_eq!(
            *buf.get(1, 1).unwrap(),
            Cell::new(row.chars().next().unwrap(), dim, panel)
        );
    }

    #[test]
    fn the_macros_action_set_is_the_six_then_the_games_own() {
        let names: Vec<_> = FarmAction::ALL.iter().map(|a| a.name()).collect();
        assert_eq!(
            names,
            [
                "Up", "Down", "Left", "Right", "Confirm", "Cancel", "Water", "Overview"
            ]
        );
        assert!(FarmAction::Water.is_repeatable() && !FarmAction::Overview.is_repeatable());
        assert!(FarmAction::Water.is_required() && !FarmAction::Overview.is_required());
        assert_eq!(
            FarmAction::for_ui(UiAction::Cancel),
            Some(FarmAction::Cancel)
        );
        assert_eq!(FarmAction::Water.ui(), None);
        assert_eq!(
            FarmAction::Overview.label_key(),
            Some("key_bindings.action.overview")
        );
    }

    #[test]
    fn a_game_that_takes_no_controller_shows_its_keys_alone() {
        let h = keys_only_game().harness();
        assert!(!h.ctx().game.takes_controller() && !h.ctx().shows_controller());
        let taking = game().harness();
        assert!(taking.ctx().shows_controller());
    }

    #[test]
    fn the_action_sets_keymap_file_reads_with_every_action() {
        let text = include_bytes!("../actions/keymap.ron").to_vec();
        let files = BTreeMap::from([("keymap.ron".to_owned(), text)]);
        let bundle = Bundle::new(vec![Layer::owned("actions".to_owned(), files).unwrap()]);
        let formats = BasicData::<GardenAction, Plan>::formats();
        let keymap = formats.load::<KeymapDef<GardenAction>>(&bundle, "keymap");
        assert!(keymap.is_ok(), "{keymap:?}");
        assert_eq!(GardenAction::from_name("Water"), Some(GardenAction::Water));
        let repeats: Vec<_> = GardenAction::ALL
            .iter()
            .map(|a| a.is_repeatable())
            .collect();
        assert_eq!(repeats, [true, true, false, false, false]);
        let required: Vec<_> = GardenAction::ALL.iter().map(|a| a.is_required()).collect();
        assert_eq!(required, [true, true, true, false, true]);
        assert_eq!(
            GardenAction::for_ui(UiAction::Cancel),
            Some(GardenAction::Leave)
        );
    }
}
