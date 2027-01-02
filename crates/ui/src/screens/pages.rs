//! A frame whose pages swap: a [`PageHost`] is one screen with a menu of
//! pages (the *nav*), a header the game paints, and a region where the
//! page chosen is shown. A side menu of a management game, an RPG's menu
//! (party, items, skills), a hub of settings.
//!
//! **A page is an ordinary [`Screen`]**, the engine's own included
//! ([`OptionsScreen`](super::options::OptionsScreen)), with its own state,
//! input and actions. It draws into a buffer the size of the region, so it
//! lays itself out as it would on a console that small, and nothing it
//! draws reaches outside. Only the page shown is updated and drawn; what
//! must go on whatever page is shown (the simulation) is the host's
//! [`every_frame`](PageHost::every_frame).
//!
//! **The focus** is on the nav first. Confirm or Right on an entry, or a
//! click on it, shows its page and enters it: the keys are the page's from
//! then on. A press in the region enters the page shown. While the nav has
//! the focus, the page is updated with no keys.
//!
//! **Back.** Cancel goes to the page when it has the focus and declares
//! Cancel ([`Screen::actions`]), and its [`Transition::Pop`] then means
//! back. Otherwise the host takes it. Back shows the page shown before,
//! with the focus on the nav; with none before, it gives the focus back to
//! the nav, and from there leaves the host. A page that declares no
//! actions counts as one that doesn't read Cancel, so it can't trap the
//! player. A click on the host's own Back mark, at the place the layout
//! gives it ([`PageLayout::with_back`]), is that Back too. Without a place
//! there is no mark, and with the focus on the nav only Cancel leaves: give
//! one to a host that a player of the pointer alone is to leave.
//!
//! ```
//! use shuyi_ui::frame::{EngineColor, GlyphBuffer, Rect};
//! use shuyi_ui::screens::pages::{PageHost, PageLayout};
//! use shuyi_ui::{Ctx, GameData, Screen};
//!
//! fn hub<G: GameData>(farm: Box<dyn Screen<G>>, shop: Box<dyn Screen<G>>) -> PageHost<G> {
//!     // The nav under a header of two rows, the page beside it.
//!     PageHost::new(
//!         |console| {
//!             let (cols, rows) = (i32::from(console.cols), i32::from(console.rows));
//!             PageLayout::new((0, 2), Rect::new(14, 2, cols - 14, rows - 2))
//!         },
//!         "hub.farm",
//!         farm,
//!     )
//!     .with_page("hub.shop", shop)
//!     .with_header(|ctx: &Ctx<G>, buf: &mut GlyphBuffer| {
//!         let color = |c| ctx.palette.engine(c);
//!         let (ink, paper) = (color(EngineColor::Text), color(EngineColor::Background));
//!         buf.print(1, 0, ctx.text("hub.title"), ink, paper);
//!     })
//! }
//! ```

use alloc::collections::VecDeque;
use core::any::{Any, TypeId};
use core::cell::RefCell;

use shuyi_assets::image::Picture;
use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::StateHash;

use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::debug::gizmo::Gizmos;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, PxRect, Rect, cells_to_px};
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::pointer::PointerInput;
use crate::input::ui_actions;
use crate::prelude::*;
use crate::screen::{FrameInput, Screen, ScreenResult, Transition};
use crate::screens::back::{BackMark, paint_mark};
use crate::widgets::list::Scroll;
use crate::widgets::menu::glyph::{self as menu_glyph, MenuFrame};
use crate::widgets::{Menu, MenuEvent, MenuItem};

/// The widget key of the nav's hit areas: far from those the engine's
/// screens use, which count from 0. A page never sees a hit of it.
pub const NAV_WIDGET: WidgetKey = WidgetKey(u16::MAX);
/// The widget key of the host's own Back mark: another than a page's
/// ([`BACK_WIDGET`](super::BACK_WIDGET)).
pub const HOST_BACK_WIDGET: WidgetKey = WidgetKey(u16::MAX - 2);

