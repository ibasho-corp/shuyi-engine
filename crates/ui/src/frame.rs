//! The frame: the [`GlyphBuffer`] console every screen draws
//! into, [`ConsoleSpec`] cells big, with its pictures and rectangles
//! ([`Item`]s, in [`Layer`]s) and its [`Backdrop`]; colors by name
//! ([`Rgb`], [`Palette`]); the text form snapshot tests read
//! ([`snapshot`]); fitting the console to a window ([`console`]), a shot
//! to a backdrop ([`cinema`]) and a picture to an area ([`portrait`]);
//! pictures a skin paints at run time ([`painted`], ADR-0078), and a sprite
//! atlas's pages among them ([`atlas`]); the debug
//! view's shapes ([`gizmo`], ADR-0085), drawn by the integer pixel rules
//! of [`shape`]; and
//! the one-bit renderer ([`onebit`]); with the `raster` feature, the
//! software painter whose picture every backend must match
//! ([`raster`]); with the `parts` feature, a part set's look painted
//! into a painted picture (`parts`); and text placed in pixels in a
//! proportional font ([`text`], drawn as a [`TextRun`] by
//! [`GlyphBuffer::add_text`]); and the screen transition looks a game
//! changes screens with, composed from the last frame ([`transition`],
//! ADR-0230), over a [`Veil`]; and the whole frame's [`shake`] and
//! [`flash`].
//!
//! The drawing helpers skins share ([`draw`]): [`GlyphBuffer::panel`] (a
//! box with a title in its border), [`GlyphBuffer::meter`] (a bar that
//! shows how full something is), [`GlyphBuffer::print_centered`] and
//! [`GlyphBuffer::print_cut`] (a line centred in a rectangle, or cut to a
//! width), next to [`GlyphBuffer::print`], [`GlyphBuffer::fill_rect`] and
//! [`GlyphBuffer::draw_box`].
//!
//! With the `grid` feature, the projection each 2D perspective marker is
//! drawn by (`perspective`: `Perspective2d`, ADR-0009 §3).
//!
//! How an item's colour meets what is under it, in integers the same on
//! every platform: the blend modes and their rules ([`blend`]).
//!
//! The game picks the console's size when it starts; nothing here knows
//! it.

pub mod atlas;
pub mod blend;
pub mod cinema;
pub mod color;
pub mod console;
pub mod draw;
pub mod flash;
pub mod gizmo;
pub mod glyph_buffer;
pub mod hit;
pub mod key_cap;
pub mod onebit;
pub mod painted;
#[cfg(feature = "parts")]
pub mod parts;
#[cfg(feature = "grid")]
pub mod perspective;
pub mod portrait;
#[cfg(any(test, feature = "raster"))]
pub mod raster;
pub mod shake;
pub mod shape;
pub mod slice;
pub mod snapshot;
pub mod text;
pub mod transition;

pub use color::{ColorSet, EngineColor, Palette, Rgb};
pub use console::{Aspect, ConsoleSpec, TextSize};
pub use gizmo::{GizmoItem, GizmoRole, GizmoShape, LabelText};
pub use glyph_buffer::{
    Backdrop, BackdropScale, Blend, BoxStyle, Cell, GlyphBuffer, GlyphStyle, Item, Layer, MaskId,
    Masking, Overlay, Paint, PxRect, Rect, SortKey, Sprite, TextRun, TextRunId, TransitionNote,
    Veil,
};
pub use hit::{Hit, WidgetKey, grid_cell, grid_item};
pub use key_cap::{KeyCapStyle, KeyCaps};
pub use painted::{Painted, PaintedId, PaintedKind, PaintedSprite, PaintedTable};

#[cfg(test)]
mod tests;
