//! Screens and the screen stack: the shape every screen of a game has.
//!
//! A [`Screen`] reads the frame's actions ([`FrameInput`]) in
//! [`update`](Screen::update) and answers with a [`Transition`]; it paints
//! itself into a [`GlyphBuffer`] in [`draw`](Screen::draw). The
//! [`ScreenStack`] routes input to the top screen only and draws from the
//! top-most opaque screen up, so overlays (menus, dialogs) show the screen
//! below them. Screens are generic over the game's part of the context
//! ([`GameData`]), which also gives their actions.
//!
//! A screen can ask something on a screen of its own and get the answer
//! back: it pushes the question, which pops with a value
//! ([`Transition::pop_with`]), and the stack hands that value to the
//! screen below in [`uncovered`](Screen::uncovered). A screen also hears
//! when one is pushed over it ([`covered`](Screen::covered)) and when that
//! one goes, with or without a value. Every screen hears when the game may
//! stop for good, to save what it holds ([`stopping`](Screen::stopping)).
//!
//! A screen declares the actions it reacts to ([`actions`](Screen::actions),
//! ADR-0008 §3), so `shuyi check --target` can tell whether its required
//! ones fit a target's buttons. To keep the declarations honest, a stack
//! with its [guard](ScreenStack::guard_actions) on (the test Harness's)
//! hands a screen only the actions it declares, and logs the others
//! ([`ScreenStack::undeclared`]).
//!
//! A sound started with a handle ([`AudioQueue::start_sound`]) belongs to
//! the screen that started it: when that screen leaves the stack through
//! [`ScreenStack::apply_in`], the stack stops it, so a loop can't outlive
//! its screen. A sound started from outside any screen belongs to the top
//! one.
//!
//! [`AudioQueue::start_sound`]: crate::audio::AudioQueue::start_sound

use crate::prelude::*;
use core::any::{Any, TypeId};
use core::fmt;

use shuyi_core::{Away, StateHash};

use crate::ctx::{Ctx, GameData};
use crate::debug::gizmo::Gizmos;
use crate::frame::glyph_buffer::GlyphBuffer;

pub use crate::input::frame::FrameInput;

/// A scene, or a room: one screen of a game, a title, a map, a menu
/// overlay, …
///
/// # Example
///
/// A title that shows a line of the game's text and quits on cancel:
/// [`update`](Self::update) reads the frame's actions and answers with a
/// [`Transition`], and [`draw`](Self::draw) paints with the context's text
/// and colours.
///
/// ```
/// use shuyi_assets::bundle::{Bundle, Layer};
/// use shuyi_assets::keymap::UiAction;
/// use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
/// use shuyi_ui::frame::{ConsoleSpec, EngineColor};
/// use shuyi_ui::{BasicData, Ctx, FrameInput, Screen, Transition};
///
/// type Data = BasicData<UiAction>;
///
/// struct Title;
///
/// impl Screen<Data> for Title {
///     fn name(&self) -> &'static str {
///         "title"
///     }
///
///     fn actions(&self) -> Option<Vec<UiAction>> {
///         Some(vec![UiAction::Cancel])
///     }
///
///     fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
///         if input.actions.contains(&UiAction::Cancel) {
///             Transition::Quit
///         } else {
///             Transition::None
///         }
///     }
///
///     fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
///         let ink = ctx.palette.engine(EngineColor::Text);
///         let paper = ctx.palette.engine(EngineColor::Panel);
///         buf.print(1, 1, ctx.text("title.subtitle"), ink, paper);
///     }
/// }
///
/// # const EN: &[u8] = include_bytes!("basic/template_en.ron");
/// # const ATLAS_PNG: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");
/// # const ATLAS_RON: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
/// # const KEYMAP: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/keymap.ron");
/// # const PALETTE: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/palette.ron");
/// // The game's files, by path: its English, font, keys and palette.
/// static TABLE: &[(&str, &[u8])] = &[
///     ("en.ron", EN),
///     ("font/atlas.png", ATLAS_PNG),
///     ("font/atlas.ron", ATLAS_RON),
///     ("keymap.ron", KEYMAP),
///     ("palette.ron", PALETTE),
/// ];
/// let files = Bundle::new(vec![Layer::table("files", TABLE)]);
/// let data = Data::load(files, ConsoleSpec::text(48, 24), |_| Ok(())).unwrap();
/// let mut ctx = Ctx::new(data).unwrap();
///
/// let mut title = Title;
/// let nothing = FrameInput::new(vec![], 1.0 / 60.0, vec![]);
/// assert!(matches!(title.update(&mut ctx, &nothing), Transition::None));
/// let cancel = FrameInput::new(vec![UiAction::Cancel], 1.0 / 60.0, vec![]);
/// assert!(matches!(title.update(&mut ctx, &cancel), Transition::Quit));
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a screen of `{G}`: it doesn't implement `Screen`",
    label = "write `impl Screen<{G}> for {Self}`",
    note = "a screen writes `name`, `update` and `draw`, and goes on the stack boxed: `Box::new(Title)`",
    note = "the book's chapter: https://shuyi.dev/learn/book/games-and-screens/"
)]
#[doc(alias = "Scene")]
#[doc(alias = "Room")]
pub trait Screen<G: GameData> {
    /// A stable, unique `snake_case` name, for tests and debugging.
    fn name(&self) -> &'static str;

