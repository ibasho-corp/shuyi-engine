//! The stage: the rules ([`Stage`]) played with the engine's grid kit.
//! Confirm on your piece picks it up and shows where it can walk; moving
//! the cursor steers its path; Confirm on a tile of its reach sends the
//! command and shows the walk. Then the foe's mind ([`Chase`]) gives the
//! foe's command, and its step is shown. Cancel puts your piece down, or
//! asks whether to leave on a screen of its own ([`Leave`]), which pops
//! with the answer. The stage starts with its scene ([`Talk`]) over it,
//! and ends on the [`End`] screen.
//!
//! What it shows is a [`MapScene`] that the skin of the player's settings
//! paints, and a [`StageView`] of the lines round it. When the foe trips,
//! a word floats up from its tile ([`FloatingTexts`]), timed by the frames
//! the screen is given.
//!
//! The pointer plays it too, beside the keys (ADR-0134): the cursor
//! follows it over the map, steering the path as the cursor's keys do,
//! and a click on a tile (a press and a release on the same tile, as the
//! skin lays them out: [`GridSkin::tile_at`]) does what Confirm does
//! there. It never sends a command a key wouldn't: only Confirm's
//! [`Command::Move`] reaches the rules, so a stage played with the pointer
//! gives the same record as one played with keys. While a walk is shown
//! it does nothing, as the keys do.
//!
//! Its play is a [`StageRecord`], which the tools' `replay` reads, and
//! which a crash report holds ([`crash_record`]).

use core::any::Any;

use crate::prelude::*;

use serde::{Deserialize, Serialize};
use shuyi::core::prelude::Made;
#[cfg(feature = "std")]
use shuyi::prelude::Game;

use shuyi::core::prelude::{Bot, Dir, Pos, Reach, Sides, TurnRules};
use shuyi::prelude::audio::MenuSound;
use shuyi::prelude::grid::{
    Camera, Cursor, CursorStyle, CursorView, GRID, GridSkin, MapScene, layout_gizmos, steer, walk,
};
use shuyi::prelude::text::{Label, StyledText};
use shuyi::prelude::{
    ConsoleSpec, FrameInput, GlyphBuffer, Rect, Screen, ScreenResult, Transition,
};
use shuyi::ui::debug::gizmo::Gizmos;
use shuyi::ui::floating::{self, Floating, FloatingAt, FloatingTexts};
use shuyi::ui::frame::PxRect;
use shuyi::ui::input::PointerInput;

use shuyi::prelude::{ActionSet, UiAction};

use super::{End, HelloCtx, Leave, Talk};
use crate::map::{self, GLYPHS, Letters, MOVE, Piece, Terrain, Tiles};
use crate::rules::{Chase, Command, Event, MOVES, Side, Stage};
use crate::settings::MapLook;
use crate::skin::{self, StageView};
use crate::{Action, Hello};

/// The cells the map is shown in on `console`: all but the top and bottom
/// rows.
pub fn area(console: ConsoleSpec) -> Rect {
    Rect::new(0, 1, i32::from(console.cols), i32::from(console.rows) - 2)
}

/// The frames the foe's trip word lasts.
pub const TRIP_FRAMES: u32 = 60;

/// The console pixels the foe's trip word rises.
pub const TRIP_RISE: u16 = 16;

/// A record of a stage: its seed and the commands sent to its rules, and
/// what made it. The game's record format for `replay`; `playtest` keeps
/// one of each try, and a crash report holds the open stage's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageRecord {
    /// The stage's seed.
    pub seed: u64,
    /// The commands, in order.
    pub commands: Vec<Command>,
    /// What made it ([`crate::made`]); a record without one still reads.
    #[serde(default)]
    pub made: Option<Made>,
}

/// The game's record of its play for a crash report: the open stage's
/// [`StageRecord`] as RON, or `None` when no stage is open or its seed
/// isn't known.
#[cfg(feature = "std")]
pub fn crash_record(game: &Game<Hello>) -> Option<String> {
    ron::to_string(&game.screen::<StageScreen>()?.record()?).ok()
}

/// A piece on its way along its path.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    /// Whose piece.
    pub side: Side,
    /// Its path, the tile it left first.
    pub path: Vec<Pos>,
    /// Seconds since it set off.
    pub t: f32,
}

