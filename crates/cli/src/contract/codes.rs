//! Problem codes (ADR-0028): every error the contract gives carries a
//! stable code, `SH` and four digits, whose first digit is its class, and
//! the class sets the exit code. Each code has a row here, with a help
//! line, and a page in `crates/cli/errors/` that `shuyi explain <code>`
//! prints.
//!
//! | Class | Codes | Exit code | Means |
//! | ----- | ----- | --------- | ----- |
//! | usage | `SH0nnn` | 2 | the arguments or the input are wrong: change the command |
//! | setup | `SH1nnn` | 3 | the project file or the toolchain needs fixing: fix it, then run the same command again |
//! | content | `SH2nnn` | 1 | a file of the game's content has a problem |
//! | operation | `SH3nnn` | 1 | the operation failed on something else: the game's tools, a target, a file it reads or writes |
//!
//! A code is never reused or renumbered: a retired one keeps its row and
//! its page. A new error gets a new code, its row and its page in the same
//! change. The content codes of the game's files are
//! `shuyi_assets::error::codes`; those of its code, `SH21nn` (`lint`);
//! those of its ship bar, `SH22nn` (`verify --complete`); and the tools'
//! own are here.

use std::fmt::Write as _;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub use shuyi_assets::error::Code;
use shuyi_assets::error::codes as content;

use super::Problem;