/// How many pages back the history goes: the oldest is forgotten.
/// *Tunable.*
pub const HISTORY: usize = 32;

/// Before the nav's entry of the page that has the focus, in a look that
/// marks entries ([`WidgetLook::off_mark`](crate::widgets::WidgetLook)).
const SHOWN_MARK: char = '►';

/// Where the parts of a [`PageHost`] are, in cells of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PageLayout {
    /// The column and the row of the nav's top-left corner. Its box is as
    /// wide as its widest entry in the player's language.
    pub nav: (i32, i32),
    /// The region the page is drawn in, over anything else there; the part
    /// outside the frame is left out.
    pub page: Rect,
    /// The cell (column, row) the host's Back mark starts at, ` ◄ Back `:
    /// `None`, and no mark, unless [`with_back`](Self::with_back) gives it.
    pub back: Option<(i32, i32)>,
}

impl PageLayout {
    /// The nav's box from the cell `nav` (column, row), and the pages in
    /// `page`.
    pub const fn new(nav: (i32, i32), page: Rect) -> Self {
        Self {
            nav,
            page,
            back: None,
        }
    }

    /// With the host's Back mark from the cell `back` (column, row): clear
    /// of the nav, and of the page, which is painted over it. It shows
    /// where a pointer can click it.
    #[must_use]
    pub const fn with_back(mut self, back: (i32, i32)) -> Self {
        self.back = Some(back);
        self
    }
}

/// One page: its screen, and whether it was left, and so is told when it
/// is shown again.
struct Page<G: GameData> {
    screen: Box<dyn Screen<G>>,
    left: bool,
}

/// The page's own frame, kept from one draw to the next.
#[derive(Default)]
struct Region {
    /// What the page draws into.
    buf: Option<GlyphBuffer>,
    /// Where it was last shown, in cells and in console pixels: `None`
    /// before the first draw, and with no cell of it in the frame.
    at: Option<(Rect, PxRect)>,
}

impl Region {
    /// The page's buffer, blank, for the cells `cells` of `frame`.
    fn blank(&mut self, frame: &GlyphBuffer, cells: Rect, blank: Cell) -> &mut GlyphBuffer {
        let side = |cells: i32| u16::try_from(cells).unwrap_or(0);
        let spec = ConsoleSpec {
            cols: side(cells.w),
            rows: side(cells.h),
            ..frame.spec()
        };
        let buf = (self.buf.take())
            .filter(|buf| buf.spec() == spec && buf.glyph_scale() == frame.glyph_scale())
            .unwrap_or_else(|| {
                GlyphBuffer::with_spec(spec, blank).with_glyph_scale(frame.glyph_scale())
            });
        let buf = self.buf.insert(buf);
        if buf.key_caps() != frame.key_caps() {
            buf.set_key_caps(frame.key_caps().cloned());
        }
        if buf.widths() != frame.widths() {
            buf.set_widths(frame.widths().clone());
        }
        buf.watch_lost_text(frame.watches_lost_text());
        buf.fill_rect(buf.bounds(), blank);
        buf
    }
}

/// The header's painter ([`PageHost::with_header`]).
type Header<G> = Box<dyn Fn(&Ctx<G>, &mut GlyphBuffer)>;
/// What runs every frame ([`PageHost::every_frame`]).
type EveryFrame<G> = Box<dyn FnMut(&mut Ctx<G>, &FrameInput<<G as GameData>::Action>)>;

