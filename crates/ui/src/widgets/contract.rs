//! The one contract every widget implements ([`Widget`]): how big it is,
//! what it does with input, which directions it keeps, and how it is
//! painted, with its hit areas. A layout, a focus or a file of UI reaches
//! the engine's [`Menu`](super::Menu) and a game's own widget the same
//! way, through a `Box<dyn Widget<G>>`.
//!
//! **A widget's logic builds a plain-data view, and its painter paints
//! it.** [`Widget::paint`] is the widget's `view()` handed to the skin's
//! painter: it changes nothing. A test of what happened reads the view, and
//! only a test of a look reads cells.
//!
//! What a widget answers with a type of the game's (the value a menu's item
//! stands for) stays on its own methods: [`WidgetEvent::Chosen`] carries
//! the item's index, which a screen maps. The engine's widgets keep their
//! own `handle` too, so on a value of a known type `menu.handle(action)`
//! is the menu's, and the contract's is `Widget::handle(&mut menu, ..)`.
//!
//! The contract grows by a method with a default body, or a field of
//! [`WidgetInput`] or [`PaintCtx`]; never by a second trait.
//!
//! A game's own widget is built by name through a [`WidgetKinds`], which
//! the game hands the engine in [`GameData::widget_kinds`].
//!
//! ```
//! use shuyi_assets::keymap::{ActionSet, UiAction};
//! use shuyi_ui::frame::{EngineColor, GlyphBuffer};
//! use shuyi_ui::widgets::{Handled, PaintCtx, Size, Widget, WidgetEvent, WidgetInput};
//! use shuyi_ui::{BasicData, Ctx, GameData};
//!
//! /// A lamp that Confirm switches.
//! struct Lamp {
//!     lit: bool,
//! }
//!
//! impl<G: GameData> Widget<G> for Lamp {
//!     fn kind(&self) -> &'static str {
//!         "lamp"
//!     }
//!
//!     fn measure(&self, _: &Ctx<G>, _: Size) -> Size {
//!         Size { w: 1, h: 1 }
//!     }
//!
//!     fn handle(&mut self, _: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
//!         if input.action.and_then(ActionSet::ui) != Some(UiAction::Confirm) {
//!             return Handled::Unused;
//!         }
//!         self.lit = !self.lit;
//!         Handled::Event(WidgetEvent::Changed)
//!     }
//!
//!     fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
//!         let color = |e| paint.ctx.palette.engine(e);
//!         let glyph = if self.lit { "*" } else { "." };
//!         let (fg, bg) = (color(EngineColor::Text), color(EngineColor::Panel));
//!         buf.print(paint.rect.x, paint.rect.y, glyph, fg, bg);
//!     }
//! }
//!
//! let widgets: Vec<Box<dyn Widget<BasicData<UiAction>>>> = vec![Box::new(Lamp { lit: false })];
//! assert_eq!(widgets[0].kind(), "lamp");
//! assert!(widgets[0].keeps().is_empty());
//! ```

use core::fmt;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use shuyi_assets::keymap::{ActionSet, Chord};
use shuyi_core::Dir;

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::frame::hit::WidgetKey;
use crate::input::FrameInput;
use crate::input::pointer::PointerInput;
use crate::prelude::*;
use crate::widgets::look::WidgetLook;

/// How big a widget is, in the units of the frame it is painted in: whole
/// cells for the glyph look, console pixels for a
/// [`TextLabel`](super::TextLabel). A [layout](crate::layout) works in
/// either.
///
/// Kind 1 of ADR-0039: a plain value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Size {
    /// Its width.
    pub w: i32,
    /// Its height.
    pub h: i32,
}

/// What a widget is given to react to ([`Widget::handle`]): one action, the
/// frame's pointer, what was typed, or none of them.
///
/// Kind 3 of ADR-0039: build it with [`WidgetInput::new`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct WidgetInput<'a, A: ActionSet> {
    /// An action of this frame.
    pub action: Option<A>,
    /// The pointer this frame ([`FrameInput::pointer`]). A widget takes it
    /// before the action.
    pub pointer: Option<&'a PointerInput>,
    /// The characters typed this frame ([`FrameInput::text`]), for a box
    /// the player types in.
    pub text: &'a [char],
    /// The key chords pressed this frame ([`FrameInput::pressed_chords`]),
    /// for a text box's own fixed keys. No other widget reads them: a
    /// widget reacts to actions, never to keys.
    pub chords: &'a [Chord],
}

impl<'a, A: ActionSet> WidgetInput<'a, A> {
    /// The input of one `action`, `pointer`, or both; nothing typed.
    pub const fn new(action: Option<A>, pointer: Option<&'a PointerInput>) -> Self {
        Self {
            action,
            pointer,
            text: &[],
            chords: &[],
        }
    }

    /// The same input with the characters `text` typed and the key
    /// `chords` pressed.
    #[must_use]
    pub const fn with_typed(mut self, text: &'a [char], chords: &'a [Chord]) -> Self {
        self.text = text;
        self.chords = chords;
        self
    }
}