/// `wrong-arguments`: the arguments or the input are wrong.
pub const WRONG_ARGUMENTS: Code = Code("SH0001");
/// `no-session`: an MCP session tool was called with no game started.
pub const NO_SESSION: Code = Code("SH0002");
/// `unknown-module`: `add` was given a name that is no module the game's
/// engine builds.
pub const UNKNOWN_MODULE: Code = Code("SH0003");
/// `link-token`: `attach` gave a token the build doesn't have, and it
/// closed the link.
pub const LINK_TOKEN: Code = Code("SH0004");
/// `no-value`: `scene --path` was given a JSON Pointer that names nothing
/// in the scene's data.
pub const NO_VALUE: Code = Code("SH0005");
/// `repo-name`: `repos` was given, or made, a repository name GitHub
/// refuses, or one that is taken.
pub const REPO_NAME: Code = Code("SH0006");
/// `not-a-worktree`: `seed-target --into` names a folder that is no
/// worktree of this repository.
pub const NOT_A_WORKTREE: Code = Code("SH0007");
/// `same-worktree`: `seed-target --into` names the worktree it runs in.
pub const SAME_WORKTREE: Code = Code("SH0008");
/// `session-moved`: an MCP session call `expect`ed a run and frame the
/// session has moved on from.
pub const SESSION_MOVED: Code = Code("SH0009");
/// `no-project`: no `shuyi.ron` here or above.
pub const NO_PROJECT: Code = Code("SH1001");
/// `project-file`: `shuyi.ron` doesn't read, or lacks what the command
/// needs.
pub const PROJECT_FILE: Code = Code("SH1002");
/// `toolchain`: a piece of the toolchain is missing or doesn't start.
pub const TOOLCHAIN: Code = Code("SH1003");
/// `engine-dependency`: the game's `Cargo.toml` has no `shuyi`
/// dependency, or the engine checkout it names can't be read.
pub const ENGINE_DEPENDENCY: Code = Code("SH1004");
/// `no-build`: `attach` found no build listening at the address.
pub const NO_BUILD: Code = Code("SH1005");
/// `link-version`: the build speaks another link version than this
/// `shuyi`.
pub const LINK_VERSION: Code = Code("SH1006");
/// `no-gh`: `repos` needs GitHub's CLI, `gh`, which isn't installed.
pub const NO_GH: Code = Code("SH1007");
/// `gh-signed-out`: `gh` isn't signed in to github.com.
pub const GH_SIGNED_OUT: Code = Code("SH1008");
/// `gh-scope`: `gh`'s sign-in lacks a scope `repos` needs.
pub const GH_SCOPE: Code = Code("SH1009");
/// `no-repository`: `trim-targets` or `seed-target` found the game in no
/// git repository of its own.
pub const NO_REPOSITORY: Code = Code("SH1010");
/// `no-donor-build`: `seed-target` runs in a worktree with no build to
/// seed from (`target/debug/`).
pub const NO_DONOR_BUILD: Code = Code("SH1011");
/// `no-blender`: `blender run` found no Blender to run.
pub const NO_BLENDER: Code = Code("SH1012");
/// `hard-coded-key`: the game's code or text names a key (`lint`'s
/// `check-keys`).
pub const HARD_CODED_KEY: Code = Code("SH2101");
/// `screen-text`: a screen's text is written in its code, or a screen
/// reads a data name itself (`lint`'s `check-text`).
pub const SCREEN_TEXT: Code = Code("SH2102");
/// `rules-fence`: the rules crate uses what its fence bans: a hash map, a
/// float, a clock, file I/O, outside luck (`lint`).
pub const RULES_FENCE: Code = Code("SH2103");
/// `rules-dependency`: the rules crate depends on a screen, device or
/// tool crate, or on outside luck (`lint`).
pub const RULES_DEPENDENCY: Code = Code("SH2104");
/// `screen-skin`: a screen's `draw` does more than hand its view to a
/// skin, or its logic names how things look (`lint`).
pub const SCREEN_SKIN: Code = Code("SH2105");
/// `ship-title`: a fresh game doesn't open on its title (`verify
/// --complete`).
pub const SHIP_TITLE: Code = Code("SH2201");
/// `ship-menus`: no way from the title into play by the menus' Confirm.
pub const SHIP_MENUS: Code = Code("SH2202");
/// `ship-pause`: in play, the pause steps don't open the pause screen.
pub const SHIP_PAUSE: Code = Code("SH2203");
/// `ship-settings`: the game has no settings screen, or none that
/// rebinds the keys.
pub const SHIP_SETTINGS: Code = Code("SH2204");
/// `ship-hud`: the scene in play lacks the values the HUD shows.
pub const SHIP_HUD: Code = Code("SH2205");
/// `ship-win`: no scenario ends won.
pub const SHIP_WIN: Code = Code("SH2206");
/// `ship-lose`: no scenario ends lost.
pub const SHIP_LOSE: Code = Code("SH2207");
/// `ship-restart`: once a run has ended, the restart steps don't start a
/// new one.
pub const SHIP_RESTART: Code = Code("SH2208");
/// `ship-levels`: the scene in play counts fewer levels than the bar's.
pub const SHIP_LEVELS: Code = Code("SH2209");
/// `ship-audio`: `audio.ron` names no music cue, or no sound cue.
pub const SHIP_AUDIO: Code = Code("SH2210");
/// `ship-credits`: the game has no credits screen.
pub const SHIP_CREDITS: Code = Code("SH2211");
/// `ship-placeholder`: a text of the game is still a placeholder.
pub const SHIP_PLACEHOLDER: Code = Code("SH2212");
/// `ship-web`: the web export doesn't build.
pub const SHIP_WEB: Code = Code("SH2213");
/// `play.ron`'s `ship.not_ours` waives what can't be waived, or gives no
/// reason.
pub const SHIP_NOT_OURS: Code = Code("SH2214");
/// `not-offered`: the game's tools don't offer the operation.
pub const NOT_OFFERED: Code = Code("SH3001");
/// `game-error`: the game's tools failed.
pub const GAME_ERROR: Code = Code("SH3002");
/// `target`: no such target, or the target profiles don't load.
pub const TARGET: Code = Code("SH3003");
/// `file`: a file the operation reads or writes can't be.
pub const FILE: Code = Code("SH3004");
/// `game-program`: the game's tool program didn't build, or stopped
/// before it answered.
pub const GAME_PROGRAM: Code = Code("SH3005");
/// `link-lost`: the build's link is held by another client, closed, or
/// answered what `attach` can't read.
pub const LINK_LOST: Code = Code("SH3006");
/// `other-stamp`: `replay` was given a record made by another engine,
/// another build of the game or other content.
pub const OTHER_STAMP: Code = Code("SH3007");
/// `target-check`: `export` ran the target's check, which found errors,
/// and built nothing.
pub const TARGET_CHECK: Code = Code("SH3008");
/// `build-path`: `export` (or `web --release`) found a path of the build
/// machine in the built program, and refused the package.
pub const BUILD_PATH: Code = Code("SH3009");
/// `no-exporter`: the target passes its check, but has no exporter, or no
/// run step, yet.
pub const NO_EXPORTER: Code = Code("SH3010");
/// `package`: `export`'s build, or writing its package, failed.
pub const PACKAGE: Code = Code("SH3011");
/// `disclosure`: `export` found what the game's `disclosure` part doesn't
/// allow in the final package, and removed it.
pub const DISCLOSURE: Code = Code("SH3012");
/// `not-yours`: a repository `repos` would set up exists, and the
/// signed-in user can't administer it.
pub const NOT_YOURS: Code = Code("SH3013");
/// `github`: a step of `repos` on GitHub or in git failed.
pub const GITHUB: Code = Code("SH3014");
/// `reveal-kit`: `reveal verify` found a reveal kit changed, incomplete or
/// holding more than its manifest lists.
pub const REVEAL_KIT: Code = Code("SH3015");
/// `build-running`: `seed-target` found a cargo build running in one of
/// the two worktrees.
pub const BUILD_RUNNING: Code = Code("SH3016");
/// `other-volume`: `seed-target`'s two worktrees are on different
/// volumes, which a hard link can't cross.
pub const OTHER_VOLUME: Code = Code("SH3017");
/// `crash-report`: `crash` or `replay --crash` was given a file that
/// doesn't read as a crash report.
pub const CRASH_REPORT: Code = Code("SH3018");
/// `no-crash-record`: `replay --crash` was given a crash report that
/// holds no record of the game's play.
pub const NO_CRASH_RECORD: Code = Code("SH3019");
/// `debug-file`: `crash --symbols` was given a file that doesn't read as
/// a program with its debug information (a PE or ELF file).
pub const DEBUG_FILE: Code = Code("SH3020");
/// `stale-base`: `patch` was given the hash of a file that has changed
/// since: nothing was written.
pub const STALE_BASE: Code = Code("SH3021");
/// `past-the-feed`: `changes` was given a commit of `main` newer than the
/// change feed's newest: nothing past the feed's end is known yet.
pub const PAST_THE_FEED: Code = Code("SH3022");
/// `unplaced`: `changes` was given a commit in no entry of the feed, and
/// GitHub couldn't say whether it is newer or older than the feed.
pub const UNPLACED: Code = Code("SH3023");
/// `blender-failed`: the script `blender run` ran failed in Blender.
pub const BLENDER_FAILED: Code = Code("SH3024");
/// `missing-output`: a file a Blender script promised wasn't written.
pub const MISSING_OUTPUT: Code = Code("SH3025");
/// `gltf-output`: a glTF a Blender script wrote doesn't read as glTF 2.0.
pub const GLTF_OUTPUT: Code = Code("SH3026");
/// `no-keyboard`: `check --target` was asked about a target with no
/// keyboard, for a game that takes no controller.
pub const NO_KEYBOARD: Code = Code("SH3027");
/// No build in the language asked for (`bake --lang`, `export --lang`).
pub const LANGUAGE: Code = Code("SH3028");

