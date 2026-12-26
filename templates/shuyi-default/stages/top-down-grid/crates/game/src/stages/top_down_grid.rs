//! The top-down grid stage: the rules ([`Stage`]) played with the
//! engine's grid kit. Each direction is a step of your piece, then the
//! wanderer's; once the stage is over, Confirm starts the next one, and
//! Cancel goes back to the title.
//!
//! The pointer plays it too, and sends only the command a key would also
//! send, so a stage played with it gives the same record: a click on one
//! of the four tiles beside your piece steps it that way, and once the
//! stage is over a click on the map starts the next one. A click is a
//! press and a release on the same tile ([`GridSkin::tile_at`] with the
//! scene [`Screen::draw`] shows). The stage has no cursor, so hover does
//! nothing.
//!
//! Its part of the game's data is [`Own`], its field of the stages' own
//! part (`crate::stages::Own`): the map, the lights and the
//! next stage's seed, read with the rest of the files ([`own`]). What it
//! shows is a [`MapScene`] that the engine's glyph skin paints
//! ([`GLYPHS`]), and a [`StageView`] of the lines round it. Its look is
//! here too: the terrains' glyphs and colors, and the pieces' letters. Its
//! play is a [`StageRecord`], which its tools' `replay` reads and a crash
//! report holds ([`crash_record`]). Its tools ([`Tools`]) add its scene,
//! records, its bot run and map to the engine's.
//!
//! In a debug build the debug menu's "Debug view" shows the map's grid
//! layout (the grid kit's `grid` channel, [`Screen::debug_draw`]), and
//! `cargo shuyi frame-png out.png --debug grid` pictures it.

#[cfg(feature = "tools")]
mod tools;

use std::any::Any;

use rules::{Command, Event, Feature, Outcome, Stage, TERRAIN_NAMES};
use serde::{Deserialize, Serialize};
use shuyi::core::prelude::{Dir, Made, Pos, Sides, StateHash, TerrainId, TurnRules, state_hash};
use shuyi::prelude::grid::{
    Camera, GRID, GlyphSkin, Grid, GridMap, GridSkin, Lighting, Looks, MapColors, MapScene,
    MapUnit, TerrainGlyphs, TerrainLooks, UnitPainter, WalkSpeeds, glyph, layout_gizmos,
};
use shuyi::prelude::text::StyledText;
use shuyi::prelude::*;
use shuyi::ui::debug::gizmo::Gizmos;
use shuyi::ui::frame::Palette;

use crate::Data;
use crate::stages::Action;

#[cfg(feature = "tools")]
pub use tools::{OPTIONS, Tools, playtest_plan, prove_stage, seed_of};

/// The stage's map, in the game's files.
// check-text: not player text, a file name
pub const MAP: &str = "stage.map";

/// A record of a stage: its seed and the commands sent to its rules, and
/// what made it. The game's record format for `replay`; `playtest` keeps
/// one of each try, and a crash report holds the open stage's
/// ([`crash_record`]).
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
/// [`StageRecord`] as RON, or `None` when no stage is open.
pub fn crash_record(game: &Game<Data>) -> Option<String> {
    ron::to_string(&game.screen::<StageScreen>()?.record()).ok()
}

/// The stage's part of the game's data.
#[derive(Debug)]
pub struct Own {
    /// The stage's map.
    pub map: GridMap<TerrainId, Feature>,
    /// The lights a map may be in: none, so the default, which changes
    /// nothing.
    pub lights: Lighting,
    /// The seed of the next stage's luck.
    pub seed: u64,
}

impl Own {
    /// The seed of a new stage's luck: each stage the next one.
    pub fn next_seed(&mut self) -> u64 {
        let seed = self.seed;
        self.seed = self.seed.wrapping_add(1);
        seed
    }
}

