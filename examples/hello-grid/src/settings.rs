//! The game's own setting, the map's look: the engine saves it with the
//! player's other settings.

#[allow(unused_imports)]
use crate::prelude::*;

use serde::{Deserialize, Serialize};
use shuyi::ui::settings::GameSettings;

/// How the stage is drawn: which of the engine's skins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapLook {
    /// The glyph skin: two cells a tile.
    #[default]
    Glyphs,
    /// The sprite skin, with the tiles of `tiles.png`.
    Tiles,
}

impl MapLook {
    /// Every look, in the options' order, with the text key of its name.
    pub const ALL: [(MapLook, &'static str); 2] = [
        (MapLook::Glyphs, "look.glyphs"),
        (MapLook::Tiles, "look.tiles"),
    ];

    /// Its place in [`ALL`](Self::ALL).
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&(l, _)| l == self).unwrap_or(0)
    }
}

/// The game's own settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// How the stage is drawn.
    pub look: MapLook,
}

impl GameSettings for Prefs {
    /// One palette: no themes.
    type Theme = ();
}

#[cfg(test)]
mod tests {
    use super::*;
    use shuyi::ui::settings::Settings;

    #[test]
    fn the_look_is_saved_and_a_save_from_before_the_engine_saved_its_own_reads() {
        let mut s = Settings::<Prefs>::default();
        s.game.look = MapLook::Tiles;
        let saved = s.to_ron();
        assert!(saved.ends_with("game:(look:Tiles))"), "{saved}");
        assert_eq!(Settings::from_ron(&saved), Ok(s.clone()));
        assert_eq!(Settings::from_ron("Settings(look: Tiles)"), Ok(s));
        assert_eq!(
            Settings::from_ron("Settings()"),
            Ok(Settings::<Prefs>::default())
        );
        assert!(Settings::<Prefs>::from_ron("(look: Sideways)").is_err());
    }

    #[test]
    fn each_look_has_its_place_and_name() {
        assert_eq!(MapLook::Glyphs.index(), 0);
        assert_eq!(MapLook::Tiles.index(), 1);
        assert_eq!(MapLook::default(), MapLook::Glyphs);
    }
}