/// The stage screen.
#[derive(Debug)]
pub struct StageScreen {
    /// The rules' state.
    pub stage: Stage,
    /// The seed [`new`](Self::new) drew; `None` for a stage that came from
    /// elsewhere ([`of`](Self::of)).
    pub seed: Option<u64>,
    /// Every command the rules took, in order.
    pub commands: Vec<Command>,
    /// The command the rules are applying, until they return: so a record
    /// made in a panic of theirs ends with it.
    pub pending: Option<Command>,
    /// Every event of the rules, in order.
    pub events: Vec<Event>,
    /// The cursor.
    pub cursor: Cursor,
    /// Your piece's reach and path, while it is picked up.
    pub selected: Option<(Reach, Vec<Pos>)>,
    /// A piece being shown walking, if one is.
    pub walk: Option<Walk>,
    /// Whether the foe tripped on its last move.
    pub tripped: bool,
    /// The words floating over the map.
    pub floating: FloatingTexts,
    /// The frames the screen has been given: what times
    /// [`floating`](Self::floating).
    pub frame: u32,
    /// Whether it is asking whether to leave: the [`Leave`] question is
    /// over it.
    pub leaving: bool,
    /// Whether the scene before the stage has been opened.
    briefed: bool,
}

impl StageScreen {
    /// A new stage, its luck from the game's next seed.
    ///
    /// # Panics
    ///
    /// If the game's map makes no stage, which loading it rules out.
    pub fn new(ctx: &mut HelloCtx) -> Self {
        let seed = ctx.game.next_seed();
        let stage = Stage::new(&ctx.game.stage_map, seed).unwrap_or_else(|e| panic!("{e}"));
        Self {
            seed: Some(seed),
            ..Self::of(stage)
        }
    }

    /// The screen of `stage`, already briefed: no scene opens.
    pub fn of(stage: Stage) -> Self {
        Self {
            cursor: Cursor::new(stage.hero()),
            stage,
            seed: None,
            commands: Vec::new(),
            pending: None,
            events: Vec::new(),
            selected: None,
            walk: None,
            tripped: false,
            floating: FloatingTexts::new(),
            frame: 0,
            leaving: false,
            briefed: false,
        }
    }

    /// The same screen with its scene seen already.
    #[must_use]
    pub fn briefed(mut self) -> Self {
        self.briefed = true;
        self
    }

    /// What the map shows, in a view of `view` tiles.
    pub fn scene(&self, view: (i32, i32)) -> MapScene<Piece> {
        let map = self.stage.map();
        let camera = Camera::centered_on(self.stage.hero(), map.width(), map.height(), view);
        let mut scene = MapScene::new(camera.origin, view);
        scene.set_terrain(|pos| map.get(pos).copied());
        if let Some((reach, path)) = &self.selected {
            scene.tint(reach.tiles().iter(), MOVE);
            scene.path.clone_from(path);
        }
        for (side, pos) in [
            (Side::Hero, self.stage.hero()),
            (Side::Foe, self.stage.foe()),
        ] {
            let pos = match &self.walk {
                Some(w) if w.side == side => {
                    let at = walk::steps(w.path.len(), w.t * map::WALK.normal);
                    w.path.get(at).copied().unwrap_or(pos)
                }
                _ => pos,
            };
            scene.push_unit(Piece { side, pos });
        }
        if self.walk.is_none() && !self.leaving {
            scene.cursor = Some(CursorView::new(
                self.cursor.pos,
                self.cursor.brightness(),
                CursorStyle::Corners,
            ));
        }
        scene
    }

    /// What the lines round the map show.
    pub fn view(&self, ctx: &HelloCtx) -> StageView {
        let help = if self.selected.is_some() {
            "stage.help.picked"
        } else {
            "stage.help"
        };
        let message = if self.tripped {
            "stage.tripped"
        } else {
            "stage.your_move"
        };
        StageView {
            turn: ctx.text_with("stage.turn", &[("turn", &self.stage.turn())]),
            message: ctx.text(message).to_owned(),
            help: if self.walk.is_some() {
                StyledText::new()
            } else {
                ctx.text_styled(help, &[])
            },
        }
    }

    /// Its play so far: the seed, the commands taken and the one pending,
    /// stamped with what made it. `None` without a seed.
    #[cfg(feature = "std")]
    pub fn record(&self) -> Option<StageRecord> {
        Some(StageRecord {
            seed: self.seed?,
            commands: self.commands.iter().chain(&self.pending).copied().collect(),
            made: Some(crate::made()),
        })
    }

    /// Sends `command` to the rules and keeps it, if they take it.
    fn send(&mut self, command: Command) -> Option<Vec<Event>> {
        self.pending = Some(command);
        let applied = self.stage.apply(&command);
        self.pending = None;
        let events = applied.ok()?;
        self.commands.push(command);
        self.events.extend_from_slice(&events);
        Some(events)
    }

    /// Moves the cursor `dir`, steering the path while your piece is
    /// picked up.
    fn step(&mut self, ctx: &mut HelloCtx, dir: Dir) {
        let map = self.stage.map();
        if !self.cursor.step(dir, map.width(), map.height()) {
            return;
        }
        self.cursor_moved(ctx);
    }

