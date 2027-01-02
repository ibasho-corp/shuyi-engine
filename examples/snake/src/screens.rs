//! The game's screens: the [`Title`] and the board ([`Stage`]), with the
//! engine's pause menu ([`PauseMenu`]) and end of a run ([`RunOver`]) over
//! it, whose choice the stage reads as it is uncovered. The stage steps the rules
//! once for each of the frame's steps through the engine's [`TickDriver`],
//! which records them; what it shows is a [`MapScene`] of the board, the
//! snake and the food, painted by the grid kit's glyph skin ([`GLYPHS`]).
//! Tests of what happened read the rules' state or the scene.

use std::any::Any;

use shuyi::core::prelude::{Dir, Pos, StateHash, TickRecord, TickSim};
use shuyi::prelude::grid::{
    GlyphSkin, Grid, GridSkin, Lighting, Looks, MapColors, MapScene, MapUnit, TerrainGlyphs,
    TerrainLooks, UnitPainter, WalkSpeeds, glyph,
};
use shuyi::prelude::text::{Label, print_centered_styled};
use shuyi::prelude::*;
use shuyi::ui::frame::Palette;
use shuyi::ui::frame::text::{TextAlign, TextStyle};
use shuyi::ui::screens::options::{OptionRow, OptionsScreen, RowValue};
use shuyi::ui::tick::TickDriver;

use crate::Data;
use crate::rules::{Event, Outcome, Snake, TERRAIN_NAMES};

/// The sound the snake makes as it eats.
// check-text: not player text, a sound's id
pub const EAT: &str = "eat";
/// The sound of the end of a run.
// check-text: not player text, a sound's id
pub const DIE: &str = "die";

/// Every screen the game can show, overlays on their own.
pub fn every(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![
        Box::new(Title),
        Box::new(OptionsScreen::new(option_rows)),
        Box::new(Stage::new(ctx)),
        Box::new(pause_menu()),
        Box::new(over(Outcome::Filled, 0, 0)),
    ]
}

/// The Options screen's rows: the engine's Colors, which lists the themes
/// of `files/themes/`, and the game's own floor dots.
fn option_rows(_: &Ctx<Data>) -> Vec<OptionRow<Data>> {
    vec![
        OptionRow::theme(),
        OptionRow::new(
            "options.row.dots",
            RowValue::<Data>::toggle(
                |ctx| ctx.settings().game.dots,
                |ctx, on| ctx.preview_settings(|s| s.game.dots = on),
            ),
        ),
    ]
}

/// The pause menu: the engine's, with the Options row. The stage opens it,
/// and the platform does when the window loses focus.
pub fn pause_menu() -> PauseMenu {
    // check-text: not player text, a text key
    PauseMenu::new().with_row::<Data>("pause.options", |_| {
        Box::new(OptionsScreen::new(option_rows))
    })
}

/// The title's font: `files/fonts/title.fnt`.
// check-text: not player text, a font's id
pub const TITLE_FONT: &str = "fonts/title";

/// The play line's row on the title, counted from the box's top row.
const PLAY: i32 = 7;

/// The title: the game's name, how to play, and the help.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Title;

impl Screen<Data> for Title {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "title"
    }

    /// Confirm to play, Up for the options, Cancel to leave.
    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(vec![UiAction::Confirm, UiAction::Up, UiAction::Cancel])
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        if ctx.platform.can_quit() && input.actions.contains(&UiAction::Cancel) {
            return Transition::Quit;
        }
        if input.actions.contains(&UiAction::Confirm) {
            return Transition::Push(Box::new(Stage::new(ctx)));
        }
        if input.actions.contains(&UiAction::Up) {
            return Transition::Push(Box::new(OptionsScreen::new(option_rows)));
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let c = |e| ctx.palette.engine(e);
        let bg = c(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        // The `blank` template's title (its `title.rs`), its name in the
        // game's own font, plus the steering line under the play line.
        let top = ((i32::from(buf.height()) - PLAY - 1) / 2).max(0);
        let fonts = ctx.game.fonts();
        if let Some((font, face)) = fonts
            .id(TITLE_FONT)
            .and_then(|id| Some((id, fonts.get(id)?)))
        {
            let mut style = TextStyle::new(font);
            style.color = Some(c(EngineColor::Highlight));
            style.align = TextAlign::Center;
            style.max_width = u16::try_from(buf.pixel_bounds().w).ok();
            let y = top * i32::from(ctx.console.cell_h);
            buf.add_text(face, ctx.text("title.name"), (0, y), &style);
        }
        let subtitle = ctx.text("title.subtitle");
        print_centered(buf, top + 4, subtitle, c(EngineColor::TextDim), bg);
        let colors = ctx.palette.text_colors_on(c(EngineColor::Text), bg);
        print_centered_styled(buf, top + PLAY, &ctx.text_styled("title.play", &[]), colors);
        let dim = || ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
        print_centered_styled(
            buf,
            top + PLAY + 2,
            &ctx.text_styled("title.steer", &[]),
            dim(),
        );
        if ctx.platform.can_quit() {
            let last = i32::from(buf.height()) - 1;
            print_centered_styled(buf, last, &ctx.text_styled("title.help", &[]), dim());
        }
    }
}