    /// The frame's process, or update: handles one frame, `input` holding
    /// this frame's actions (often none) and elapsed time. Called only while
    /// this screen is on top.
    #[doc(alias = "process")]
    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G>;

    /// Paints the screen. An opaque screen must cover the whole buffer.
    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer);

    /// Hands in what the debug view shows of this screen (ADR-0085): its
    /// gizmos, each in its channel, in console pixels, built from `self`
    /// and `ctx` alone, so looking changes nothing. A channel's helper
    /// (the grid kit's `grid::debug::layout_gizmos`)
    /// does the work. Called after [`draw`](Self::draw) on every screen
    /// drawn, bottom up, only while debug tools are on
    /// ([`Ctx::debug_tools`]). Does nothing unless the screen has
    /// something to show.
    fn debug_draw(&self, ctx: &Ctx<G>, out: &mut Gizmos) {
        let _ = (ctx, out);
    }

    /// A few lines of text about this screen's own state, for the debug
    /// view's readout (the `readout` channel, ADR-0153): `turn 3, side 1,
    /// cursor 4,7` for a grid game, `on ground, vx 1.5` for a platformer.
    /// Asked of the top screen only, while that channel is on, from
    /// `self` and `ctx` alone, so looking changes nothing; each line is
    /// drawn as a label in the top-left corner, ASCII only (debug tools
    /// are English only). None by default.
    fn debug_readout(&self, ctx: &Ctx<G>) -> Vec<String> {
        let _ = ctx;
        Vec::new()
    }

    /// Whether the screen below shows through (drawn first, then this one).
    fn is_overlay(&self) -> bool {
        false
    }

    /// The actions this screen reacts to, in any order (ADR-0008 §3):
    /// every one it reads from its input, through [`ActionSet::ui`] or
    /// not. `None`, the default, has not declared them, and counts as
    /// every action of the game: `shuyi check --target` warns about it.
    /// An overlay declares its own, and is checked on its own.
    ///
    /// [`ui_actions`](crate::input::ui_actions) gives a game's actions for
    /// the [`UiAction`](crate::input::UiAction)s an engine screen or
    /// widget reacts to.
    ///
    /// [`ActionSet::ui`]: crate::input::ActionSet::ui
    fn actions(&self) -> Option<Vec<G::Action>> {
        None
    }

    /// The hash of the game's state this screen holds, which goes in each
    /// frame's hash in a session record ([`Game::state_hash`]), most simply
    /// `shuyi_core::state_hash(&self.rules).ok()`: so a playback that plays
    /// differently is found at the frame the state moved. `None` unless the
    /// screen opts in.
    ///
    /// [`Game::state_hash`]: crate::Game::state_hash
    fn state_hash(&self) -> Option<StateHash> {
        None
    }

    /// Whether this screen is of the type `screen` is the id of: how the
    /// engine finds a screen a game names by its type (the pause menu a
    /// lost focus opens). Nothing is written for it, except by a screen
    /// that holds another and shows it as its own, which answers for both:
    ///
    /// ```
    /// # use core::any::TypeId;
    /// # use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
    /// # use shuyi_ui::{Ctx, FrameInput, GameData, Screen, Transition};
    /// struct Holder<G: GameData> {
    ///     held: Box<dyn Screen<G>>,
    /// }
    ///
    /// impl<G: GameData> Screen<G> for Holder<G> {
    ///     fn is_type(&self, screen: TypeId) -> bool {
    ///         screen == TypeId::of::<Self>() || self.held.is_type(screen)
    ///     }
    /// #   fn name(&self) -> &'static str { self.held.name() }
    /// #   fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
    /// #       self.held.update(ctx, input)
    /// #   }
    /// #   fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) { self.held.draw(ctx, buf); }
    /// }
    /// ```
    fn is_type(&self, screen: TypeId) -> bool
    where
        Self: 'static,
    {
        screen == TypeId::of::<Self>()
    }

    /// This screen as [`Any`], for tests that look inside a screen on the
    /// stack ([`ScreenStack::find`]). `None` unless the screen opts in.
    fn as_any(&self) -> Option<&dyn Any> {
        None
    }

    /// [`as_any`](Self::as_any), mutable ([`ScreenStack::find_mut`]).
    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        None
    }

    /// Called when a screen is pushed on top of this one
    /// ([`Transition::Push`]): it is no longer updated until it is
    /// [`uncovered`](Self::uncovered). Not called when the screen above
    /// swaps itself for another ([`Transition::Replace`]). Does nothing
    /// unless the screen needs it.
    fn covered(&mut self, _ctx: &mut Ctx<G>) {}

    /// Called when the screen above pops and this one is on top again:
    /// `result` is what it popped with ([`Transition::PopWith`]), `None`
    /// after a plain [`Transition::Pop`]. The transition returned is
    /// applied at once, as if from [`update`](Self::update), so a screen
    /// can act on the answer in the same frame: push the next screen, or
    /// pop with an answer of its own. By default, nothing happens.
    ///
    /// ```
    /// # use shuyi_ui::screen::ScreenResult;
    /// // A question screen answers yes…
    /// let result = Some(ScreenResult::new(true));
    /// // …and the screen below reads it as the type the two agree on.
    /// let yes = result.and_then(ScreenResult::take::<bool>) == Some(true);
    /// assert!(yes);
    /// ```
    fn uncovered(&mut self, ctx: &mut Ctx<G>, result: Option<ScreenResult>) -> Transition<G> {
        let _ = (ctx, result);
        Transition::None
    }

    /// Save now: the game may not run again. Called on every screen of the
    /// stack, top first, covered ones too, once for each cause: the system
    /// suspends the game (a phone locked, a web tab hidden or left), the
    /// player closes the window, the battery runs low, or the game quits
    /// itself ([`Transition::Quit`], or the last screen popped).
    ///
    /// The game may go on after it, so it only saves: it ends nothing, and
    /// is called again at the next cause. Write to [`Ctx::storage`] before
    /// it returns, and log a write that fails: nothing can be shown or
    /// asked any more. A screen that holds others hands it on to each.
    /// Does nothing unless the screen has something to save.
    #[doc(alias = "on_quit")]
    #[doc(alias = "on_suspend")]
    #[doc(alias = "autosave")]
    fn stopping(&mut self, _ctx: &mut Ctx<G>) {}
}