/// What a widget did with an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Handled {
    /// It did something with it, or kept it from the screen: a focus moved,
    /// a choice was refused.
    Used,
    /// It has no use for it: the input is the screen's. A direction it
    /// gives away moves the focus to another widget.
    Unused,
    /// Something its screen acts on.
    Event(WidgetEvent),
}

/// What a widget tells its screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WidgetEvent {
    /// Its item of this index was chosen: a menu's row, a question's
    /// answer.
    Chosen(u32),
    /// The player backed out of it.
    Cancelled,
    /// Its value changed, and it goes on: a letter was typed.
    Changed,
    /// The player finished with it, and its value is the one to keep.
    Done,
}

impl Handled {
    /// What it tells the screen, if anything.
    pub const fn event(self) -> Option<WidgetEvent> {
        match self {
            Self::Event(event) => Some(event),
            Self::Used | Self::Unused => None,
        }
    }

    /// Whether the widget's turn is over: every event but
    /// [`WidgetEvent::Changed`] ends it.
    pub const fn ends(self) -> bool {
        !matches!(
            self,
            Self::Used | Self::Unused | Self::Event(WidgetEvent::Changed)
        )
    }

    /// This answer, then `next`'s for the input that follows: `next` runs
    /// unless this one [ends](Self::ends) the widget's turn, and the one of
    /// the two that says more stands (an event, then `Used`), the later of
    /// two events. A widget's `handle` joins its pointer's answer and its
    /// action's with it.
    #[must_use]
    pub fn then(self, next: impl FnOnce() -> Self) -> Self {
        if self.ends() {
            return self;
        }
        match (self, next()) {
            (first, Self::Unused) | (first @ Self::Event(_), Self::Used) => first,
            (_, second) => second,
        }
    }

    /// `Used` if `used`, else `Unused`.
    pub(crate) const fn used_if(used: bool) -> Self {
        if used { Self::Used } else { Self::Unused }
    }
}

/// What a widget is painted with ([`Widget::paint`]).
///
/// Kind 3 of ADR-0039: build it with [`PaintCtx::new`]. What a painter
/// needs beside it is a field here, never a parameter.
#[non_exhaustive]
pub struct PaintCtx<'a, G: GameData> {
    /// The game's context: its palette, its text, its look.
    pub ctx: &'a Ctx<G>,
    /// Where the widget is painted, in the units it measures in: cells, or
    /// console pixels for a [`TextLabel`](super::TextLabel).
    pub rect: Rect,
    /// The lines and the colour roles the engine's widgets are painted in.
    pub look: WidgetLook,
    /// Whether the widget has its screen's focus: true unless a screen that
    /// moves the focus between widgets ([`crate::focus`]) says otherwise.
    pub focused: bool,
}

impl<'a, G: GameData> PaintCtx<'a, G> {
    /// Painting in `rect`, in the look of the screen the game runs on
    /// ([`Ctx::widget_look`]).
    pub const fn new(ctx: &'a Ctx<G>, rect: Rect) -> Self {
        let look = ctx.widget_look();
        Self {
            ctx,
            rect,
            look,
            focused: true,
        }
    }

    /// Painting in `look` instead.
    #[must_use]
    pub const fn with_look(self, look: WidgetLook) -> Self {
        Self { look, ..self }
    }

    /// Painting a widget with the focus, or without.
    #[must_use]
    pub const fn with_focused(self, focused: bool) -> Self {
        Self { focused, ..self }
    }
}

/// One widget: a menu, a question, a game's own ring of seeds. The
/// module's docs say what it is for and show a small one.
///
/// It is object-safe: a screen may hold a `Vec<Box<dyn Widget<G>>>`.
pub trait Widget<G: GameData> {
    /// What kind of widget it is, in `snake_case` and always the same
    /// (`"menu"`), for errors, tests and tools: never player text.
    fn kind(&self) -> &'static str;

    /// The key its hit areas are recorded under, which tells it from the
    /// screen's other widgets. 0 by default.
    fn key(&self) -> WidgetKey {
        WidgetKey::default()
    }

    /// The smallest size it needs in `ctx`'s language, never more than
    /// `room` unless it can't fit there at all. A widget of a fixed size
    /// ignores `room`; one that wraps or scrolls fits itself to it.
    fn measure(&self, ctx: &Ctx<G>, room: Size) -> Size;

    /// Reacts to `input`, the pointer before the action, playing its sounds
    /// on [`Ctx::audio`].
    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled;

    /// Reacts to a whole frame's `input`: first the pointer and what was
    /// typed, in one [`handle`](Self::handle), then each action in turn.
    /// It stops at an event that ends the widget's turn
    /// ([`Handled::ends`]), so a choice is never followed by a stray one of
    /// the same frame, and goes on after a [`WidgetEvent::Changed`], so no
    /// letter of a slow frame is lost. Call it once a frame while the
    /// widget has the focus.
    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Handled {
        let first = WidgetInput::new(None, input.pointer())
            .with_typed(input.text(), input.pressed_chords());
        let mut handled = self.handle(ctx, &first);
        for &action in &input.actions {
            handled = handled.then(|| self.handle(ctx, &WidgetInput::new(Some(action), None)));
        }
        handled
    }