/// The cells the board is shown in: all but the score line.
pub const AREA: Rect = Rect::new(0, 1, 50, 14);

/// The terrains as the skin sees them: each one's two glyphs and colors,
/// by terrain id: floor, wall.
pub const TERRAINS: TerrainLooks = TerrainLooks::new(
    TERRAIN_NAMES,
    &[
        TerrainGlyphs::new(['·', ' '], "floor_fg", "floor_bg"),
        TerrainGlyphs::new(['▓', '▓'], "wall_fg", "wall_bg"),
    ],
);

/// The terrains with the floor dots off ([`crate::Prefs::dots`]).
pub const PLAIN_TERRAINS: TerrainLooks = TerrainLooks::new(
    TERRAIN_NAMES,
    &[
        TerrainGlyphs::new([' ', ' '], "floor_fg", "floor_bg"),
        TerrainGlyphs::new(['▓', '▓'], "wall_fg", "wall_bg"),
    ],
);

/// The glyph skin: two cells a tile. The board has no paths, cursor or
/// threats, so those colours are never drawn.
// check-text: not player text, the palette's names
pub const GLYPHS: GlyphSkin = GlyphSkin::new(
    MapColors::new("body", "head", "food"),
    WalkSpeeds::of(8.0),
    0,
);

/// What a unit of the board is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The snake's head, heading this way.
    Head(Dir),
    /// A tile of its body, counted from the head.
    Body(u16),
    /// The food.
    Food,
}

impl Part {
    /// Its two glyphs, and its color's name in the palette.
    pub const fn look(self) -> ([char; 2], &'static str) {
        match self {
            Part::Head(Dir::Right) => (['►', '►'], "head"),
            Part::Head(Dir::Left) => (['◄', '◄'], "head"),
            Part::Head(Dir::Up) => (['▲', '▲'], "head"),
            Part::Head(Dir::Down) => (['▼', '▼'], "head"),
            Part::Body(_) => (['(', ')'], "body"),
            Part::Food => (['<', '>'], "food"),
        }
    }
}

/// A unit on the board, as the scene holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// What it is.
    pub part: Part,
    /// Its tile.
    pub pos: Pos,
}

impl MapUnit for Piece {
    type Id = Part;

    fn id(&self) -> Part {
        self.part
    }

    fn pos(&self) -> Pos {
        self.pos
    }

    fn text(&self) -> String {
        let ([a, b], _) = self.part.look();
        format!("{a}{b} ({},{})", self.pos.x, self.pos.y)
    }
}

/// The units under the glyph skin: each its two glyphs, in its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyphs<'a> {
    /// The palette the colors are named in.
    pub palette: &'a Palette,
}

impl UnitPainter<Piece> for Glyphs<'_> {
    fn paint(&self, scene: &MapScene<Piece>, grid: &Grid, buf: &mut GlyphBuffer) {
        for piece in &scene.units {
            let (glyphs, color) = piece.part.look();
            let fg = self
                .palette
                .lookup(color)
                .unwrap_or_else(|| self.palette.engine(EngineColor::Text));
            let Some((x, y)) = glyph::cell_of(grid, piece.pos) else {
                continue;
            };
            for (at, glyph) in (x..).zip(glyphs) {
                if let Some(&cell) = buf.get(at, y) {
                    buf.set(at, y, Cell { glyph, fg, ..cell });
                }
            }
        }
    }
}

/// What the board shows of `snake`: its tiles, the snake and the food.
pub fn scene(snake: &Snake) -> MapScene<Piece> {
    let board = snake.board();
    let size = (i32::from(board.width()), i32::from(board.height()));
    let mut scene = MapScene::new(Pos::new(0, 0), size);
    scene.set_terrain(|pos| board.get(pos).copied());
    if let Some(food) = snake.food() {
        scene.push_unit(Piece {
            part: Part::Food,
            pos: food,
        });
    }
    let (head, body) = snake.body().split_at(1);
    for (n, &pos) in (1..).zip(body) {
        scene.push_unit(Piece {
            part: Part::Body(n),
            pos,
        });
    }
    scene.push_unit(Piece {
        part: Part::Head(snake.heading()),
        pos: head[0],
    });
    scene
}