/// The stage's part, read from the game's files: its map, which must make
/// a stage.
pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {
    let file = bundle.display_path(MAP);
    let text = bundle
        .file(MAP)
        .ok_or_else(|| vec![ContentError::not_found(&file)])?;
    let map = rules::parse_map(&file, &text)?;
    Stage::new(&map, 0).map_err(|e| vec![ContentError::new(&file, e)])?;
    Ok(Own {
        map,
        lights: Lighting::default(),
        seed: 0,
    })
}

/// The stage, as the title starts it.
pub fn first(ctx: &mut Ctx<Data>) -> Box<dyn Screen<Data>> {
    Box::new(StageScreen::new(ctx))
}

/// Every screen the stage can show.
pub fn screens(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![first(ctx)]
}

/// The cells the map is shown in: all but the top and bottom rows.
pub const AREA: Rect = Rect::new(0, 1, 48, 22);

/// The terrains as the skin sees them: their names, and each one's two
/// glyphs and colors, by terrain id: floor, wall, goal.
pub const TERRAINS: TerrainLooks = TerrainLooks::new(
    TERRAIN_NAMES,
    &[
        TerrainGlyphs::new(['.', ' '], "floor_fg", "floor_bg"),
        TerrainGlyphs::new(['▓', '▓'], "wall_fg", "wall_bg"),
        TerrainGlyphs::new(['[', ']'], "goal_fg", "goal_bg"),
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
    /// Yours.
    Hero,
    /// The wanderer.
    Wanderer,
}

impl Who {
    /// Its letter, and its color's name in the palette.
    pub const fn look(self) -> (char, &'static str) {
        match self {
            Who::Hero => ('@', "hero"),
            Who::Wanderer => ('&', "wanderer"),
        }
    }
}

/// A piece on the map, as the scene holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// Which piece.
    pub who: Who,
    /// The tile it is on.
    pub pos: Pos,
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
        let (letter, _) = self.who.look();
        format!("{letter} ({},{})", self.pos.x, self.pos.y)
    }
}

/// The pieces under the glyph skin: each its letter, in its color, over
/// its tile's left cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Letters<'a> {
    /// The palette the colors are named in.
    pub palette: &'a Palette,
}

impl UnitPainter<Piece> for Letters<'_> {
    fn paint(&self, scene: &MapScene<Piece>, grid: &Grid, buf: &mut GlyphBuffer) {
        for piece in &scene.units {
            let (letter, color) = piece.who.look();
            let fg = self
                .palette
                .lookup(color)
                .unwrap_or_else(|| self.palette.engine(EngineColor::Text));
            if let Some((x, y)) = glyph::cell_of(grid, piece.pos)
                && let Some(&cell) = buf.get(x, y)
            {
                buf.set(
                    x,
                    y,
                    Cell {
                        glyph: letter,
                        fg,
                        ..cell
                    },
                );
            }
        }
    }
}

/// What the lines round the map show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageView {
    /// The turn.
    pub turn: String,
    /// What is happening.
    pub message: String,
    /// The help line, its keys in key spans.
    pub help: StyledText,
}

/// The stage screen.
#[derive(Debug)]
pub struct StageScreen {
    /// The rules' state.
    pub stage: Stage,
    /// Its seed.
    pub seed: u64,
    /// Every command the rules took, in order.
    pub commands: Vec<Command>,
    /// The command the rules are applying, until they return: a crash
    /// inside them is in its [`record`](Self::record).
    pub pending: Option<Command>,
    /// Every event of the rules, in order.
    pub events: Vec<Event>,
}

impl StageScreen {
    /// A new stage, its luck from the game's next seed.
    ///
    /// # Panics
    ///
    /// If the game's map makes no stage, which loading it rules out.
    pub fn new(ctx: &mut Ctx<Data>) -> Self {
        let seed = ctx.game.own.top_down_grid.next_seed();
        let stage =
            Stage::new(&ctx.game.own.top_down_grid.map, seed).unwrap_or_else(|e| panic!("{e}"));
        Self {
            stage,
            seed,
            commands: Vec::new(),
            pending: None,
            events: Vec::new(),
        }
    }

