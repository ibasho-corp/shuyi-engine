//! [`Toasts`]: messages that come, stay a while and go by themselves.

use serde::Serialize;
use shuyi_assets::lang::text_width;

use super::HudIcon;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::prelude::*;
use crate::text::Label;
use crate::widgets::contract::{PaintCtx, Size};
use crate::widgets::pen::{PanelPen, PenRole};

/// The steps a [`Toast`] stays unless [`lasting`](Toast::lasting) says
/// otherwise: three seconds at 60 a second.
pub const TOAST_LASTS: u32 = 180;

/// A message to show for a while: "Game saved".
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Toast {
    /// What it says.
    pub text: Label,
    /// An icon before it.
    pub icon: Option<HudIcon>,
    /// How many steps it stays, at least 1.
    pub lasts: u32,
}

impl Toast {
    /// A toast that says `text` for [`TOAST_LASTS`] steps.
    pub fn new(text: Label) -> Self {
        Self {
            text,
            icon: None,
            lasts: TOAST_LASTS,
        }
    }

    /// The same toast with `icon` before its text.
    #[must_use]
    pub fn with_icon(mut self, icon: HudIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The same toast staying `steps` steps.
    #[must_use]
    pub fn lasting(mut self, steps: u32) -> Self {
        self.lasts = steps;
        self
    }
}

/// A queue of [`Toast`]s, a few shown at a time: one pushed while there is
/// no room waits for the first to go, then stays its whole time.
///
/// ```
/// use shuyi_ui::text::Label;
/// use shuyi_ui::widgets::hud::{Toast, Toasts};
///
/// let ctx = shuyi_ui::toy::ctx();
/// let mut toasts = Toasts::new().with_most(1);
/// // Both at step 0: the second waits until the first has had its 60.
/// toasts.push(Toast::new(Label::Text("Saved".into())).lasting(60), 0);
/// toasts.push(Toast::new(Label::Text("New song".into())), 0);
/// let first = toasts.view(&ctx, 59);
/// assert_eq!((first.toasts[0].text.as_str(), first.waiting), ("Saved", 1));
/// assert_eq!(toasts.view(&ctx, 60).toasts[0].text, "New song");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Toasts {
    /// Each with the step it shows from, oldest first.
    queue: Vec<(Toast, u32)>,
    most: usize,
}

impl Default for Toasts {
    fn default() -> Self {
        Self {
            queue: Vec::new(),
            most: 3,
        }
    }
}

impl Toasts {
    /// An empty queue that shows three at a time.
    pub fn new() -> Self {
        Self::default()
    }

    /// The same queue showing at most `most` at a time (0 counts as 1), for
    /// those pushed from now on.
    #[must_use]
    pub fn with_most(mut self, most: usize) -> Self {
        self.most = most.max(1);
        self
    }

    /// Adds `toast` at step `now`.
    pub fn push(&mut self, toast: Toast, now: u32) {
        // It starts once fewer than `most` of those before it are left:
        // when the `most`th last of them goes.
        let mut ends: Vec<u32> = self.queue.iter().map(end).collect();
        ends.sort_unstable_by(|a, b| b.cmp(a));
        let free = ends.get(self.most - 1).copied().unwrap_or(0);
        self.queue.push((toast, now.max(free)));
    }

    /// Forgets those gone by step `now`: call it as the screen counts its
    /// steps.
    pub fn drop_finished(&mut self, now: u32) {
        self.queue.retain(|entry| end(entry) > now);
    }

    /// Whether none shows or waits, but for those gone and not yet
    /// [dropped](Self::drop_finished).
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Those shown at step `now`, in the language of `ctx`'s player.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, now: u32) -> ToastsView {
        let here = self.queue.iter().filter(|(_, from)| *from <= now);
        let toasts = here.filter(|entry| end(entry) > now);
        ToastsView {
            toasts: toasts
                .map(|(toast, _)| ToastView {
                    text: ctx.label(&toast.text),
                    icon: toast.icon,
                })
                .collect(),
            waiting: self.queue.iter().filter(|(_, from)| *from > now).count(),
        }
    }
}

/// The step a toast that shows from a step is gone at.
fn end((toast, from): &(Toast, u32)) -> u32 {
    from.saturating_add(toast.lasts.max(1))
}

/// A toast as it is shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ToastView {
    /// Its text, in the player's language.
    pub text: String,
    /// Its icon.
    pub icon: Option<HudIcon>,
}

/// What a [`Toasts`] shows at one step: a box for each, the oldest on top.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ToastsView {
    /// Those shown, oldest first.
    pub toasts: Vec<ToastView>,
    /// How many wait for room.
    pub waiting: usize,
}

impl ToastView {
    /// The cells of its box.
    fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let text = i32::try_from(text_width(&self.text, ctx.widths())).unwrap_or(i32::MAX);
        let icon = self.icon.map_or(Size { w: 0, h: 1 }, |icon| {
            let size = icon.size(ctx);
            Size {
                w: size.w + 1,
                h: size.h,
            }
        });
        Size {
            w: text.saturating_add(icon.w + 4),
            h: icon.h + 2,
        }
    }
}

impl ToastsView {
    pub(super) fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let sizes = self.toasts.iter().map(|toast| toast.cells(ctx));
        sizes.fold(Size::default(), |all, size| Size {
            w: all.w.max(size.w),
            h: all.h.saturating_add(size.h),
        })
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (ctx, rect) = (paint.ctx, paint.rect);
        let bottom = rect.y + rect.h;
        let mut y = rect.y;
        for toast in &self.toasts {
            let h = toast.cells(ctx).h;
            // One that isn't whole in the room isn't painted.
            if y + h > bottom {
                break;
            }
            let place = Rect::new(rect.x, y, rect.w, h);
            let mut pen = PanelPen::open_in(ctx, &paint.look, PanelKind::Hud, buf, place, None);
            let (w, rows) = pen.size();
            let mut x = 0;
            if let Some(icon) = toast.icon {
                let cells = pen.rect(0, 0, icon.size(ctx).w, rows);
                let color = ctx.palette.engine(EngineColor::Text);
                icon.paint(paint, pen.buffer(), cells, color);
                x = cells.w + 1;
            }
            // The pen cuts it at the box's inside, wherever it starts.
            pen.cut(x, (rows - 1) / 2, w, PenRole::Text, &toast.text);
            y += h;
        }
    }
}