/// The board: a run of the rules, stepped by the driver.
#[derive(Debug)]
pub struct Stage {
    /// The rules' state.
    pub snake: Snake,
    /// The seed its luck started from.
    pub seed: u64,
    /// What steps the rules, recording each step.
    pub driver: TickDriver<UiAction>,
    /// Every event of the rules, in order.
    pub events: Vec<Event>,
}

impl Stage {
    /// A new run, its luck from the game's next seed.
    pub fn new(ctx: &mut Ctx<Data>) -> Self {
        let (seed, snake) = ctx.game.own.next_run();
        Self {
            snake,
            seed,
            driver: TickDriver::new().recording(TickRecord::new(crate::made(), seed)),
            events: Vec::new(),
        }
    }

    /// What each step saw so far.
    pub fn record(&self) -> &TickRecord {
        // Made recording, and never taken.
        self.driver
            .record()
            .unwrap_or_else(|| panic!("the stage's driver records"))
    }
}

impl Screen<Data> for Stage {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "stage"
    }

    /// The four turns, and Cancel for the pause menu.
    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(vec![
            UiAction::Up,
            UiAction::Down,
            UiAction::Left,
            UiAction::Right,
            UiAction::Cancel,
        ])
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        for (_, event) in self.driver.update(&mut self.snake, input) {
            match event {
                Event::Ate { .. } => ctx.audio.play_sound(EAT),
                Event::Died => ctx.audio.play_sound(DIE),
                Event::Turned { .. } | Event::Moved { .. } | Event::Filled => {}
            }
            self.events.push(event);
        }
        if let Some(outcome) = self.snake.outcome() {
            let over = over(outcome, self.snake.score(), self.snake.length());
            return Transition::Push(Box::new(over));
        }
        // Back from a suspend, the run waits in the menu.
        if input.resumed() || input.actions.contains(&UiAction::Cancel) {
            return Transition::Push(Box::new(pause_menu()));
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let palette = &ctx.palette;
        let c = |e| palette.engine(e);
        let bg = c(EngineColor::Panel);
        buf.fill_rect(
            Rect::new(0, 0, i32::from(buf.width()), 1),
            Cell::new(' ', bg, bg),
        );
        let score = self.snake.score();
        let score = ctx.text_with("stage.score", &[("score", &score)]);
        buf.print(1, 0, &score, c(EngineColor::Highlight), bg);
        let length = self.snake.length();
        let length = ctx.text_with("stage.length", &[("length", &length)]);
        let width = i32::try_from(length.chars().count()).unwrap_or(0);
        let x = i32::from(buf.width()) - width - 1;
        buf.print(x, 0, &length, c(EngineColor::Text), bg);
        let lights = Lighting::default();
        let terrains = if ctx.settings().game.dots {
            &TERRAINS
        } else {
            &PLAIN_TERRAINS
        };
        let looks = Looks::new(palette, terrains, &lights);
        GLYPHS.paint(&looks, &scene(&self.snake), AREA, &Glyphs { palette }, buf);
    }

    /// The rules' state, in each frame's hash in a session record.
    fn state_hash(&self) -> Option<StateHash> {
        self.snake.hash().ok()
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    /// A turn pressed for a step that hasn't run never fires after the
    /// menu.
    fn covered(&mut self, _: &mut Ctx<Data>) {
        self.driver.clear();
    }

    /// What the menu or the end of the run chose: a new run, the title, or
    /// back to this one.
    fn uncovered(&mut self, ctx: &mut Ctx<Data>, result: Option<ScreenResult>) -> Transition<Data> {
        match result.and_then(ScreenResult::take::<RunChoice>) {
            Some(RunChoice::Again) => Transition::Replace(Box::new(Stage::new(ctx))),
            Some(RunChoice::Title) => Transition::Pop,
            _ => Transition::None,
        }
    }
}

/// The end of a run that ended so, with that score and length: how it
/// ended, then the score.
pub fn over(outcome: Outcome, score: u32, length: u32) -> RunOver {
    let title = match outcome {
        Outcome::Died { .. } => "over.died",
        Outcome::Filled => "over.filled",
    };
    let line = Label::key("over.score")
        .with_arg("score", score)
        .with_arg("length", length);
    RunOver::new(Label::key(title)).with_line(line)
}
