// The blank template's files, for the tests that load a game on the
// short path: `include!`d by ui's, platform's and cli's `basic` tests,
// by platform's `basic_reload` and ui's `one_language`. Not a module of its own.

// The template's English with its `{{name}}` filled, as `shuyi new` fills
// it: `the_templates_english_is_filled_as_a_new_games_is` holds the two
// together.
const EN: &[u8] = include_bytes!("template_en.ron");
const KEYMAP: &[u8] =
    include_bytes!("../../../../templates/shuyi-default/base/crates/game/files/keymap.ron");
const PALETTE: &[u8] =
    include_bytes!("../../../../templates/shuyi-default/base/crates/game/files/palette.ron");
const ATLAS_RON: &[u8] =
    include_bytes!("../../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
const ATLAS_PNG: &[u8] =
    include_bytes!("../../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");

/// The blank template's files: every file a game on the short path has.
static GOOD: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
];
