//! The checks of the engine's own keys in a file of saves
//! ([`engine_checks`]).

use serde::Deserialize;
use shuyi_assets::keymap::{ActionSet, KeymapDef, Layout};

use super::{Checks, Verdict, layout};
use crate::ctx::{GameData, KEYBINDINGS_KEY};
use crate::input::PlayerKeys;
use crate::input::bindings::PLAYER_KEYS_VERSION;
use crate::settings::SETTINGS_KEY;
use crate::tips::TIPS_SEEN_KEY;

/// The key of the layout a game saved before the engine kept it in the
/// settings ([`GameData::old_layout_key`](crate::GameData::old_layout_key)).
const LAYOUT_KEY: &str = "layout";

/// The newest version of the engine's settings record this build reads.
/// Today's record names none.
const SETTINGS_RECORD_VERSION: u32 = 1;

/// The version a record names, whatever else it holds.
#[derive(Deserialize)]
struct Version {
    version: u32,
}

/// The checks of the four keys the engine keeps: the settings (its own
/// fields: a game's theme and settings are the game's to check), the key
/// bindings (read against `keymap`), the layout and the tips seen. Every
/// other key is [`Verdict::Unknown`], so a game adds its own with
/// [`Checks::with`]; to judge one of these four its own way, it puts its
/// check first, in a [`Checks`] that holds this one after it.
///
/// ```
/// use shuyi_ui::input::{KeymapDef, UiAction};
/// use shuyi_ui::storage::bundle::{Checks, EntryCheck, Verdict, engine_checks};
///
/// fn checks(keymap: &KeymapDef<UiAction>) -> Checks {
///     Checks::new()
///         .with(|key: &str, _: &str| match key {
///             "garden" => Verdict::Ready,
///             _ => Verdict::Unknown,
///         })
///         .with(engine_checks(keymap))
/// }
/// ```
///
/// A game played with the pointer alone uses [`engine_checks_of`].
pub fn engine_checks<A: ActionSet>(keymap: &KeymapDef<A>) -> Checks {
    checks(keymap, false)
}

/// As [`engine_checks`], by what `game` says: its keymap, and whether it is
/// played with the pointer alone ([`GameData::is_pointer_only`]), whose
/// saved keys read with any action unbound.
pub fn engine_checks_of<G: GameData>(game: &G) -> Checks {
    checks(game.keymap_def(), game.is_pointer_only())
}

/// The checks of a game on `keymap`, `pointer_only` or not.
fn checks<A: ActionSet>(keymap: &KeymapDef<A>, pointer_only: bool) -> Checks {
    let keymap = keymap.clone();
    Checks::new().with(move |key: &str, text: &str| check(&keymap, pointer_only, key, text))
}

/// The verdict of [`checks`] on the entry `key`, holding `text`.
fn check<A: ActionSet>(
    keymap: &KeymapDef<A>,
    pointer_only: bool,
    key: &str,
    text: &str,
) -> Verdict {
    match key {
        SETTINGS_KEY => settings(text),
        KEYBINDINGS_KEY => keys(keymap, pointer_only, text),
        LAYOUT_KEY => {
            let layout = Layout::from_name(text.trim());
            ready_if(layout.is_some_and(|l| keymap.has_layout(l)))
        }
        // One id a line: any text reads.
        TIPS_SEEN_KEY => Verdict::Ready,
        _ => Verdict::Unknown,
    }
}

/// [`Verdict::Ready`] if `reads`, else [`Verdict::Unreadable`].
fn ready_if(reads: bool) -> Verdict {
    if reads {
        Verdict::Ready
    } else {
        Verdict::Unreadable
    }
}

/// The version `text` names before anything else is read of it: a record,
/// with a name before it or none, comments aside. `None` for one that
/// names none, or isn't a record.
fn version(text: &str) -> Option<u32> {
    let named = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let text = layout::compact(text);
    let record = text.trim_start_matches(named).trim_start();
    ron::from_str::<Version>(record).ok().map(|v| v.version)
}

/// The verdict on the settings.
fn settings(text: &str) -> Verdict {
    match version(text) {
        Some(found) if found > SETTINGS_RECORD_VERSION => Verdict::Incompatible {
            found,
            wants: SETTINGS_RECORD_VERSION,
        },
        _ => ready_if(crate::settings::check_record(text).is_ok()),
    }
}

/// The verdict on the key bindings. The engine repairs what it can, so
/// they don't read only when nothing was left but the defaults, with a
/// warning.
fn keys<A: ActionSet>(keymap: &KeymapDef<A>, pointer_only: bool, text: &str) -> Verdict {
    match version(text) {
        Some(found) if !(1..=PLAYER_KEYS_VERSION).contains(&found) => Verdict::Incompatible {
            found,
            wants: PLAYER_KEYS_VERSION,
        },
        // A file of key bindings always names its version.
        None => Verdict::Unreadable,
        Some(_) => {
            let (keys, warnings) = PlayerKeys::<A>::from_ron_of(text, keymap, pointer_only);
            ready_if(warnings.is_empty() || keys != PlayerKeys::default())
        }
    }
}