/// A screen that shows one of its pages at a time beside a menu of them
/// ([the module](self) says how it behaves). It always has a page.
///
/// It answers the tools for the page shown: its state's hash, its debug
/// view and, for [`ScreenStack::find`](crate::ScreenStack::find), the page
/// itself. A sound a page starts with a handle is the host's, as one of
/// the stack's screens: a page stops its loop when it is
/// [`covered`](Screen::covered).
#[doc(alias = "TabContainer")]
#[doc(alias = "Router")]
pub struct PageHost<G: GameData> {
    /// Never empty.
    pages: Vec<Page<G>>,
    nav: Menu,
    layout: fn(ConsoleSpec) -> PageLayout,
    header: Option<Header<G>>,
    every_frame: Option<EveryFrame<G>>,
    /// The page shown, by its place in `pages`.
    shown: usize,
    /// The pages shown before, the last one last.
    history: VecDeque<usize>,
    /// Whether the page shown has the focus, not the nav.
    in_page: bool,
    /// The host's own Back mark.
    back_mark: BackMark,
    region: RefCell<Region>,
}

impl<G: GameData> PageHost<G> {
    /// What the host itself reacts to: its nav's actions, and Right, which
    /// enters a page.
    pub const ACTIONS: &[UiAction] = &[
        UiAction::Up,
        UiAction::Down,
        UiAction::Right,
        UiAction::Confirm,
        UiAction::Cancel,
    ];

    /// A host laid out by `layout`, asked each frame for the console it is
    /// drawn on, with its first page: `page`, called by the text of the
    /// key `label` in the nav.
    pub fn new(
        layout: fn(ConsoleSpec) -> PageLayout,
        label: &str,
        page: Box<dyn Screen<G>>,
    ) -> Self {
        Self {
            pages: vec![Page {
                screen: page,
                left: false,
            }],
            nav: Self::nav_of(vec![MenuItem::keyed(label)]),
            layout,
            header: None,
            every_frame: None,
            shown: 0,
            history: VecDeque::new(),
            in_page: false,
            back_mark: BackMark::keyed(HOST_BACK_WIDGET),
            region: RefCell::default(),
        }
    }

    /// The nav of `items`.
    fn nav_of(items: Vec<MenuItem>) -> Menu {
        Menu::new(items).keyed(NAV_WIDGET)
    }

    /// The same host with one more page, last in the nav.
    #[must_use]
    pub fn with_page(mut self, label: &str, page: Box<dyn Screen<G>>) -> Self {
        let mut items = self.nav.items().to_vec();
        items.push(MenuItem::keyed(label));
        self.nav = Self::nav_of(items);
        self.pages.push(Page {
            screen: page,
            left: false,
        });
        self
    }

    /// The same host with `picture` on the nav's entry of the page added
    /// last, left of its label ([`MenuItem::with_picture`]).
    #[must_use]
    pub fn with_page_picture(mut self, picture: Picture) -> Self {
        let mut items = self.nav.items().to_vec();
        if let Some(item) = items.pop() {
            items.push(item.with_picture(picture));
        }
        self.nav = Self::nav_of(items);
        self
    }

    /// The same host whose nav shows at most `rows` entries and scrolls to
    /// keep the focused one in view: for more pages than the frame has
    /// rows. Call it after the last [`with_page`](Self::with_page).
    #[must_use]
    pub fn with_nav_rows(mut self, rows: usize) -> Self {
        self.nav = self.nav.showing(rows, Scroll::KeepInView);
        self
    }

    /// The same host painting `header` into the whole frame, before the
    /// nav and the page: the header, and anything else around the page.
    #[must_use]
    pub fn with_header(mut self, header: impl Fn(&Ctx<G>, &mut GlyphBuffer) + 'static) -> Self {
        self.header = Some(Box::new(header));
        self
    }

    /// The same host calling `hook` first in each of its frames, whatever
    /// page is shown: where the game's simulation runs. It gets the
    /// frame's time, its fixed steps ([`FrameInput::ticks`]) and the
    /// pointer, with the hits the header recorded, but no keys: those are
    /// the nav's or the page's. It doesn't run while a screen covers the
    /// host.
    #[must_use]
    pub fn every_frame(
        mut self,
        hook: impl FnMut(&mut Ctx<G>, &FrameInput<G::Action>) + 'static,
    ) -> Self {
        self.every_frame = Some(Box::new(hook));
        self
    }

