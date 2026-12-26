//! A small game the probe module's author didn't write: it reads its own
//! part, a `.probe` file, with the module's format, installs the module
//! with `Game::with_module`, and shows the module's state on its one
//! screen. Its test drives it with the Harness; it has no window.

use shuyi::assets::Formats;
use shuyi::assets::keymap::{Chord, Key};
use shuyi::prelude::*;
use shuyi::ui::ScreenHook;
use shuyi::ui::debug::DebugMenuScreen;
use shuyi_probe::{Probe, ProbeDef, ProbeState};

/// What a player can ask for: the six moves, and the developer's Debug,
/// which `UiAction` leaves out (a game with a debug key writes its own
/// set).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Act {
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
    /// Choose.
    Confirm,
    /// Go back, or leave the game.
    Cancel,
    /// Open the debug menu, with debug tools on.
    Debug,
}

/// Plain `Escape` cancels in every keymap.
const FIXED_KEYS: [(Chord, Act); 1] = [(Chord::plain(Key::Escape), Act::Cancel)];

impl ActionSet for Act {
    type Group = ();

    const ALL: &[Self] = &[
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Confirm,
        Self::Cancel,
        Self::Debug,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Confirm => "Confirm",
            Self::Cancel => "Cancel",
            Self::Debug => "Debug",
        }
    }

    fn is_repeatable(self) -> bool {
        matches!(self, Self::Up | Self::Down | Self::Left | Self::Right)
    }

    fn is_required(self) -> bool {
        self != Self::Debug
    }

    fn is_rebindable(self) -> bool {
        self != Self::Debug
    }

    fn group(self) {}

    fn ui(self) -> Option<UiAction> {
        Some(match self {
            Self::Up => UiAction::Up,
            Self::Down => UiAction::Down,
            Self::Left => UiAction::Left,
            Self::Right => UiAction::Right,
            Self::Confirm => UiAction::Confirm,
            Self::Cancel => UiAction::Cancel,
            Self::Debug => UiAction::Debug,
        })
    }

    fn fixed_keys() -> &'static [(Chord, Self)] {
        &FIXED_KEYS
    }
}

/// The game's data: the engine's, with the probe file as its own part.
pub type Data = BasicData<Act, ProbeDef>;

/// The game's files, embedded.
static FILES: Embedded = shuyi::files!("files");

/// The file its own part is read from.
pub const GREETING: &str = "greeting.probe";

/// Its own part: [`GREETING`], read with the module's format and the
/// import settings beside it, which are checked first.
fn own(bundle: &Bundle) -> Result<ProbeDef, Vec<ContentError>> {
    let mut formats = Formats::new();
    shuyi_probe::formats(&mut formats)
        .map_err(|e| vec![ContentError::new(GREETING, e.to_string())])?;
    let errors = formats.check_import_settings(bundle);
    if !errors.is_empty() {
        return Err(errors);
    }
    formats.load(bundle, GREETING)
}

/// The game's one screen: the module's greeting and count, read from the
/// context each frame.
#[derive(Debug, Default)]
pub struct Greeter {
    /// What it read of the module's state on its last update, if the
    /// module was installed.
    pub seen: Option<ProbeState>,
}

impl Screen<Data> for Greeter {
    fn name(&self) -> &'static str {
        "greeter"
    }

    fn actions(&self) -> Option<Vec<Act>> {
        Some(vec![Act::Cancel])
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Act>) -> Transition<Data> {
        self.seen = ctx.module_state::<ProbeState>().cloned();
        if input.actions.contains(&Act::Cancel) {
            Transition::Quit
        } else {
            Transition::None
        }
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let ink = ctx.palette.engine(EngineColor::Text);
        let paper = ctx.palette.engine(EngineColor::Panel);
        buf.print(1, 1, ctx.text("title.subtitle"), ink, paper);
        if let Some(seen) = &self.seen {
            buf.print(1, 3, &seen.frames.to_string(), ink, paper);
        }
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
}

/// The game as the engine's short path describes it.
pub fn basic() -> BasicGame<Act, ProbeDef> {
    let app = AppInfo::new("Probe", "dev.shuyi.probe", "0.0.0");
    BasicGame::with_own(app, Layer::dir("files", FILES), own, |_| {
        Box::new(Greeter::default())
    })
}

/// The game, at its screen, with the probe module installed, its Debug
/// action opening the debug menu.
///
/// # Panics
///
/// If its files don't load, or the module can't be installed.
pub fn game() -> Game<Data> {
    let mut ctx = basic()
        .ctx()
        .unwrap_or_else(|errors| panic!("the game's files:\n{errors}"));
    let def = ctx.game.own.clone();
    let first = Box::new(Greeter::default());
    let mut hooks = GameHooks::default();
    hooks.debug = Some(ScreenHook::new(DebugMenuScreen::<Data>::NAME, |ctx| {
        Box::new(DebugMenuScreen::new(ctx, Vec::new()))
    }));
    hooks.debug_screens = &[DebugMenuScreen::<Data>::NAME];
    ctx.debug_tools = true;
    Game::new(ctx, first, hooks)
        .with_module(Probe::new(def))
        .unwrap_or_else(|e| panic!("the probe module: {e}"))
}