    /// The cursor moved (by a key or the pointer): it ticks, and steers
    /// the path while your piece is picked up.
    fn cursor_moved(&mut self, ctx: &mut HelloCtx) {
        ctx.audio.cursor_tick();
        let to = self.cursor.pos;
        if let Some((reach, path)) = &mut self.selected {
            let most = usize::try_from(MOVES).unwrap_or(usize::MAX) + 1;
            let legal = |path: &[Pos]| {
                path.windows(2).all(|w| Pos::manhattan(w[0], w[1]) == 1)
                    && path.iter().all(|&p| reach.contains(p))
                    && path.len() <= most
            };
            *path = steer(path, to, |to| reach.path_to(to), legal);
        }
    }

    /// The map's tile under the console pixel `px`, as the skin of the
    /// player's look lays the stage out; `None` off the map.
    pub fn tile_at(&self, ctx: &HelloCtx, px: (i32, i32)) -> Option<Pos> {
        let tile = Self::with_skin(ctx, |skin, _| {
            let area = area(ctx.console);
            skin.tile_at(&self.scene(skin.view_tiles(area)), area, px)
        })?;
        self.stage.map().get(tile).is_some().then_some(tile)
    }

    /// The console pixels of `tile`, as the skin of the player's look lays
    /// the stage out; `None` if it isn't shown.
    pub fn tile_px(&self, ctx: &HelloCtx, tile: Pos) -> Option<PxRect> {
        Self::with_skin(ctx, |skin, _| {
            let area = area(ctx.console);
            skin.tile_px(&self.scene(skin.view_tiles(area)), area, tile)
        })
    }

    /// This frame's pointer: on a frame it moved over a tile of the map,
    /// the cursor goes there; a release whose press began on the same
    /// tile moves the cursor there and does what Confirm does.
    fn point(&mut self, ctx: &mut HelloCtx, pointer: Option<&PointerInput>) {
        let Some(pointer) = pointer else {
            return;
        };
        let over = self.tile_at(ctx, pointer.at);
        if pointer.moved
            && let Some(tile) = over
        {
            self.jump(ctx, tile);
        }
        if !pointer.released {
            return;
        }
        let from = pointer.down_at.and_then(|px| self.tile_at(ctx, px));
        if let Some(tile) = over.filter(|&tile| from == Some(tile)) {
            self.jump(ctx, tile);
            self.confirm(ctx);
        }
    }

    /// Moves the cursor to `tile`, if it isn't there.
    fn jump(&mut self, ctx: &mut HelloCtx, tile: Pos) {
        if self.cursor.pos != tile {
            self.cursor.jump(tile);
            self.cursor_moved(ctx);
        }
    }

    /// Confirm: picks your piece up, or sends it walking to the cursor.
    fn confirm(&mut self, ctx: &mut HelloCtx) {
        let at = self.cursor.pos;
        match self.selected.take() {
            None if at == self.stage.hero() => {
                ctx.audio.menu(MenuSound::Select);
                self.selected = Some((self.stage.reach(), vec![at]));
            }
            None => ctx.audio.menu(MenuSound::Denied),
            Some((_, path)) if path.last() == Some(&at) => {
                if self.send(Command::Move(at)).is_some() {
                    ctx.audio.menu(MenuSound::Select);
                    self.tripped = false;
                    self.walk = Some(Walk {
                        side: Side::Hero,
                        path,
                        t: 0.0,
                    });
                }
            }
            Some(kept) => {
                ctx.audio.menu(MenuSound::Denied);
                self.selected = Some(kept);
            }
        }
    }

    /// The foe's move: its mind's command, and its step shown.
    fn foe_moves(&mut self, ctx: &HelloCtx) {
        let command = Chase.choose(&self.stage);
        for event in self.send(command).unwrap_or_default() {
            match event {
                Event::Stepped { from, to } => {
                    self.walk = Some(Walk {
                        side: Side::Foe,
                        path: vec![from, to],
                        t: 0.0,
                    });
                }
                Event::Tripped => {
                    self.tripped = true;
                    self.float_trip(ctx);
                }
                _ => {}
            }
        }
    }

    /// Floats a word up from the top of the foe's tile, where the skin of
    /// the player's look shows it.
    fn float_trip(&mut self, ctx: &HelloCtx) {
        let Some(tile) = self.tile_px(ctx, self.stage.foe()) else {
            return;
        };
        let at = FloatingAt::Point {
            x: tile.x + tile.w / 2,
            y: tile.y,
        };
        let word = Label::key("stage.oops");
        let floating = Floating::new(word, at, self.frame)
            .lasting(TRIP_FRAMES)
            .rising(TRIP_RISE);
        self.floating.push(floating);
    }