    /// The page shown, by its place in the nav, from 0.
    pub fn shown(&self) -> usize {
        self.shown
    }

    /// Whether the page shown has the focus, and so the keys; the nav has
    /// them otherwise.
    pub fn in_page(&self) -> bool {
        self.in_page
    }

    fn page(&self) -> &dyn Screen<G> {
        self.pages[self.shown].screen.as_ref()
    }

    fn page_mut(&mut self) -> &mut dyn Screen<G> {
        self.pages[self.shown].screen.as_mut()
    }

    /// Whether the page shown reads Cancel itself.
    fn page_takes_cancel(&self) -> bool {
        let is_cancel = |a: &G::Action| a.ui() == Some(UiAction::Cancel);
        (self.page().actions()).is_some_and(|actions| actions.iter().any(is_cancel))
    }

    /// Gives the focus back to the nav, on the page shown.
    fn focus_nav(&mut self) {
        self.in_page = false;
        self.nav = self.nav.clone().focused(self.shown);
    }

    /// Shows the page the nav is on and enters it. What the page answers
    /// if it was shown before.
    fn enter(&mut self, ctx: &mut Ctx<G>) -> Transition<G> {
        self.in_page = true;
        let to = self.nav.focus();
        if to == self.shown {
            return Transition::None;
        }
        self.history.push_back(self.shown);
        if self.history.len() > HISTORY {
            self.history.pop_front();
        }
        self.swap(ctx, to)
    }

    /// Shows page `to` in place of the one shown, telling both.
    fn swap(&mut self, ctx: &mut Ctx<G>, to: usize) -> Transition<G> {
        self.page_mut().covered(ctx);
        self.pages[self.shown].left = true;
        self.shown = to;
        if core::mem::take(&mut self.pages[to].left) {
            self.page_mut().uncovered(ctx, None)
        } else {
            Transition::None
        }
    }

    /// Goes back: to the page before, from the first page to the nav, and
    /// from there out of the host (`Err`).
    fn back(&mut self, ctx: &mut Ctx<G>) -> Result<Transition<G>, Transition<G>> {
        let Some(before) = self.history.pop_back() else {
            if !self.in_page {
                return Err(Transition::Pop);
            }
            self.focus_nav();
            return Ok(Transition::None);
        };
        let answer = self.swap(ctx, before);
        self.focus_nav();
        Ok(answer)
    }

    /// Does what a page's `answer` asks of the host, and gives the rest,
    /// which is for the stack.
    fn settle(&mut self, ctx: &mut Ctx<G>, answer: Transition<G>) -> Transition<G> {
        let mut next = answer;
        loop {
            next = match next {
                Transition::Pop | Transition::PopWith(_) => match self.back(ctx) {
                    Ok(answer) => answer,
                    Err(leave) => return leave,
                },
                Transition::Replace(screen) => {
                    self.pages[self.shown] = Page {
                        screen,
                        left: false,
                    };
                    return Transition::None;
                }
                other => return other,
            };
        }
    }