    /// What the map shows, in a view of `view` tiles round your piece.
    pub fn scene(&self, view: (i32, i32)) -> MapScene<Piece> {
        let map = self.stage.map();
        let camera = Camera::centered_on(self.stage.hero(), map.width(), map.height(), view);
        let mut scene = MapScene::new(camera.origin, view);
        scene.set_terrain(|pos| map.get(pos).copied());
        for (who, pos) in [
            (Who::Hero, self.stage.hero()),
            (Who::Wanderer, self.stage.wanderer()),
        ] {
            scene.push_unit(Piece { who, pos });
        }
        scene
    }

    /// What the lines round the map show.
    pub fn view(&self, ctx: &Ctx<Data>) -> StageView {
        let turn = self.stage.turn();
        let (message, help) = match self.stage.outcome() {
            None => ("stage.your_move", "stage.help"),
            Some(Outcome::Won { .. }) => ("stage.won", "stage.help.over"),
            Some(Outcome::Caught { .. }) => ("stage.caught", "stage.help.over"),
        };
        StageView {
            turn: ctx.text_with("stage.turn", &[("turn", &turn)]),
            message: ctx.text_with(message, &[("turn", &turn)]),
            help: ctx.text_styled(help, &[]),
        }
    }

    /// Its play so far: the seed, the commands taken and the one pending,
    /// stamped with what made it.
    pub fn record(&self) -> StageRecord {
        StageRecord {
            seed: self.seed,
            commands: self.commands.iter().chain(&self.pending).copied().collect(),
            made: Some(crate::made()),
        }
    }

    /// Sends `command` to the rules and keeps it, if they take it.
    fn send(&mut self, command: Command) {
        self.pending = Some(command);
        let applied = self.stage.apply(&command);
        self.pending = None;
        if let Ok(events) = applied {
            self.commands.push(command);
            self.events.extend(events);
        }
    }

    /// The tiles the glyph skin fits in [`AREA`].
    pub fn view_tiles() -> (i32, i32) {
        GridSkin::<Piece>::view_tiles(&GLYPHS, AREA)
    }

    /// The map's tile under the console pixel `px`, as [`Screen::draw`]
    /// shows it.
    pub fn tile_at(&self, px: (i32, i32)) -> Option<Pos> {
        let scene = self.scene(Self::view_tiles());
        GridSkin::<Piece>::tile_at(&GLYPHS, &scene, AREA, px)
    }

    /// The tile this frame's pointer clicked: a release whose press began
    /// on the same tile.
    fn clicked(&self, input: &FrameInput<Action>) -> Option<Pos> {
        let pointer = input.pointer().filter(|p| p.released)?;
        let at = self.tile_at(pointer.at)?;
        (self.tile_at(pointer.down_at?)? == at).then_some(at)
    }
}