/// A value a screen pops with ([`Transition::PopWith`]) for the screen
/// below, which reads it back as its type in [`Screen::uncovered`]. Any
/// `'static` type will do; the two screens agree on which.
pub struct ScreenResult {
    value: Box<dyn Any>,
    type_name: &'static str,
}

impl ScreenResult {
    /// `value`, to hand to the screen below.
    pub fn new<T: Any>(value: T) -> Self {
        Self {
            value: Box::new(value),
            type_name: core::any::type_name::<T>(),
        }
    }

    /// Whether the value is a `T`.
    pub fn is<T: Any>(&self) -> bool {
        self.value.is::<T>()
    }

    /// The value, if it is a `T`.
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.value.downcast_ref()
    }

    /// The value, if it is a `T`; dropped if it isn't.
    pub fn take<T: Any>(self) -> Option<T> {
        self.downcast().ok()
    }

    /// The value, if it is a `T`.
    ///
    /// # Errors
    ///
    /// The result itself, unchanged, when its value is not a `T`.
    pub fn downcast<T: Any>(self) -> Result<T, Self> {
        let type_name = self.type_name;
        self.value
            .downcast()
            .map(|value| *value)
            .map_err(|value| Self { value, type_name })
    }
}

// check-text: not player text (debug output)
impl fmt::Debug for ScreenResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ScreenResult({})", self.type_name)
    }
}

