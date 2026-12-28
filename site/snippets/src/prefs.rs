//! Chapter 7, a setting of the game's own beside the engine's: the engine
//! saves both, in the player's profile.

use serde::{Deserialize, Serialize};
use shuyi::ui::settings::GameSettings;

// ANCHOR: prefs
/// The settings Moon Garden adds to the engine's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Whether each plant's name shows beside it.
    pub plant_names: bool,
}

impl GameSettings for Prefs {
    /// One palette: no color themes to pick from.
    type Theme = ();
}
// ANCHOR_END: prefs

#[cfg(test)]
mod tests {
    use shuyi::ui::settings::{Settings, TextSpeed};

    use super::*;

    // ANCHOR: test_prefs
    #[test]
    fn the_games_setting_is_saved_with_the_engines() {
        let mut settings = Settings::<Prefs>::default();
        settings.text_speed = TextSpeed::Fast;
        settings.game.plant_names = true;
        let saved = settings.to_ron();
        assert!(saved.ends_with("game:(plant_names:true))"));
        assert_eq!(Settings::from_ron(&saved), Ok(settings));
    }
    // ANCHOR_END: test_prefs
}
