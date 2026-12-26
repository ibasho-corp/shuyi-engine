//! The board: a level on the screen. What it shows is a [`MapScene`] the
//! engine's glyph skin paints, and a [`BoardView`] of the lines round it.

use std::any::Any;

use shuyi::core::History;
use shuyi::core::Pos;
use shuyi::core::{Dir, TurnRules};
use shuyi::prelude::*;
use shuyi::ui::frame::Palette;
use shuyi::ui::grid::{
    Camera, GlyphSkin, Grid, GridSkin, Looks, MapColors, MapScene, MapUnit, TerrainGlyphs,
    TerrainLooks, UnitPainter, WalkSpeeds, glyph,
};
use shuyi::ui::screens::levels::LevelWon;

use crate::Data;
use crate::action::Action;
use crate::level::TERRAIN_NAMES;
use crate::rules::{Command, Event, Puzzle};

// ANCHOR: sounds
/// The cue a push plays, in `files/audio.ron`.
// check-text: not player text, a sound's id
pub const PUSH: &str = "push";
/// The cue the move that wins plays.
// check-text: not player text, a sound's id
pub const WIN: &str = "win";
// ANCHOR_END: sounds

// ANCHOR: skin
/// The cells a level is shown in: all but the top and bottom rows.
pub const AREA: Rect = Rect::new(0, 1, 48, 22);

/// The terrains as the skin sees them: their names, and each one's two
/// glyphs and colors, by terrain id: floor, wall, target.
pub const TERRAINS: TerrainLooks = TerrainLooks::new(
    TERRAIN_NAMES,
    &[
        TerrainGlyphs::new([' ', ' '], "floor_fg", "floor_bg"),
        TerrainGlyphs::new(['▓', '▓'], "wall_fg", "wall_bg"),
        TerrainGlyphs::new(['<', '>'], "target_fg", "floor_bg"),
    ],
);

/// The glyph skin: two cells a tile.
// check-text: not player text, the palette's names
pub const GLYPHS: GlyphSkin = GlyphSkin::new(
    MapColors::new("path", "cursor", "threat"),
    WalkSpeeds::of(8.0),
    0,
);

/// Which piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// The player.
    Player,
    /// The box with this number.
    Box(usize),
}

/// A piece on the map, as the scene holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// Which piece.
    pub who: Who,
    /// The tile it is on.
    pub pos: Pos,
    /// Whether it is a box on a target.
    pub home: bool,
}

impl MapUnit for Piece {
    type Id = Who;

    fn id(&self) -> Who {
        self.who
    }

    fn pos(&self) -> Pos {
        self.pos
    }

    fn text(&self) -> String {
        let letter = if self.who == Who::Player { '@' } else { '#' };
        format!("{letter} ({},{})", self.pos.x, self.pos.y)
    }
}

/// The pieces under the glyph skin: the player's letter over its tile, and
/// a box over both of its tile's cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pieces<'a> {
    /// The palette the colors are named in.
    pub palette: &'a Palette,
}

impl UnitPainter<Piece> for Pieces<'_> {
    fn paint(&self, scene: &MapScene<Piece>, grid: &Grid, buf: &mut GlyphBuffer) {
        for piece in &scene.units {
            let (glyphs, color) = match (piece.who, piece.home) {
                (Who::Player, _) => (['@', ' '], "player"),
                (Who::Box(_), false) => (['[', ']'], "box"),
                (Who::Box(_), true) => (['[', ']'], "box_home"),
            };
            let fg = self
                .palette
                .lookup(color)
                .unwrap_or_else(|| self.palette.engine(EngineColor::Text));
            let Some((x, y)) = glyph::cell_of(grid, piece.pos) else {
                continue;
            };
            for (x, glyph) in (x..).zip(glyphs) {
                if glyph != ' '
                    && let Some(&cell) = buf.get(x, y)
                {
                    buf.set(x, y, Cell { glyph, fg, ..cell });
                }
            }
        }
    }
}
// ANCHOR_END: skin

/// What the lines round the map show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardView {
    /// The level's name.
    pub name: String,
    /// The moves made on this level.
    pub moves: String,
    /// The help line.
    pub help: String,
}

// ANCHOR: board
/// The board screen.
#[derive(Debug)]
pub struct Board {
    /// Which level, counted from 0.
    pub level: usize,
    /// The level's name.
    name: String,
    /// The rules' state.
    pub puzzle: Puzzle,
    /// The level's first state and every command since.
    pub history: History<Puzzle>,
}
// ANCHOR_END: board