/// A change of scene: what a screen asks the stack to do after an update.
#[doc(alias = "change_scene")]
#[doc(alias = "load_scene")]
#[doc(alias = "NextState")]
#[doc(alias = "room_goto")]
#[non_exhaustive]
pub enum Transition<G: GameData> {
    /// Stay on this screen.
    None,
    /// Put a new screen on top of this one.
    Push(Box<dyn Screen<G>>),
    /// Remove this screen, returning to the one below (or quitting if it was
    /// the last).
    Pop,
    /// [`Pop`](Self::Pop), handing a value to the screen below
    /// ([`Screen::uncovered`]). [`Transition::pop_with`] makes one.
    PopWith(ScreenResult),
    /// Swap this screen for another.
    Replace(Box<dyn Screen<G>>),
    /// Quit the game.
    Quit,
}

impl<G: GameData> Transition<G> {
    /// A signal to the screen below: [`Transition::PopWith`] `value`.
    #[doc(alias = "signal")]
    #[doc(alias = "emit_signal")]
    pub fn pop_with<T: Any>(value: T) -> Self {
        Self::PopWith(ScreenResult::new(value))
    }
}

// check-text: not player text (debug output)
impl<G: GameData> fmt::Debug for Transition<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => f.write_str("None"),
            Self::Push(s) => write!(f, "Push({})", s.name()),
            Self::Pop => f.write_str("Pop"),
            Self::PopWith(result) => write!(f, "PopWith({})", result.type_name),
            Self::Replace(s) => write!(f, "Replace({})", s.name()),
            Self::Quit => f.write_str("Quit"),
        }
    }
}

/// One screen of the stack.
struct Layer<G: GameData> {
    screen: Box<dyn Screen<G>>,
    /// The time missed that was told while the screen was covered, for its
    /// first update on top again ([`FrameInput::away`]).
    away: Option<Away>,
}

impl<G: GameData> From<Box<dyn Screen<G>>> for Layer<G> {
    fn from(screen: Box<dyn Screen<G>>) -> Self {
        Self { screen, away: None }
    }
}

/// The stack of open screens. Only the top screen is updated; drawing starts
/// at the top-most opaque screen and goes up through the overlays above it.
pub struct ScreenStack<G: GameData> {
    screens: Vec<Layer<G>>,
    /// Whether a screen gets only the actions it declares
    /// ([`guard_actions`](Self::guard_actions)).
    guard: bool,
    /// The actions held back from a screen that doesn't declare them,
    /// oldest first, with the screen's name.
    undeclared: Vec<(&'static str, G::Action)>,
}

impl<G: GameData> Default for ScreenStack<G> {
    fn default() -> Self {
        Self {
            screens: Vec::new(),
            guard: false,
            undeclared: Vec::new(),
        }
    }
}

impl<G: GameData> ScreenStack<G> {
    /// A stack holding just `root`.
    pub fn new(root: Box<dyn Screen<G>>) -> Self {
        Self {
            screens: vec![root.into()],
            ..Self::default()
        }
    }

    /// Turns the guard on or off: while it is on, a screen that declares
    /// its actions ([`Screen::actions`]) is handed only those
    /// ([`FrameInput::declared`]), and the others are logged
    /// ([`undeclared`](Self::undeclared)). So a test of a screen that reacts
    /// to an action it didn't declare fails. The test Harness turns it on;
    /// a game never needs to.
    pub fn guard_actions(&mut self, on: bool) {
        self.guard = on;
    }

    /// Every action held back from a screen that doesn't declare it while
    /// the [guard](Self::guard_actions) was on, oldest first, with the
    /// screen's name. A player pressing a key the screen has no use for
    /// lands here too: it says why a screen didn't react, not that it is
    /// wrong.
    pub fn undeclared(&self) -> &[(&'static str, G::Action)] {
        &self.undeclared
    }

    /// Whether no screen is open (the game should quit).
    pub fn is_empty(&self) -> bool {
        self.screens.is_empty()
    }

    /// Names of the open screens, bottom first.
    pub fn names(&self) -> Vec<&'static str> {
        self.screens.iter().map(|s| s.screen.name()).collect()
    }