/// A code's class: what kind of fix it asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Class {
    /// The arguments or the input are wrong: change the command.
    Usage,
    /// The project file or the toolchain needs fixing: fix it, then run
    /// the same command again.
    Setup,
    /// A file of the game's content has a problem.
    Content,
    /// The operation failed on something else.
    Operation,
}

impl Class {
    /// Every class, by its digit.
    pub const ALL: [Class; 4] = [Class::Usage, Class::Setup, Class::Content, Class::Operation];

    /// The process exit code of an error of this class.
    pub fn exit_code(self) -> u8 {
        match self {
            Class::Usage => 2,
            Class::Setup => 3,
            Class::Content | Class::Operation => 1,
        }
    }

    /// The first digit of its codes.
    pub fn digit(self) -> char {
        match self {
            Class::Usage => '0',
            Class::Setup => '1',
            Class::Content => '2',
            Class::Operation => '3',
        }
    }

    /// Its name (`usage`).
    pub fn name(self) -> &'static str {
        match self {
            Class::Usage => "usage",
            Class::Setup => "setup",
            Class::Content => "content",
            Class::Operation => "operation",
        }
    }

    /// The class of `code`, by its first digit.
    pub fn of(code: &str) -> Option<Class> {
        let digit = code.strip_prefix("SH")?.chars().next()?;
        Class::ALL.into_iter().find(|class| class.digit() == digit)
    }
}

/// A code's row, read field by field (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry {
    /// The code.
    pub code: Code,
    /// Its kebab-case name, as stable as the code (`missing-file`).
    pub name: &'static str,
    /// Its class.
    pub class: Class,
    /// What went wrong, in a few words.
    pub title: &'static str,
    /// How to fix it, in a line.
    pub help: &'static str,
    /// Its page, `crates/cli/errors/<code>.md`.
    pub page: &'static str,
    /// Whether it is retired: no error gives it any more.
    pub retired: bool,
}