impl Screen<Data> for StageScreen {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "stage"
    }

    /// The four steps, Confirm to start again and Cancel to go back.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(
            UiAction::ALL
                .iter()
                .filter_map(|&ui| Action::for_ui(ui))
                .collect(),
        )
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Action>) -> Transition<Data> {
        if let Some(tile) = self.clicked(input) {
            if self.stage.outcome().is_some() {
                return Transition::Replace(Box::new(StageScreen::new(ctx)));
            }
            let hero = self.stage.hero();
            if let Some(dir) = Dir::ALL.into_iter().find(|&d| hero.step(d) == tile) {
                self.send(Command::Step(dir));
            }
        }
        for &action in &input.actions {
            let over = self.stage.outcome().is_some();
            match action {
                Action::Up => self.send(Command::Step(Dir::Up)),
                Action::Down => self.send(Command::Step(Dir::Down)),
                Action::Left => self.send(Command::Step(Dir::Left)),
                Action::Right => self.send(Command::Step(Dir::Right)),
                Action::Confirm if over => {
                    return Transition::Replace(Box::new(StageScreen::new(ctx)));
                }
                Action::Cancel => return Transition::Pop,
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let palette = &ctx.palette;
        let c = |e| palette.engine(e);
        let bg = c(EngineColor::Panel);
        let view = self.view(ctx);
        let shown = buf.print(1, 0, &view.turn, c(EngineColor::Highlight), bg);
        buf.print(
            1 + i32::from(shown) + 3,
            0,
            &view.message,
            c(EngineColor::Text),
            bg,
        );
        let last = i32::from(buf.height()) - 1;
        let colors = palette.text_colors_on(c(EngineColor::TextDim), bg);
        buf.print_styled(1, last, &view.help, colors);
        let looks = Looks::new(palette, &TERRAINS, &ctx.game.own.top_down_grid.lights);
        let scene = self.scene(Self::view_tiles());
        GLYPHS.paint(&looks, &scene, AREA, &Letters { palette }, buf);
    }

    /// The grid kit's `grid` channel of the debug view: the map's layout
    /// as the glyph skin painted it.
    fn debug_draw(&self, _: &Ctx<Data>, out: &mut Gizmos) {
        if !out.channel_on(GRID) {
            return;
        }
        let scene = self.scene(Self::view_tiles());
        let grid = GridSkin::<Piece>::grid(&GLYPHS, &scene, AREA);
        layout_gizmos(&scene, &grid, out);
    }

    /// The rules' state, in each frame's hash in a session record.
    fn state_hash(&self) -> Option<StateHash> {
        state_hash(&self.stage).ok()
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// The shipped map.
    const SHIPPED: &str = include_str!("../../files/stage.map");

    /// `own` on a bundle of one layer, `files`, holding `map` as its
    /// stage's map.
    fn own_of(map: &str) -> Result<Own, Vec<ContentError>> {
        let files = BTreeMap::from([(MAP.to_owned(), map.as_bytes().to_vec())]);
        let layer = Layer::owned("files".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"));
        own(&Bundle::new(vec![layer]))
    }

    /// The 1-based line of `source` whose text is `row`.
    fn line_of(source: &str, row: &str) -> u32 {
        let index = source.lines().position(|l| l == row);
        let index = index.unwrap_or_else(|| panic!("no row {row:?}"));
        u32::try_from(index + 1).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn the_shipped_map_makes_the_stage() {
        assert!(own_of(SHIPPED).is_ok());
    }

    #[test]
    fn a_map_with_no_dashes_names_its_file_once() {
        let errors = own_of(&SHIPPED.replace("---", "")).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].file, "files/stage.map");
        assert!(!errors[0].message.contains(MAP), "{errors:?}");
    }

    #[test]
    fn an_unknown_tile_is_on_its_own_line() {
        // The fourth tile row.
        let (row, broken) = ("#...####...#", "#...##?#...#");
        let errors = own_of(&SHIPPED.replace(row, broken)).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].file, "files/stage.map");
        assert_eq!(errors[0].line, Some(line_of(SHIPPED, row)), "{errors:?}");
        assert!(!errors[0].message.contains(MAP), "{errors:?}");
    }

    #[test]
    fn a_missing_map_is_not_found_on_its_display_path() {
        let layer =
            Layer::owned("files".to_owned(), BTreeMap::new()).unwrap_or_else(|e| panic!("{e:?}"));
        let errors = own(&Bundle::new(vec![layer])).unwrap_err();
        assert_eq!(errors, [ContentError::not_found("files/stage.map")]);
    }

    #[test]
    fn a_map_the_stage_refuses_is_an_error_on_its_file() {
        let errors = own_of(&SHIPPED.replace("#.........>#", "#..........#")).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].file, "files/stage.map");
        assert!(errors[0].message.contains("0 goal tiles"), "{errors:?}");
    }
}