    /// The host's own part of a frame: its Back mark, the nav's keys and
    /// clicks, and a Cancel the page doesn't read. What going there
    /// answers, or `None` when nothing was chosen or left.
    fn steer(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Option<Transition<G>> {
        if self.back_mark.clicked(input.pointer()) {
            ctx.audio.menu(MenuSound::Cancel);
            return Some(Transition::Pop);
        }
        if self.in_page {
            let cancel = |a: &G::Action| a.ui() == Some(UiAction::Cancel);
            if input.actions.iter().any(cancel) && !self.page_takes_cancel() {
                ctx.audio.menu(MenuSound::Cancel);
                return Some(Transition::Pop);
            }
        } else {
            for &action in &input.actions {
                if action.ui() == Some(UiAction::Right) {
                    ctx.audio.menu(MenuSound::Select);
                    return Some(self.enter(ctx));
                }
                match self.nav.handle_with_sound(action, &mut ctx.audio) {
                    Some(MenuEvent::Chosen(())) => return Some(self.enter(ctx)),
                    Some(MenuEvent::Cancelled) => return Some(Transition::Pop),
                    None => {}
                }
            }
        }
        // Hover and the wheel move the nav's focus only while it has the
        // keys: the entry it is on is the page shown otherwise.
        let pointer = input.pointer().map(|&p| PointerInput {
            moved: p.moved && !self.in_page,
            wheel: if self.in_page { 0 } else { p.wheel },
            ..p
        });
        self.nav
            .point_with_sound(pointer.as_ref(), &mut ctx.audio)
            .map(|_| self.enter(ctx))
    }

    /// Where the page was last shown, in console pixels.
    fn region_px(&self) -> Option<PxRect> {
        self.region.borrow().at.map(|(_, px)| px)
    }
}

/// `pointer` as the page in the pixels `region` of the frame sees it: its
/// places from the region's corner, and only the hits inside it. `None`
/// while it is outside, unless its press began inside (a drag).
fn moved_into(pointer: &PointerInput, region: PxRect) -> Option<PointerInput> {
    let inside = |(x, y): (i32, i32)| region.contains(x, y);
    if !inside(pointer.at) && !pointer.down_at.is_some_and(inside) {
        return None;
    }
    let point = |(x, y): (i32, i32)| (x.saturating_sub(region.x), y.saturating_sub(region.y));
    let hit = |hit: Option<Hit>| {
        let hit = hit.filter(|h| h.widget != NAV_WIDGET)?;
        let (x, y) = point((hit.rect.x, hit.rect.y));
        let rect = Rect::new(x, y, hit.rect.w, hit.rect.h);
        (hit.rect.intersect(&region) == Some(hit.rect)).then_some(Hit { rect, ..hit })
    };
    // Every field is named, so a new one doesn't compile until it is moved
    // or known to need no moving.
    let PointerInput {
        at,
        moved,
        pressed,
        released,
        down_at,
        over,
        clicked,
        secondary_clicked,
        wheel,
        wheel_x,
        repeats,
        double_clicked,
        held,
    } = *pointer;
    Some(PointerInput {
        at: point(at),
        moved,
        pressed,
        released,
        down_at: down_at.map(point),
        over: hit(over),
        clicked: hit(clicked),
        secondary_clicked: hit(secondary_clicked),
        wheel,
        wheel_x,
        repeats,
        double_clicked: hit(double_clicked),
        held,
    })
}

impl<G: GameData> Screen<G> for PageHost<G> {
    fn name(&self) -> &'static str {
        "page_host"
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        if let Some(hook) = &mut self.every_frame {
            hook(ctx, &input.without_keys());
        }
        let region = self.region_px();
        let pressed_at = input.pointer().filter(|p| p.pressed).map(|p| p.at);
        if let (Some(region), Some((x, y))) = (region, pressed_at)
            && region.contains(x, y)
            && !self.in_page
        {
            self.focus_nav();
            self.in_page = true;
        }
        let was_in_page = self.in_page;
        let steered = self.steer(ctx, input);
        // The keys that moved the focus, and a pointer over what the page
        // before drew, aren't the page's.
        let (keys, pointer) = match &steered {
            Some(_) => (false, None),
            None => (
                was_in_page,
                input
                    .pointer()
                    .zip(region)
                    .and_then(|(p, region)| moved_into(p, region)),
            ),
        };
        if let Some(answer) = steered {
            let answer = self.settle(ctx, answer);
            if !matches!(answer, Transition::None) {
                return answer;
            }
        }
        let page_input = if keys {
            input.clone()
        } else {
            input.without_keys()
        };
        let mut page_input = page_input.with_pointer(pointer);
        // A test's guard holds each page to its own declaration.
        if input.is_guarded()
            && let Some(declared) = self.page().actions()
        {
            page_input = page_input.declared(self.page().name(), &declared).0;
        }
        let answer = self.page_mut().update(ctx, &page_input);
        self.settle(ctx, answer)
    }