    /// Name of the top screen.
    pub fn top_name(&self) -> Option<&'static str> {
        self.screens.last().map(|s| s.screen.name())
    }

    /// Whether the top screen is of the type `screen` is the id of
    /// ([`Screen::is_type`]).
    pub fn top_is(&self, screen: TypeId) -> bool {
        self.screens
            .last()
            .is_some_and(|s| s.screen.is_type(screen))
    }

    /// The actions the top screen declares it reacts to
    /// ([`Screen::actions`]), if it declares them.
    pub fn top_actions(&self) -> Option<Vec<G::Action>> {
        self.screens.last().and_then(|s| s.screen.actions())
    }

    /// Puts `screen` on top, to build a stack: the screen below is not
    /// told ([`Screen::covered`]); [`apply_in`](Self::apply_in) with
    /// [`Transition::Push`] tells it.
    pub fn push(&mut self, screen: Box<dyn Screen<G>>) {
        self.screens.push(screen.into());
    }

    /// The top-most screen of type `T` (one that opts in with
    /// [`Screen::as_any`]).
    pub fn find<T: Any>(&self) -> Option<&T> {
        self.screens
            .iter()
            .rev()
            .find_map(|s| s.screen.as_any()?.downcast_ref())
    }

    /// The top-most screen's [`Screen::state_hash`] that has one.
    pub fn state_hash(&self) -> Option<StateHash> {
        self.screens
            .iter()
            .rev()
            .find_map(|s| s.screen.state_hash())
    }

