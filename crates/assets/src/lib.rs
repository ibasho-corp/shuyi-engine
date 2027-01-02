//! Shuyi Engine's assets: the bundle of files a game embeds, laid in layers
//! the game gives ([`bundle`]), errors that name a file, line and column
//! ([`error`]) and a list of those the readers gave ([`refused`]), RON
//! files read with those errors ([`ron`]), and RON text edited keeping its
//! comments and layout ([`ron_text`]); a row of a RON file written once over
//! a list ([`ron_template`]). On top of
//! them, the kinds of file every game has: images ([`image`]) and their
//! one-bit versions ([`bitmap`]), a font atlas
//! ([`font`]), named colours ([`palette`]) and their one-bit
//! patterns ([`onebit`]), lights ([`lighting`]),
//! the audio manifest ([`audio`]) and the credits ([`credits`]); the `.map`
//! text format of a grid map ([`grid_map`]) and a tileset's terrain tiles
//! ([`tileset`]); keymap files, generic over a
//! game's actions ([`keymap`]); and the text of a story game:
//! languages ([`lang`]), a names table ([`names`]), dialogue scripts
//! ([`dialogue`]), voice clips by line ([`voice`]), tips ([`tip`]) and
//! word wrap for text boxes ([`text`]); and
//! cinematics, timed shots of a game's own kinds ([`cinematic`]); and
//! event sequences, the steps a game's rules run, as files
//! ([`sequence`]); and
//! quests over the story's variables, as files ([`quest`]); and
//! tables of a game's own rows, which name each other by id ([`table`]); and
//! export targets' profiles ([`target`]); and sprite atlases, images
//! packed into pages ([`atlas`]); and named pictures per id
//! ([`picture_set`]); and animation clips, frames shown by the time
//! since a clip started, and sets of them over a picture ([`anim`]). With the `sfx` feature, sound
//! effects written as a few numbers (`sfx`); with the `corners` feature, a
//! terrain's corner pictures made from its one tile or cut from a bought
//! kit, and a Tiled tileset read (`tiled_tileset`), for a tool (`corners`); with the `parts` feature, part sets, pictures made of
//! grey-keyed parts and a look rolled from a seed (`parts`); with the
//! `json` and `csv` features, a game's own tables in JSON (`json`) and
//! CSV (`csv`), beside RON; with the `workbook` feature, one sheet of an
//! XLSX or ODS workbook (`sheet`). Each
//! is a pure parser; the game names its files, says what its own rules add,
//! and reads them from its bundle.
//!
//! Formats are plugins ([`format`](mod@format), ADR-0007): each kind of
//! asset is a plain type, the parsers above are formats of their kinds,
//! and a game registers its own kinds and formats beside the engine's in
//! a [`Formats`] registry, then asks it for an asset by id. Values that are
//! checked against each other load as parts that name what they read
//! ([`content_parts`]). A game may
//! ship its assets baked into one [`pack`] (`.shuyipak`), proven equal to
//! its sources. A closed build's copy names its recipient by a code in three
//! marks ([`recipient`]). A value read through the registry can reload when its files
//! change on disk ([`hot`]). Import settings, beside a file or for a whole
//! folder, say how it is read or baked ([`import_settings`]); a language's
//! messages choose their words by a number's plural or a value
//! ([`message`]); a picture is drawn in nine slices to fill any rectangle
//! ([`nine_slice`]); and the pack's checksum and a bundle's fingerprint
//! share one hash ([`fnv`]).
//!
//! For tests, behind the `golden` feature: golden tables (`golden`),
//! values a build gives pinned in a file, the same on every platform.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// What `std`'s prelude gives for free, for the `no_std` build.
mod prelude {
    pub use alloc::borrow::ToOwned;
    pub use alloc::boxed::Box;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec::Vec;
    pub use alloc::{format, vec};
}

pub mod anim;
pub mod atlas;
pub mod audio;
pub mod bitmap;
pub mod bundle;
pub mod cinematic;
pub mod content_parts;
#[cfg(feature = "corners")]
pub mod corners;
pub mod credits;
#[cfg(feature = "csv")]
pub mod csv;
pub mod dialogue;
pub mod error;
pub mod fnv;
pub mod font;
pub mod format;
// The engine's own fuzz driver (ticket 2020): semver doesn't cover them.
#[cfg(feature = "fuzz")]
#[doc(hidden)]
pub mod fuzz;
#[cfg(feature = "golden")]
pub mod golden;
pub mod grid_map;
pub mod hot;
pub mod image;
pub mod import_settings;
#[cfg(feature = "json")]
pub mod json;
pub mod keymap;
pub mod lang;
pub mod lighting;
mod lines;
pub mod message;
pub mod names;
pub mod nine_slice;
pub mod onebit;
pub mod pack;
pub mod palette;
#[cfg(feature = "parts")]
pub mod parts;
pub mod picture_set;
pub mod quest;
// The engine's own: semver doesn't cover it (its doc, ADR-0119).
#[doc(hidden)]
pub mod recipient;
pub mod refused;
pub mod ron;
pub mod ron_template;
pub mod ron_text;
pub mod sequence;
#[cfg(feature = "sfx")]
pub mod sfx;
#[cfg(feature = "workbook")]
pub mod sheet;
pub mod table;
pub mod target;
pub mod text;
#[cfg(feature = "corners")]
pub mod tiled_tileset;
pub mod tileset;
pub mod tip;
pub mod voice;

pub use bundle::{Bundle, Files, Layer};

/// What [`files!`] expands to names: not part of the API, which semver
/// doesn't cover (ADR-0119).
#[doc(hidden)]
pub mod __embed {
    pub use shuyi_embed_macros::table;
}
pub use error::{ContentError, ContentErrors, line_of};
pub use format::{AssetKind, AssetPath, DecodeCx, Encode, Format, Formats, Limits, TextFormat};
pub use grid_map::{GridMap, MapFeature, MapFormat, MapLook};
pub use ron::parse_ron;