    /// The header, the nav, the Back mark, then the page over them. While the page has
    /// the focus, the nav's bar is a disabled entry's, with a `►` on a
    /// black and white screen.
    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        let color = |c| ctx.palette.engine(c);
        let blank = Cell::new(
            ' ',
            color(EngineColor::Text),
            color(EngineColor::Background),
        );
        buf.fill_rect(buf.bounds(), blank);
        if let Some(header) = &self.header {
            header(ctx, buf);
        }
        let layout = (self.layout)(buf.spec());
        let mut nav = self.nav.view();
        for item in &mut nav.items {
            item.enabled = !(self.in_page && item.focused);
        }
        // The page shown isn't one that can't be chosen: where a look marks
        // those, it gets a mark of its own.
        let mut look = ctx.widget_look();
        look.off_mark = look.off_mark.map(|_| SHOWN_MARK);
        menu_glyph::paint_in(ctx, &nav, buf, layout.nav, &look, &MenuFrame::new());
        if let (Some(at), Some(mark)) = (layout.back, self.back_mark.view(ctx)) {
            let on = (PanelKind::Menu, color(EngineColor::Background));
            paint_mark(
                ctx,
                (&mark, HOST_BACK_WIDGET),
                buf,
                at,
                on,
                &ctx.widget_look(),
            );
        }
        let mut region = self.region.borrow_mut();
        region.at = layout.page.intersect(&buf.bounds()).and_then(|r| {
            let px = cells_to_px(buf.spec(), r.x.into(), r.y.into(), r.w.into(), r.h.into())?;
            Some((r, px))
        });
        let Some((cells, _)) = region.at else {
            return;
        };
        let page = region.blank(buf, cells, blank);
        self.page().draw(ctx, page);
        page.seal();
        buf.blit_window(page, page.bounds(), cells.x, cells.y);
        buf.show_backdrop_of(page, (cells.x, cells.y));
        buf.note_lost_of(page, (cells.x, cells.y));
    }

    fn debug_draw(&self, ctx: &Ctx<G>, out: &mut Gizmos) {
        if let Some(px) = self.region_px() {
            let mut part = out.for_part((px.w, px.h));
            self.page().debug_draw(ctx, &mut part);
            out.add_part(part, (px.x, px.y));
        }
    }

    fn debug_readout(&self, ctx: &Ctx<G>) -> Vec<String> {
        self.page().debug_readout(ctx)
    }

    /// The host's own, and every page's: `None` if one of them hasn't
    /// declared its actions.
    fn actions(&self) -> Option<Vec<G::Action>> {
        let mut all = ui_actions(Self::ACTIONS);
        for page in &self.pages {
            for action in page.screen.actions()? {
                if !all.contains(&action) {
                    all.push(action);
                }
            }
        }
        Some(all)
    }

    fn state_hash(&self) -> Option<StateHash> {
        self.page().state_hash()
    }

    /// The host's own type, and the page shown's.
    fn is_type(&self, screen: TypeId) -> bool {
        screen == TypeId::of::<Self>() || self.pages[self.shown].screen.is_type(screen)
    }

    /// The page shown, so the tools and the tests find it as if it were on
    /// the stack.
    fn as_any(&self) -> Option<&dyn Any> {
        self.page().as_any()
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        self.page_mut().as_any_mut()
    }

    fn covered(&mut self, ctx: &mut Ctx<G>) {
        self.page_mut().covered(ctx);
    }

    /// Every page's: one not shown may hold what isn't saved too.
    fn stopping(&mut self, ctx: &mut Ctx<G>) {
        for page in &mut self.pages {
            page.screen.stopping(ctx);
        }
    }

    fn uncovered(&mut self, ctx: &mut Ctx<G>, result: Option<ScreenResult>) -> Transition<G> {
        let answer = self.page_mut().uncovered(ctx, result);
        self.settle(ctx, answer)
    }
}

#[cfg(test)]
mod tests;