    /// A walk has been shown: the end shows if the stage is over, else
    /// the foe moves if it is its move (after yours).
    fn walked(&mut self, ctx: &HelloCtx) -> Transition<Hello> {
        if let Some(outcome) = self.stage.outcome() {
            return Transition::Replace(Box::new(End::new(outcome)));
        }
        if self.stage.side_to_move() == Side::Foe {
            self.foe_moves(ctx);
            if self.walk.is_none() {
                return self.walked(ctx);
            }
        }
        Transition::None
    }

    /// The skin of the player's look, with the painter of its pieces, at
    /// work on `paint`.
    fn with_skin<R>(
        ctx: &HelloCtx,
        paint: impl FnOnce(&dyn GridSkin<Piece>, &dyn shuyi::prelude::grid::UnitPainter<Piece>) -> R,
    ) -> R {
        match ctx.settings().game.look {
            MapLook::Glyphs => paint(
                &GLYPHS,
                &Letters {
                    palette: &ctx.palette,
                },
            ),
            MapLook::Tiles => paint(
                &ctx.game.sprite_skin(),
                &Tiles {
                    image: ctx.game.tiles(),
                },
            ),
        }
    }

    /// The tiles the player's skin fits in [`area`].
    pub fn view_tiles(ctx: &HelloCtx) -> (i32, i32) {
        Self::with_skin(ctx, |skin, _| skin.view_tiles(area(ctx.console)))
    }
}

impl Screen<Hello> for StageScreen {
    fn name(&self) -> &'static str {
        "stage"
    }

    /// The cursor, Confirm to pick and walk, Cancel to let go or to leave.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(Action::ALL.to_vec())
    }

    fn update(&mut self, ctx: &mut HelloCtx, input: &FrameInput<Action>) -> Transition<Hello> {
        if !self.briefed {
            self.briefed = true;
            return Transition::Push(Box::new(Talk::new(ctx, "intro")));
        }
        self.frame = self.frame.saturating_add(1);
        self.floating.drop_finished(self.frame);
        let dt = input.dt();
        self.cursor.tick(dt);
        if let Some(w) = &mut self.walk {
            w.t += dt;
            let shown = walk::steps(w.path.len(), w.t * map::WALK.normal);
            if shown + 1 < w.path.len() {
                return Transition::None;
            }
            self.walk = None;
            return self.walked(ctx);
        }
        self.point(ctx, input.pointer());
        for &action in &input.actions {
            if self.walk.is_some() {
                // The pointer sent your piece walking.
                break;
            }
            match action.ui() {
                Some(UiAction::Up) => self.step(ctx, Dir::Up),
                Some(UiAction::Down) => self.step(ctx, Dir::Down),
                Some(UiAction::Left) => self.step(ctx, Dir::Left),
                Some(UiAction::Right) => self.step(ctx, Dir::Right),
                Some(UiAction::Confirm) => self.confirm(ctx),
                Some(UiAction::Cancel) if self.selected.is_some() => {
                    ctx.audio.menu(MenuSound::Cancel);
                    self.selected = None;
                }
                Some(UiAction::Cancel) => {
                    self.leaving = true;
                    return Transition::Push(Box::new(Leave));
                }
                // Debug, and any action added later: nothing here.
                _ => {}
            }
            if self.walk.is_some() {
                break;
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &HelloCtx, buf: &mut GlyphBuffer) {
        let looks = shuyi::prelude::grid::Looks::new(&ctx.palette, &Terrain, &ctx.game.lights);
        Self::with_skin(ctx, |skin, painter| {
            let area = area(ctx.console);
            let scene = self.scene(skin.view_tiles(area));
            skin::paint_stage(&ctx.palette, &self.view(ctx), buf);
            skin.paint(&looks, &scene, area, painter, buf);
        });
        floating::paint(&ctx.palette, &self.floating.view(ctx, self.frame), buf);
    }

    /// The grid kit's `grid` channel: the map's layout as the skin
    /// painted it.
    fn debug_draw(&self, ctx: &HelloCtx, out: &mut Gizmos) {
        if !out.channel_on(GRID) {
            return;
        }
        Self::with_skin(ctx, |skin, _| {
            let area = area(ctx.console);
            let scene = self.scene(skin.view_tiles(area));
            layout_gizmos(&scene, &skin.grid(&scene, area), out);
        });
    }

    /// Back from the scene, or from the question: on a yes, it leaves too.
    fn uncovered(&mut self, _: &mut HelloCtx, result: Option<ScreenResult>) -> Transition<Hello> {
        self.leaving = false;
        if result.and_then(ScreenResult::take::<bool>) == Some(true) {
            Transition::Pop
        } else {
            Transition::None
        }
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }
}
