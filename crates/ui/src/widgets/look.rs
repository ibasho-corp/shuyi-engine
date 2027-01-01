//! What the engine's painters of widgets and screens draw with: a
//! [`WidgetLook`] names the lines of their boxes and the palette's colour
//! for each part. The same painter draws a colour screen in
//! [`WidgetLook::GLYPH`] and a black and white one in
//! [`WidgetLook::ONE_BIT`]; [`Ctx::widget_look`] says which the screen the
//! game runs on takes.

use crate::ctx::{Ctx, GameData, named_look};
use crate::frame::color::{EngineColor, Palette};
use crate::frame::draw::{PanelFrame, PanelKind, PanelLook};
use crate::frame::glyph_buffer::BoxStyle;
use crate::widgets::list::Scroll;
use crate::widgets::menu::SuffixKind;

/// The lines and the colour roles a widget is painted in. It holds roles,
/// never colours: the palette gives the colours, and on a one-bit screen
/// the game's pattern map draws each role black, white or in a pattern.
///
/// Kind 3 of ADR-0039: start from [`GLYPH`](Self::GLYPH) or
/// [`ONE_BIT`](Self::ONE_BIT) and assign what differs.
///
/// ```
/// use shuyi_ui::frame::{BoxStyle, EngineColor};
/// use shuyi_ui::widgets::WidgetLook;
/// let mut look = WidgetLook::GLYPH;
/// look.style = BoxStyle::Double;
/// look.bar = EngineColor::Accent;
/// let panel = look.panel(&shuyi_ui::toy::ctx().palette);
/// assert_eq!(panel.style, BoxStyle::Double);
/// ```
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct WidgetLook {
    /// The lines of a menu's box and of a screen's panel.
    pub style: BoxStyle,
    /// The colour of those lines.
    pub border: EngineColor,
    /// The lines of a box over the screen, such as a question's.
    pub over_style: BoxStyle,
    /// The colour of those lines.
    pub over_border: EngineColor,
    /// A picture frame in place of the lines ([`framed`](Self::framed)).
    pub frame: Option<PanelFrame>,
    /// Whether a box wears the frames the game names
    /// ([`GameData::nine_slice`]); if not, it keeps its lines.
    pub named_frames: bool,
    /// Titles, messages, and the value the focus is on.
    pub highlight: EngineColor,
    /// Help lines, and what stands beside a label.
    pub hint: EngineColor,
    /// Why an item can't be chosen.
    pub warning: EngineColor,
    /// The label of what can't be chosen.
    pub off: EngineColor,
    /// A mark in the empty cell before that label, for a screen where its
    /// colour alone may not show; `None` for none.
    pub off_mark: Option<char>,
    /// The bar of the focused row, its text in the box's background.
    pub bar: EngineColor,
    /// The bar of a focused row that can't be chosen.
    pub bar_off: EngineColor,
    /// The rule over a menu's note.
    pub rule: EngineColor,
    /// How a list longer than its box follows the focus.
    pub scroll: Scroll,
    /// Whether a panel of the game's own shows the colors of its palette
    /// ([`PenRole::Game`](crate::widgets::PenRole::Game)); if not, what they
    /// color is in the text's.
    pub game_colors: bool,
}

impl WidgetLook {
    /// The look on a screen with colours.
    pub const GLYPH: Self = Self {
        style: BoxStyle::Single,
        border: EngineColor::Border,
        over_style: BoxStyle::Double,
        over_border: EngineColor::Focus,
        frame: None,
        named_frames: true,
        highlight: EngineColor::Highlight,
        hint: EngineColor::TextDim,
        warning: EngineColor::Warning,
        off: EngineColor::TextDim,
        off_mark: None,
        bar: EngineColor::Focus,
        bar_off: EngineColor::Border,
        rule: EngineColor::Border,
        scroll: Scroll::KeepInView,
        game_colors: true,
    };

    /// The look on a black and white screen: every box in double lines and
    /// never in a frame the game names, all text in the text's role, and a
    /// long list with its focus in the middle. What can't be chosen has a
    /// `×` before it, as a pattern map draws text in plain black and white:
    /// its role, [`TextDim`](EngineColor::TextDim), is the text's there
    /// unless the map says otherwise.
    pub const ONE_BIT: Self = Self {
        style: BoxStyle::Double,
        over_border: EngineColor::Border,
        named_frames: false,
        highlight: EngineColor::Text,
        hint: EngineColor::Text,
        warning: EngineColor::Text,
        off_mark: Some('×'),
        bar_off: EngineColor::Focus,
        scroll: Scroll::Centered,
        game_colors: false,
        ..Self::GLYPH
    };

    /// This look with its boxes drawn in `frame`.
    #[must_use]
    pub const fn framed(self, frame: PanelFrame) -> Self {
        Self {
            frame: Some(frame),
            ..self
        }
    }

    /// The look of a menu's box or a screen's panel, in `palette`.
    pub fn panel(&self, palette: &Palette) -> PanelLook {
        self.box_in(palette, self.style, self.border)
    }

    /// The look of a box over the screen, such as a question's, in
    /// `palette`.
    pub fn over(&self, palette: &Palette) -> PanelLook {
        self.box_in(palette, self.over_style, self.over_border)
    }

    fn box_in(&self, palette: &Palette, style: BoxStyle, border: EngineColor) -> PanelLook {
        let c = |e| palette.engine(e);
        PanelLook::new(style, c(EngineColor::Text), c(EngineColor::Panel))
            .with_border(c(border))
            .with_title(c(self.highlight))
            .with_frame(self.frame)
    }

    /// `look`, a box of `kind` made from this one, as the game gives it
    /// back ([`Ctx::panel_look`]), without the frame the game names if this
    /// look [takes none](Self::named_frames).
    pub(crate) fn asked<G: GameData>(
        &self,
        ctx: &Ctx<G>,
        kind: PanelKind,
        look: PanelLook,
    ) -> PanelLook {
        let given = ctx.panel_look(kind, look);
        let named = look.frame.is_none() && given.frame == named_look(&ctx.game, look).frame;
        if named && !self.named_frames {
            given.with_frame(None)
        } else {
            given
        }
    }

    /// The role of the text of `kind` after a menu item's label.
    pub(crate) const fn suffix(&self, kind: SuffixKind) -> EngineColor {
        match kind {
            SuffixKind::Warning => self.warning,
            SuffixKind::Aside => self.hint,
        }
    }
}

#[cfg(test)]
mod tests;