    /// The top-most screen of type `T`, mutable ([`Screen::as_any_mut`]).
    pub fn find_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.screens
            .iter_mut()
            .rev()
            .find_map(|s| s.screen.as_any_mut()?.downcast_mut())
    }

    /// Updates the top screen and applies its transition
    /// ([`apply_in`](Self::apply_in)). Returns `true` if the game should
    /// quit ([`Transition::Quit`], or the last screen popped). Does nothing
    /// and returns `true` on an empty stack. The time missed in `input`
    /// ([`FrameInput::away`]) is kept for each covered screen too, until its
    /// first update on top again.
    pub fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> bool {
        self.own_top(ctx);
        let Some((top, covered)) = self.screens.split_last_mut() else {
            return true;
        };
        let missed = input.away();
        for below in covered {
            below.away = both(below.away, missed);
        }
        // Copied only for a screen that was covered while time was missed.
        let with_kept =
            (top.away.take()).map(|kept| input.clone().with_away(both(Some(kept), missed)));
        let input = with_kept.as_ref().unwrap_or(input);
        let top = &mut top.screen;
        let declared = self.guard.then(|| top.actions()).flatten();
        let transition = match declared {
            Some(declared) => {
                let name = top.name();
                let (input, missed) = input.declared(name, &declared);
                self.undeclared
                    .extend(missed.into_iter().map(|a| (name, a)));
                top.update(ctx, &input)
            }
            None => top.update(ctx, input),
        };
        self.apply_in(ctx, transition)
    }

    /// Applies a transition as if the top screen had returned it, telling
    /// the screens it covers and uncovers: a push calls the old top's
    /// [`Screen::covered`]; a pop calls the new top's
    /// [`Screen::uncovered`] with what the screen popped with, then applies
    /// the transition that returns, and so on. A replace tells nobody.
    /// A screen that leaves (a pop or a replace) takes its sounds with it
    /// ([`AudioQueue::start_sound`]). [`Transition::Quit`], and a pop of the
    /// last screen before it leaves, call [`stopping`](Self::stopping).
    /// Returns `true` if the game should quit.
    ///
    /// [`AudioQueue::start_sound`]: crate::audio::AudioQueue::start_sound
    pub fn apply_in(&mut self, ctx: &mut Ctx<G>, transition: Transition<G>) -> bool {
        let mut next = transition;
        let quit = loop {
            let result = match next {
                Transition::Pop => None,
                Transition::PopWith(result) => Some(result),
                Transition::Push(screen) => {
                    self.own_top(ctx);
                    if let Some(top) = self.screens.last_mut() {
                        top.screen.covered(ctx);
                    }
                    self.screens.push(screen.into());
                    break false;
                }
                replace @ Transition::Replace(_) => {
                    self.release_top(ctx);
                    break self.apply(replace);
                }
                Transition::Quit => {
                    self.stopping(ctx);
                    break true;
                }
                Transition::None => break self.is_empty(),
            };
            if self.screens.len() == 1 {
                self.stopping(ctx);
            }
            self.release_top(ctx);
            self.screens.pop();
            self.own_top(ctx);
            let Some(top) = self.screens.last_mut() else {
                break true;
            };
            next = top.screen.uncovered(ctx, result);
        };
        self.own_top(ctx);
        quit
    }

    /// Tells every screen to save, top first ([`Screen::stopping`]).
    pub fn stopping(&mut self, ctx: &mut Ctx<G>) {
        for (depth, layer) in self.screens.iter_mut().enumerate().rev() {
            ctx.audio.set_owner(depth);
            layer.screen.stopping(ctx);
        }
        self.own_top(ctx);
    }

    /// Makes the top screen the owner of the sounds started from now on.
    pub(crate) fn own_top(&self, ctx: &mut Ctx<G>) {
        ctx.audio.set_owner(self.screens.len().saturating_sub(1));
    }

    /// Takes every screen off, top first, each with its sounds
    /// ([`Ctx::restart`]): no screen is told it is covered or uncovered.
    pub(crate) fn clear_in(&mut self, ctx: &mut Ctx<G>) {
        while !self.screens.is_empty() {
            self.release_top(ctx);
            self.screens.pop();
        }
        self.own_top(ctx);
    }

    /// Stops the top screen's sounds: it is leaving.
    fn release_top(&self, ctx: &mut Ctx<G>) {
        if let Some(depth) = self.screens.len().checked_sub(1) {
            ctx.audio.release(depth);
        }
    }

    /// Applies a transition as if the top screen had returned it, to the
    /// stack alone: no screen is told it is covered or uncovered, and a
    /// value popped with is dropped ([`apply_in`](Self::apply_in) tells
    /// them). Returns `true` if the game should quit.
    pub fn apply(&mut self, transition: Transition<G>) -> bool {
        match transition {
            Transition::None => {}
            Transition::Push(screen) => self.screens.push(screen.into()),
            Transition::Pop | Transition::PopWith(_) => {
                self.screens.pop();
            }
            Transition::Replace(screen) => {
                self.screens.pop();
                self.screens.push(screen.into());
            }
            Transition::Quit => return true,
        }
        self.screens.is_empty()
    }

    /// Draws the top-most opaque screen and every overlay above it, bottom
    /// up. If every screen is an overlay, all are drawn. The frame's hit
    /// areas ([`GlyphBuffer::hits`]) are cleared before the top screen
    /// draws, so only the screen that gets the input has them: a click
    /// outside an overlay never reaches the screen below it.
    pub fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        let drawn = self.drawn();
        for (i, layer) in drawn.iter().enumerate() {
            if i + 1 == drawn.len() {
                buf.clear_hits();
            }
            layer.screen.draw(ctx, buf);
        }
    }

    /// Asks every screen [`draw`](Self::draw) draws for its debug view's
    /// gizmos ([`Screen::debug_draw`]), bottom up, so an overlay's come
    /// after those of the screen under it.
    pub fn debug_draw(&self, ctx: &Ctx<G>, out: &mut Gizmos) {
        for layer in self.drawn() {
            layer.screen.debug_draw(ctx, out);
        }
    }

    /// The top screen's readout ([`Screen::debug_readout`]); none on an
    /// empty stack.
    pub fn debug_readout(&self, ctx: &Ctx<G>) -> Vec<String> {
        self.screens
            .last()
            .map_or_else(Vec::new, |top| top.screen.debug_readout(ctx))
    }

    /// The screens drawn: the top-most opaque one and every overlay above
    /// it (all of them if every one is an overlay).
    fn drawn(&self) -> &[Layer<G>] {
        let base = self
            .screens
            .iter()
            .rposition(|s| !s.screen.is_overlay())
            .unwrap_or(0);
        &self.screens[base..]
    }
}

/// The times missed `kept` and `new` as one, where there are both.
fn both(kept: Option<Away>, new: Option<Away>) -> Option<Away> {
    match (kept, new) {
        (Some(kept), Some(new)) => Some(kept.and(new)),
        (kept, new) => kept.or(new),
    }
}

#[cfg(test)]
mod tests;