    /// The directions it uses itself and never gives away: its `handle`
    /// never answers one of them with [`Handled::Unused`], and a
    /// [`Focus`](crate::focus::Focus) never moves by one. None by default.
    fn keeps(&self) -> &'static [Dir] {
        &[]
    }

    /// Paints what it shows now inside `paint.rect`, and records its hit
    /// areas there under its [`key`](Self::key)
    /// ([`GlyphBuffer::hit_cells`]).
    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer);
}

/// The arguments a widget is built from, as a file wrote them. A
/// [`BuildWidget`] starts by reading them into a type of the game's
/// ([`read`](Self::read)); a file's own type holds one as a field.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(transparent)]
#[non_exhaustive]
pub struct WidgetArgs(ron::Value);

impl WidgetArgs {
    /// The arguments `text` writes in RON.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// The arguments as a `T`. The error says what is wrong, for the
    /// file's author.
    pub fn read<T: DeserializeOwned>(&self) -> Result<T, String> {
        self.0.clone().into_rust().map_err(|e| e.to_string())
    }
}

/// Builds a game's own widget from its arguments, or says why it can't.
pub type BuildWidget<G> = fn(&WidgetArgs) -> Result<Box<dyn Widget<G>>, String>;

/// Why a [`WidgetKinds`] refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum WidgetKindError {
    /// The kind has a builder already.
    #[error("the widget kind \"{0}\" is registered twice")]
    Twice(&'static str),
    /// No builder is registered for the kind.
    #[error("there is no widget kind \"{kind}\" (the game's are: {known})")]
    Unknown {
        /// The kind asked for.
        kind: String,
        /// The kinds there are, in name order.
        known: String,
    },
    /// The kind's builder refuses the arguments.
    #[error("the widget \"{kind}\": {message}")]
    Args {
        /// The kind.
        kind: String,
        /// What its builder says.
        message: String,
    },
}

/// A game's own widgets by kind, each with what builds it from the
/// arguments a file gives. The game keeps one and hands it over in
/// [`GameData::widget_kinds`].
///
/// ```
/// # use shuyi_assets::keymap::UiAction;
/// # use shuyi_ui::BasicData;
/// use shuyi_ui::widgets::{Menu, MenuItem, WidgetArgs, WidgetKinds};
///
/// let mut kinds = WidgetKinds::<BasicData<UiAction>>::new();
/// kinds.register("crop_list", |args| {
///     let crops: Vec<String> = args.read()?;
///     let items = crops.into_iter().map(MenuItem::new).collect();
///     Ok(Box::new(Menu::new(items)))
/// })?;
/// assert_eq!(kinds.kinds().collect::<Vec<_>>(), ["crop_list"]);
/// let one = kinds.build("crop_list", &WidgetArgs::from_ron(r#"["turnip"]"#)?)?;
/// assert_eq!(one.kind(), "menu");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[non_exhaustive]
pub struct WidgetKinds<G: GameData> {
    kinds: BTreeMap<&'static str, BuildWidget<G>>,
}

impl<G: GameData> WidgetKinds<G> {
    /// No kinds yet.
    pub const fn new() -> Self {
        Self {
            kinds: BTreeMap::new(),
        }
    }

    /// Adds `kind`, built by `build`. A kind named twice is an error, and
    /// the first stays.
    pub fn register(
        &mut self,
        kind: &'static str,
        build: BuildWidget<G>,
    ) -> Result<(), WidgetKindError> {
        if self.kinds.contains_key(kind) {
            return Err(WidgetKindError::Twice(kind));
        }
        self.kinds.insert(kind, build);
        Ok(())
    }

    /// A new widget of `kind` from `args`.
    pub fn build(
        &self,
        kind: &str,
        args: &WidgetArgs,
    ) -> Result<Box<dyn Widget<G>>, WidgetKindError> {
        let Some(build) = self.kinds.get(kind) else {
            return Err(WidgetKindError::Unknown {
                kind: kind.to_owned(),
                known: self.kinds().collect::<Vec<_>>().join(", "),
            });
        };
        build(args).map_err(|message| WidgetKindError::Args {
            kind: kind.to_owned(),
            message,
        })
    }

    /// The kinds there are, in name order.
    pub fn kinds(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.kinds.keys().copied()
    }
}

impl<G: GameData> Default for WidgetKinds<G> {
    fn default() -> Self {
        Self::new()
    }
}

/// Its kinds' names: a builder has nothing to show.
impl<G: GameData> fmt::Debug for WidgetKinds<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.kinds()).finish()
    }
}

#[cfg(test)]
mod tests;