/// The row of `code`, named `name`, in `class`.
macro_rules! row {
    ($code:expr, $name:literal, $class:ident, $file:literal, $title:literal, $help:literal) => {
        Entry {
            code: $code,
            name: $name,
            class: Class::$class,
            title: $title,
            help: $help,
            page: include_str!(concat!("../../errors/", $file, ".md")),
            retired: false,
        }
    };
}

/// Every code, in order.
pub static TABLE: &[Entry] = &[
    row!(
        WRONG_ARGUMENTS,
        "wrong-arguments",
        Usage,
        "SH0001",
        "The command's arguments or input are wrong",
        "read the usage, change the command, and run it again"
    ),
    row!(
        NO_SESSION,
        "no-session",
        Usage,
        "SH0002",
        "No game is running in the MCP session",
        "call `start` first (with the game's folder as `project`), then the session's other tools"
    ),
    row!(
        UNKNOWN_MODULE,
        "unknown-module",
        Usage,
        "SH0003",
        "No module of that name is built in the game's engine",
        "pass one of the names the message lists (`shuyi modules` lists them); a module the \
         catalog plans isn't built yet"
    ),
    row!(
        LINK_TOKEN,
        "link-token",
        Usage,
        "SH0004",
        "The build closed the link at its hello: the token is wrong",
        "pass the token of the build's log line `shuyi link: listening on <address>, token \
         <token>` as --token (it changes each start, unless SHUYI_LINK_TOKEN sets it)"
    ),
    row!(
        NO_VALUE,
        "no-value",
        Usage,
        "SH0005",
        "The JSON Pointer names no value in the scene's data",
        "pass a pointer to a key the message lists (`/hero/x`); `scene --json` shows the whole \
         data, and `scene --shape` its shape"
    ),
    row!(
        REPO_NAME,
        "repo-name",
        Usage,
        "SH0006",
        "GitHub refuses the repository's name, or it is taken",
        "pass another name with --name (letters, digits, `.`, `-` and `_`), then run `shuyi \
         repos` again"
    ),
    row!(
        NOT_A_WORKTREE,
        "not-a-worktree",
        Usage,
        "SH0007",
        "The folder is no worktree of this repository",
        "pass --into the new worktree's folder, one `git worktree list` lists, and run the \
         command in the warm checkout"
    ),
    row!(
        SAME_WORKTREE,
        "same-worktree",
        Usage,
        "SH0008",
        "The worktree to seed is the one the command runs in",
        "run `seed-target` in the warm checkout (the first line of `git worktree list \
         --porcelain`), with --into the new worktree"
    ),
    row!(
        SESSION_MOVED,
        "session-moved",
        Usage,
        "SH0009",
        "The session moved since the answer the call expects",
        "read the session again (`scene`, or a `step` of no frames), then call again with \
         that answer's `run` and `frames` as `expect`, or with no `expect`"
    ),
    row!(
        NO_PROJECT,
        "no-project",
        Setup,
        "SH1001",
        "No shuyi.ron here or in a folder above",
        "run the command in a game's folder (one holding shuyi.ron, or below it), or make a game \
         with `shuyi new`"
    ),
    row!(
        PROJECT_FILE,
        "project-file",
        Setup,
        "SH1002",
        "shuyi.ron doesn't read, or lacks what the command needs",
        "fix shuyi.ron as the message says, then run the same command again"
    ),
    row!(
        TOOLCHAIN,
        "toolchain",
        Setup,
        "SH1003",
        "A piece of the toolchain is missing",
        "run `shuyi doctor` and fix each failed check as its help says, then run the same \
         command again"
    ),
    row!(
        ENGINE_DEPENDENCY,
        "engine-dependency",
        Setup,
        "SH1004",
        "The game doesn't depend on the engine through the shuyi crate",
        "depend on the engine's `shuyi` crate in the game's Cargo.toml, as `shuyi new` writes \
         it, and check that the engine it names is there; then run the same command again"
    ),
    row!(
        NO_BUILD,
        "no-build",
        Setup,
        "SH1005",
        "No build is listening at the address",
        "start the game's debug build with its `link` feature and SHUYI_LINK set (`SHUYI_LINK=0 \
         cargo run --features link`), then attach to the address its log line gives"
    ),
    row!(
        LINK_VERSION,
        "link-version",
        Setup,
        "SH1006",
        "The build speaks another link version than this shuyi",
        "attach with the shuyi of the engine the build was made with (the game's own `cargo \
         shuyi`), or build the game again on this engine, then attach again"
    ),
    row!(
        NO_GH,
        "no-gh",
        Setup,
        "SH1007",
        "GitHub's CLI, gh, isn't installed",
        "install gh (https://cli.github.com; on Windows `winget install -e --id GitHub.cli`), \
         sign in with `gh auth login`, then run `shuyi repos` again"
    ),
    row!(
        GH_SIGNED_OUT,
        "gh-signed-out",
        Setup,
        "SH1008",
        "gh isn't signed in to GitHub",
        "run `gh auth login` and sign in to github.com, then run `shuyi repos` again"
    ),
    row!(
        GH_SCOPE,
        "gh-scope",
        Setup,
        "SH1009",
        "gh's sign-in lacks a scope shuyi repos needs",
        "run `gh auth refresh -h github.com -s repo,workflow`, then run `shuyi repos` again"
    ),
    row!(
        NO_REPOSITORY,
        "no-repository",
        Setup,
        "SH1010",
        "The game is in no git repository of its own",
        "put the game in git (`git init`, or `shuyi repos`), then run the same command again"
    ),
    row!(
        NO_DONOR_BUILD,
        "no-donor-build",
        Setup,
        "SH1011",
        "The warm checkout has no build to seed from",
        "build there first (`cargo test --workspace --no-run`), or run `seed-target` in a \
         worktree that has built"
    ),
    row!(
        NO_BLENDER,
        "no-blender",
        Setup,
        "SH1012",
        "No Blender to run",
        "install Blender (https://www.blender.org/download), or name its program in shuyi.ron's \
         `blender:`"
    ),
    row!(
        content::PARSE,
        "parse",
        Content,
        "SH2001",
        "A text file's syntax is wrong",
        "fix the file at the line and column given: the message says what was expected there"
    ),
    row!(
        content::NOT_TEXT,
        "not-text",
        Content,
        "SH2002",
        "A text file isn't valid UTF-8",
        "save the file as UTF-8 text"
    ),
    row!(
        content::MISSING_FILE,
        "missing-file",
        Content,
        "SH2003",
        "A file isn't there",
        "add the file at that path, or fix the name that asks for it"
    ),
    row!(
        content::AMBIGUOUS_FILE,
        "ambiguous-file",
        Content,
        "SH2004",
        "Several files could be the asset",
        "name the file meant with its extension, or remove the others"
    ),
    row!(
        content::NO_FORMAT,
        "no-format",
        Content,
        "SH2005",
        "No format reads the file",
        "give the file an extension a format of its kind claims, or register a format that \
         reads it"
    ),
    row!(
        content::TOO_BIG,
        "too-big",
        Content,
        "SH2006",
        "A file is bigger than its format reads",
        "make the file smaller, or split it"
    ),
    row!(
        content::PACK_DIFFERS,
        "pack-differs",
        Content,
        "SH2007",
        "The pack differs from its sources",
        "bake the pack again with `shuyi bake`; if it still differs, the kind's packed format \
         loses something"
    ),
    row!(
        content::UNKNOWN_NAME,
        "unknown-name",
        Content,
        "SH2008",
        "A name in the file isn't one it may use",
        "use one of the names the message lists, or fix the spelling"
    ),
    row!(
        content::DUPLICATE,
        "duplicate",
        Content,
        "SH2009",
        "Something given once is given twice",
        "keep one of the two: remove or rename the other"
    ),
    row!(
        content::OUT_OF_RANGE,
        "out-of-range",
        Content,
        "SH2010",
        "A number or a size is out of range",
        "bring it within the range the message gives"
    ),
    row!(
        content::MISSING_TEXT_KEY,
        "missing-text-key",
        Content,
        "SH2014",
        "A screen asks for a key the source text lacks",
        "add the key to the source language file (`en.ron`), or ask for a key it has"
    ),
    row!(
        content::UNFILLED_PLACEHOLDER,
        "unfilled-placeholder",
        Content,
        "SH2015",
        "Nothing fills a placeholder of a text",
        "pass the value under the placeholder's name, or rename the placeholder to one the screen passes"
    ),
    row!(
        content::PLURAL_WITH_NO_NUMBER,
        "plural-with-no-number",
        Content,
        "SH2016",
        "A plural has no number to choose by",
        "pass the value as an integer, not as text"
    ),
    row!(
        content::UNDRAWN_CHARACTER,
        "undrawn-character",
        Content,
        "SH2017",
        "No font of a text can draw one of its characters",
        "add the character to the font's atlas, give the font a fallback that has it, or change the text"
    ),
    row!(
        HARD_CODED_KEY,
        "hard-coded-key",
        Content,
        "SH2101",
        "The game's code or text names a key",
        "react to an action instead, and name a key in text through the player's keymap"
    ),
    row!(
        SCREEN_TEXT,
        "screen-text",
        Content,
        "SH2102",
        "A screen's text is written in its code",
        "put the text in the language file and ask for it by key; show a data name through the game's words helpers"
    ),
    row!(
        RULES_FENCE,
        "rules-fence",
        Content,
        "SH2103",
        "The rules use what keeps them from being pure and deterministic",
        "use what the message's reason names: BTreeMap for a hash map, whole numbers for a float, turns or a Command for the time, crates/game for files, the state's SimRng for luck"
    ),
    row!(
        RULES_DEPENDENCY,
        "rules-dependency",
        Content,
        "SH2104",
        "The rules depend on a screen, device or tool crate",
        "remove the dependency from the rules (the command shows the way in) and move the code that needs it to crates/game"
    ),
    row!(
        SCREEN_SKIN,
        "screen-skin",
        Content,
        "SH2105",
        "A screen's draw or logic says how things look",
        "make draw one call that hands the view to a skin, and move colors, rectangles and cells into the skin"
    ),
    row!(
        SHIP_TITLE,
        "ship-title",
        Content,
        "SH2201",
        "A fresh game doesn't open on its title",
        "make the title the game's first screen, or name the screen it opens on as ship.title in \
         play.ron"
    ),
    row!(
        SHIP_MENUS,
        "ship-menus",
        Content,
        "SH2202",
        "No way from the title into play by the menus",
        "write ship.play in play.ron: the actions from the title into play, a Confirm on each \
         menu (act(\"Confirm\"))"
    ),
    row!(
        SHIP_PAUSE,
        "ship-pause",
        Content,
        "SH2203",
        "In play, the pause steps don't open the pause screen",
        "open the engine's pause menu in play (on Cancel, say), or write the steps that pause as \
         ship.pause and its screen as ship.pause_screen, or a scene pointer that is true while \
         paused as ship.pause_at"
    ),
    row!(
        SHIP_SETTINGS,
        "ship-settings",
        Content,
        "SH2204",
        "No settings screen, or none that rebinds the keys",
        "add the engine's options and key bindings screens to the game's screens, or name the \
         game's own as ship.settings and ship.rebinding"
    ),
    row!(
        SHIP_HUD,
        "ship-hud",
        Content,
        "SH2205",
        "The scene in play lacks the values the HUD shows",
        "list the HUD's values as ship.hud (/scene/data/score), and put each in the scene's data"
    ),
    row!(
        SHIP_WIN,
        "ship-win",
        Content,
        "SH2206",
        "No scenario ends won",
        "write play.ron's win, and a scenario that plays to it"
    ),
    row!(
        SHIP_LOSE,
        "ship-lose",
        Content,
        "SH2207",
        "No scenario ends lost",
        "write play.ron's lose, and a scenario that plays to it"
    ),
    row!(
        SHIP_RESTART,
        "ship-restart",
        Content,
        "SH2208",
        "Once a run has ended, the restart steps don't start a new one",
        "offer Play again where a run ends (the engine's end of a run), or write its steps as \
         ship.restart"
    ),
    row!(
        SHIP_LEVELS,
        "ship-levels",
        Content,
        "SH2209",
        "The scene in play counts fewer levels than the bar's",
        "write ship.levels (where the scene counts the levels, and the fewest), and make the \
         levels"
    ),
    row!(
        SHIP_AUDIO,
        "ship-audio",
        Content,
        "SH2210",
        "audio.ron names no music cue, or no sound cue",
        "add the missing cues to the game's files/audio.ron (or the file ship.audio_file \
         names), and play them"
    ),
    row!(
        SHIP_CREDITS,
        "ship-credits",
        Content,
        "SH2211",
        "No credits screen",
        "add a screen named credits that the title reaches, or name the game's own as \
         ship.credits"
    ),
    row!(
        SHIP_PLACEHOLDER,
        "ship-placeholder",
        Content,
        "SH2212",
        "A text of the game is still a placeholder",
        "write the real text in each place the message names, where `{{` or TODO stands now"
    ),
    row!(
        SHIP_WEB,
        "ship-web",
        Content,
        "SH2213",
        "The web export doesn't build",
        "fix what the export's error says (`shuyi export web` shows it too), then verify again"
    ),
    row!(
        SHIP_NOT_OURS,
        "ship-not-ours",
        Content,
        "SH2214",
        "play.ron waives a part of the ship bar that it can't",
        "in ship.not_ours, name only win, lose, restart, levels or rebinding, each with a reason; \
         waiving rebinding, leave ship.rebinding out"
    ),
    row!(
        NOT_OFFERED,
        "not-offered",
        Operation,
        "SH3001",
        "The game's tools don't offer the operation",
        "write the GameTools method the message names in the game's tool program"
    ),
    row!(
        GAME_ERROR,
        "game-error",
        Operation,
        "SH3002",
        "The game's tools failed",
        "fix what the message says in the game's content or tools, then run the command again"
    ),
    row!(
        TARGET,
        "target",
        Operation,
        "SH3003",
        "No such target, or the target profiles don't load",
        "name a target the message lists, or fix the target profiles' files"
    ),
    row!(
        FILE,
        "file",
        Operation,
        "SH3004",
        "A file the operation reads or writes can't be",
        "check the path and the folder's permissions: the message gives the system's reason"
    ),
    row!(
        GAME_PROGRAM,
        "game-program",
        Operation,
        "SH3005",
        "The game's tool program didn't build, or stopped before it answered",
        "fix what its output in the message says (a compile error, a panic) in the game's tool \
         program, or in the project's own MCP server when the message names that, then call the \
         tool again; the session, if one ran, has ended: `start` it again"
    ),
    row!(
        LINK_LOST,
        "link-lost",
        Operation,
        "SH3006",
        "The build's link is busy, closed, or answered what shuyi can't read",
        "detach the other client attached to the build, or start the build again, then attach \
         again"
    ),
    row!(
        OTHER_STAMP,
        "other-stamp",
        Operation,
        "SH3007",
        "The record was made by another build or with other content",
        "make the record again with this build, or replay it with --any-stamp to run it anyway"
    ),
    row!(
        TARGET_CHECK,
        "target-check",
        Operation,
        "SH3008",
        "The target's check found errors, so nothing was exported",
        "fix each error the message lists (`check --target <profile>` shows them too), then \
         export again"
    ),
    row!(
        BUILD_PATH,
        "build-path",
        Operation,
        "SH3009",
        "The built program holds a path of the build machine",
        "find the code that writes the path into the program as a value (env!(\"CARGO_MANIFEST_DIR\"), \
         OUT_DIR) and keep it out of what ships, and keep CARGO_HOME and the target folder where \
         cargo puts them"
    ),
    row!(
        NO_EXPORTER,
        "no-exporter",
        Operation,
        "SH3010",
        "The target has no exporter, or no run step, yet",
        "export for a target the message lists, or run the package by hand"
    ),
    row!(
        PACKAGE,
        "package",
        Operation,
        "SH3011",
        "The export's build, or writing its package, failed",
        "fix what the message says (a compile error, a tool that failed, a folder that can't be \
         written), then export again"
    ),
    row!(
        DISCLOSURE,
        "disclosure",
        Operation,
        "SH3012",
        "The final package holds what the game's disclosure part doesn't allow",
        "for each file the message names, take it out of what is built, or add it to the part if \
         it is meant to ship, then export again"
    ),
    row!(
        NOT_YOURS,
        "not-yours",
        Operation,
        "SH3013",
        "The repository exists, and you can't administer it",
        "sign gh in as the repository's owner or an admin of it (`gh auth login`), or pick \
         another --owner or --name, then run `shuyi repos` again"
    ),
    row!(
        GITHUB,
        "github",
        Operation,
        "SH3014",
        "A step on GitHub or in git failed",
        "fix what the message says gh or git said, then run `shuyi repos` again: it makes only \
         what isn't there"
    ),
    row!(
        REVEAL_KIT,
        "reveal-kit",
        Operation,
        "SH3015",
        "The reveal kit doesn't verify",
        "each problem names a file of the kit: copy the kit again from a copy that verifies, or \
         run `shuyi reveal prepare` for a new kit (with a new digest)"
    ),
    row!(
        BUILD_RUNNING,
        "build-running",
        Operation,
        "SH3016",
        "A cargo build is running in one of the worktrees",
        "wait for the build the message names to finish, then run `seed-target` again"
    ),
    row!(
        OTHER_VOLUME,
        "other-volume",
        Operation,
        "SH3017",
        "The two worktrees are on different volumes",
        "skip the seed: the new worktree builds from nothing, as it would have without it"
    ),
    row!(
        CRASH_REPORT,
        "crash-report",
        Operation,
        "SH3018",
        "The file isn't a crash report",
        "give the `crash-<when>.ron` file the game wrote, whole: the message says what didn't read"
    ),
    row!(
        NO_CRASH_RECORD,
        "no-crash-record",
        Operation,
        "SH3019",
        "The crash report holds no record of the game's play",
        "read the report with `shuyi crash`; to replay the next crash, give `Start` a \
         `crash_record` (and `with_record_in_release` in a release build)"
    ),
    row!(
        DEBUG_FILE,
        "debug-file",
        Operation,
        "SH3020",
        "The debug file doesn't read as a program",
        "give `--symbols` the `<package>.debug` file kept beside the report's build's package \
         (`shuyi export --release` keeps it), not the package itself"
    ),
    row!(
        STALE_BASE,
        "stale-base",
        Operation,
        "SH3021",
        "The file changed since its hash was read",
        "read the file again (an empty `patch` answers its hash), redo the edit on what it holds \
         now, and send it with the new hash as `base`"
    ),
    row!(
        PAST_THE_FEED,
        "past-the-feed",
        Operation,
        "SH3022",
        "The engine's commit is past the change feed",
        "wait for the engine's site to publish entries past the feed's newest commit: nothing \
         past it is known yet, so there is no list to give"
    ),
    row!(
        UNPLACED,
        "unplaced",
        Operation,
        "SH3023",
        "The engine's commit can't be placed against the change feed",
        "check the sha (or give all 40 digits of it) if GitHub has no such commit; otherwise \
         run it again with the network, with `GITHUB_TOKEN` set after a rate limit"
    ),
    row!(
        BLENDER_FAILED,
        "blender-failed",
        Operation,
        "SH3024",
        "The Blender script failed",
        "fix the script where its problems point, then run it again"
    ),
    row!(
        MISSING_OUTPUT,
        "missing-output",
        Operation,
        "SH3025",
        "A file the Blender script promised wasn't written",
        "write the file under the folder the script reads after `--out`, or drop its \
         `# shuyi-output:` line"
    ),
    row!(
        GLTF_OUTPUT,
        "gltf-output",
        Operation,
        "SH3026",
        "A glTF the Blender script wrote doesn't read as glTF 2.0",
        "export glTF 2.0 (a `.glb`, or a `.gltf` with its buffers), and check the file's name \
         matches what it holds"
    ),
    row!(
        NO_KEYBOARD,
        "no-keyboard",
        Operation,
        "SH3027",
        "The game takes no controller, and the target has no keyboard",
        "take the target out of shuyi.ron's `targets`, or let the game take a controller (drop \
         its `no_controller`) and give the target a table of buttons in the keymap file"
    ),
    row!(
        LANGUAGE,
        "language",
        Operation,
        "SH3028",
        "No build in that language can be made",
        "name a language the game has a pack for, or its source; `export --lang` also needs a \
         build that ships a pack (`--release` and a `packed` feature)"
    ),
];