impl Board {
    /// The board on level `level`.
    ///
    /// # Panics
    ///
    /// If that level isn't one, or makes no puzzle, which loading it rules
    /// out for each level of the list.
    pub fn new(ctx: &Ctx<Data>, level: usize) -> Self {
        let file = &ctx.game.own.levels[level];
        let puzzle = Puzzle::new(file).unwrap_or_else(|e| panic!("{e}"));
        Self {
            level,
            name: file.name.clone(),
            history: History::new(puzzle.clone()),
            puzzle,
        }
    }

    /// What the map shows, in a view of `view` tiles round the player.
    pub fn scene(&self, view: (i32, i32)) -> MapScene<Piece> {
        let tiles = self.puzzle.tiles();
        let player = self.puzzle.player();
        let camera = Camera::centered_on(player, tiles.width(), tiles.height(), view);
        let mut scene = MapScene::new(camera.origin, view);
        scene.set_terrain(|pos| tiles.get(pos).copied());
        let targets = self.puzzle.targets();
        for (n, &pos) in self.puzzle.boxes().iter().enumerate() {
            let home = targets.contains(&pos);
            let who = Who::Box(n);
            scene.push_unit(Piece { who, pos, home });
        }
        let (who, pos, home) = (Who::Player, player, false);
        scene.push_unit(Piece { who, pos, home });
        scene
    }

    /// What the lines round the map show.
    pub fn view(&self, ctx: &Ctx<Data>) -> BoardView {
        // ANCHOR: won_view
        let help = if self.puzzle.outcome().is_some() {
            "board.help.won"
        } else {
            "board.help"
        };
        // ANCHOR_END: won_view
        BoardView {
            name: self.name.clone(),
            // ANCHOR: moves
            moves: ctx.text_with("board.moves", &[("n", &self.history.len())]),
            // ANCHOR_END: moves
            help: ctx.text_with(help, &[]),
        }
    }

    // ANCHOR: send
    /// Sends `command` to the rules, and plays its sound: the win's on the
    /// move that wins, a push's on another push, none on a walk. A refused
    /// one changes nothing and plays nothing.
    fn send(&mut self, ctx: &mut Ctx<Data>, command: Command) {
        let Ok(events) = self.puzzle.apply(&command) else {
            return;
        };
        self.history.push(command);
        if self.puzzle.outcome().is_some() {
            ctx.audio.play_sound(WIN);
        } else if events.iter().any(|e| matches!(e, Event::Pushed { .. })) {
            ctx.audio.play_sound(PUSH);
        }
    }
    // ANCHOR_END: send

    // ANCHOR: undo
    /// Takes back the last move, if there is one.
    fn undo(&mut self) {
        if let Some(last) = self.history.len().checked_sub(1)
            && let Ok(puzzle) = self.history.rewind_to(last)
        {
            self.puzzle = puzzle;
        }
    }
    // ANCHOR_END: undo

    /// The tiles the glyph skin fits in [`AREA`].
    pub fn view_tiles() -> (i32, i32) {
        GridSkin::<Piece>::view_tiles(&GLYPHS, AREA)
    }
}

impl Screen<Data> for Board {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "board"
    }

    /// Every action of the game.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(Action::ALL.to_vec())
    }

    // ANCHOR: update
    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Action>) -> Transition<Data> {
        for &action in &input.actions {
            match action {
                // ANCHOR: steps
                Action::Up => self.send(ctx, Command::Step(Dir::Up)),
                Action::Down => self.send(ctx, Command::Step(Dir::Down)),
                Action::Left => self.send(ctx, Command::Step(Dir::Left)),
                Action::Right => self.send(ctx, Command::Step(Dir::Right)),
                // ANCHOR_END: steps
                Action::Undo => self.undo(),
                // ANCHOR: won
                Action::Confirm if self.puzzle.outcome().is_some() => {
                    return Transition::pop_with(LevelWon(self.level));
                }
                // ANCHOR_END: won
                Action::Cancel => return Transition::Pop,
                Action::Confirm => {}
            }
        }
        Transition::None
    }
    // ANCHOR_END: update

    // ANCHOR: draw
    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let palette = &ctx.palette;
        let c = |e| palette.engine(e);
        let bg = c(EngineColor::Panel);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        let view = self.view(ctx);
        buf.print(1, 0, &view.name, c(EngineColor::Highlight), bg);
        // ANCHOR: draw_moves
        let width = i32::try_from(view.moves.chars().count()).unwrap_or(0);
        let right = i32::from(buf.width()) - width - 1;
        buf.print(right, 0, &view.moves, c(EngineColor::Text), bg);
        // ANCHOR_END: draw_moves
        let last = i32::from(buf.height()) - 1;
        buf.print(1, last, &view.help, c(EngineColor::TextDim), bg);
        let looks = Looks::new(palette, &TERRAINS, &ctx.game.own.lights);
        let scene = self.scene(Self::view_tiles());
        GLYPHS.paint(&looks, &scene, AREA, &Pieces { palette }, buf);
    }
    // ANCHOR_END: draw

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