/// The row of `code`.
pub fn entry(code: &str) -> Option<&'static Entry> {
    TABLE.iter().find(|entry| entry.code.0 == code)
}

/// The help line of `code`'s row.
pub fn help_of(code: &str) -> Option<&'static str> {
    entry(code).map(|entry| entry.help)
}

/// The exit code of an error with `code`: its class's, 1 without one.
pub fn exit_code(code: Option<&str>) -> u8 {
    code.and_then(Class::of).map_or(1, Class::exit_code)
}

/// An error of `name` (an op or a command) for people: `name:
/// error[CODE]: message`, then its `help` (multi-line help indented under
/// it) and the `shuyi explain` that prints its page.
pub fn said(name: &str, code: &str, message: &str, help: Option<&str>) -> String {
    let mut out = format!("{name}: error[{code}]: {message}\n");
    if let Some(help) = help {
        let mut lines = help.trim_end().lines();
        out.push_str("  help: ");
        out.push_str(lines.next().unwrap_or_default());
        for line in lines {
            out.push('\n');
            if !line.is_empty() {
                out.push_str("        ");
                out.push_str(line);
            }
        }
        out.push('\n');
    }
    // Writing to a `String` can't fail.
    let _ = writeln!(out, "  see: shuyi explain {code}");
    out
}

/// After a list of `problems`: one `help[CODE]: …` line per code they
/// used, in the order first used.
pub fn help_lines(problems: &[Problem]) -> String {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = String::new();
    for problem in problems {
        if let (Some(code), Some(help)) = (&problem.code, &problem.help)
            && !seen.contains(&code.as_str())
        {
            seen.push(code);
            // Writing to a `String` can't fail.
            let _ = writeln!(out, "help[{code}]: {help}");
        }
    }
    out
}

#[cfg(test)]
mod tests;
