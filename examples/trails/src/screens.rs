//! The game's screens: the [`Title`] and the arena ([`Stage`]), with the
//! engine's pause menu ([`PauseMenu`]) over it, whose choice the stage
//! reads as it is uncovered. The stage steps [`Offline`] once for each of
//! the frame's steps through the engine's [`TickDriver`], which records
//! them. Between two rounds it shows who won over the arena, and the next
//! round starts on its own.
//!
//! What the arena shows is a [`Scene`], plain data built from a
//! [`Round`]: its cells, its riders and each seat's colours. The skin
//! ([`paint`]) paints it in pictures of 6 × 6 pixels cut from the game's
//! white tile, each painted solid in its colour. Tests of what happened
//! read the rules' state or the scene.

use std::any::Any;

use shuyi::assets::image::ImageId;
use shuyi::core::prelude::{Grid, Pos, StateHash, TickRecord, TickSim};
use shuyi::prelude::text::print_centered_styled;
use shuyi::prelude::*;
use shuyi::ui::frame::Palette;
use shuyi::ui::frame::glyph_buffer::{Layer as Draw, Overlay, Paint, PxRect, Sprite};
use shuyi::ui::tick::TickDriver;
use shuyi::ui::widgets::{Menu, MenuEvent, MenuItem};

use crate::Data;
use crate::rules::{Cell as Spot, Event, Offline, Rider, Round};

/// The sound of a rider crashing.
// check-text: not player text, a sound's id
pub const CRASH: &str = "crash";
/// The sound of a round's start.
// check-text: not player text, a sound's id
pub const START: &str = "start";

/// The players on this machine: one, against bots in every other seat.
pub const PLAYERS: u8 = 1;

/// A cell's picture is this many pixels a side.
pub const TILE_PX: i32 = 6;
/// Where the arena is painted, in console pixels: 64 × 36 cells of 6
/// pixels, under the line of wins (16 pixels) and centred in the rest.
pub const ARENA_PX: PxRect = PxRect::new(8, 20, 384, 216);
/// The part of the tile's picture a wall or a trail is cut from.
pub const BLOCK_SRC: PxRect = PxRect::new(0, 0, 6, 6);
/// The part of the tile's picture a rider's head is cut from: its corners
/// cut off.
pub const HEAD_SRC: PxRect = PxRect::new(6, 0, 6, 6);

/// Each seat's colours' names in the palette, by seat: its head's, and
/// its trail's, a darker shade.
// check-text: not player text, the palette's names
pub const SEAT_COLORS: [(&str, &str); 8] = [
    ("seat0", "trail0"),
    ("seat1", "trail1"),
    ("seat2", "trail2"),
    ("seat3", "trail3"),
    ("seat4", "trail4"),
    ("seat5", "trail5"),
    ("seat6", "trail6"),
    ("seat7", "trail7"),
];

/// Seat `seat`'s head and trail colours' names: the eight go round again
/// past seat 7.
pub fn colors_of(seat: usize) -> (&'static str, &'static str) {
    SEAT_COLORS[seat % SEAT_COLORS.len()]
}

/// Who won a round, as its end says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Won {
    /// A player's seat: "You win".
    You,
    /// A bot's seat, which it names.
    Seat(u8),
    /// Nobody: a draw.
    Nobody,
}

/// How the end of a round won by `winner` says it, with seats
/// `0..players` the players'.
pub fn won(winner: Option<u8>, players: u8) -> Won {
    match winner {
        Some(seat) if seat < players => Won::You,
        Some(seat) => Won::Seat(seat),
        None => Won::Nobody,
    }
}

/// The walls' and the floor's colours' names in the palette.
// check-text: not player text, the palette's names
pub const WALL: &str = "wall";
/// The floor's colour's name in the palette.
// check-text: not player text, the palette's names
pub const FLOOR: &str = "floor";

/// Every screen the game can show, overlays on their own.
pub fn every(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![
        Box::new(Title::new()),
        Box::new(Stage::new(ctx)),
        #[cfg(feature = "online")]
        Box::new(crate::online::screen::Arena::new(ctx)),
        Box::new(PauseMenu::new()),
    ]
}

/// The play line's row on the title, counted from the box's top row.
const PLAY: i32 = 7;

/// What the title starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Play {
    /// A game against the bots on this machine.
    Ride,
    /// A room on a server.
    #[cfg(feature = "online")]
    Online,
}

impl Play {
    /// Its line's text keys: in focus, and not.
    // check-text: not player text, the language file's keys
    fn keys(self) -> (&'static str, &'static str) {
        match self {
            Self::Ride => ("title.play", "title.play_rest"),
            #[cfg(feature = "online")]
            Self::Online => ("title.online", "title.online_rest"),
        }
    }

    /// The screen it starts.
    fn open(self, ctx: &mut Ctx<Data>) -> Box<dyn Screen<Data>> {
        match self {
            Self::Ride => Box::new(Stage::new(ctx)),
            #[cfg(feature = "online")]
            Self::Online => Box::new(crate::online::screen::Arena::new(ctx)),
        }
    }
}

/// The title: the game's name, what to play, how, and the help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title {
    menu: Menu<Play>,
}

impl Default for Title {
    fn default() -> Self {
        Self::new()
    }
}

impl Title {
    /// The title, a game on this machine in focus.
    pub fn new() -> Self {
        let plays = [
            Play::Ride,
            #[cfg(feature = "online")]
            Play::Online,
        ];
        let item = |play: Play| MenuItem::keyed(play.keys().1).with_value(play);
        Self {
            menu: Menu::new(plays.into_iter().map(item).collect()).without_cancel(),
        }
    }
}

impl Screen<Data> for Title {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "title"
    }

    /// Confirm to play, Cancel to leave, and Up and Down between what
    /// there is to play.
    fn actions(&self) -> Option<Vec<UiAction>> {
        let mut actions = vec![UiAction::Confirm, UiAction::Cancel];
        if let [_, _, ..] = self.menu.items() {
            actions.extend([UiAction::Up, UiAction::Down]);
        }
        Some(actions)
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        if ctx.platform.can_quit() && input.actions.contains(&UiAction::Cancel) {
            return Transition::Quit;
        }
        let pointed = self.menu.point(input.pointer());
        let chosen = (pointed.into_iter())
            .chain(input.actions.iter().filter_map(|&a| self.menu.handle(a)))
            .next();
        match chosen {
            Some(MenuEvent::Chosen(play)) => Transition::Push(play.open(ctx)),
            _ => Transition::None,
        }
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let c = |e| ctx.palette.engine(e);
        let bg = c(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        let title = ctx.text("title.name");
        let top = ((i32::from(buf.height()) - PLAY - 3) / 2).max(0);
        let width = i32::try_from(title.chars().count()).unwrap_or(0) + 6;
        let x = (i32::from(buf.width()) - width).max(0) / 2;
        buf.draw_box(
            Rect::new(x, top, width, 3),
            BoxStyle::Single,
            c(EngineColor::Border),
            bg,
        );
        print_centered(buf, top + 1, title, c(EngineColor::Highlight), bg);
        let subtitle = ctx.text("title.subtitle");
        print_centered(buf, top + 4, subtitle, c(EngineColor::TextDim), bg);
        let dim = || ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
        let row = Rect::new(0, top + PLAY, i32::from(buf.width()), 1);
        for (n, item) in (0..).zip(self.menu.items()) {
            let y = row.y + n;
            let (focused, resting) = item.value.keys();
            if usize::try_from(n) == Ok(self.menu.focus()) {
                let colors = ctx.palette.text_colors_on(c(EngineColor::Text), bg);
                print_centered_styled(buf, y, &ctx.text_styled(focused, &[]), colors);
            } else {
                print_centered_styled(buf, y, &ctx.text_styled(resting, &[]), dim());
            }
            buf.hit_cells(Rect { y, ..row }, self.menu.widget(), n.unsigned_abs());
        }
        print_centered_styled(
            buf,
            top + PLAY + 2,
            &ctx.text_styled("title.steer", &[]),
            dim(),
        );
        print_centered_styled(
            buf,
            top + PLAY + 3,
            &ctx.text_styled("title.goal", &[]),
            dim(),
        );
        if ctx.platform.can_quit() {
            let last = i32::from(buf.height()) - 1;
            print_centered_styled(buf, last, &ctx.text_styled("title.help", &[]), dim());
        }
    }
}

/// What the arena shows of a round: every cell, every rider, and each
/// seat's colours' names, by seat. Plain data: tests read it, and the skin
/// ([`paint`]) paints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    /// Every cell: floor, walls and trails.
    pub cells: Grid<Spot>,
    /// Every rider, by seat.
    pub riders: Vec<Rider>,
    /// Each seat's head and trail colours' names, by seat.
    pub colors: Vec<(&'static str, &'static str)>,
}

impl Scene {
    /// The scene as text, a row a line: `#` a wall, `.` floor, a seat's
    /// trail its digit, and a riding head its letter (`A` for seat 0).
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for y in 0..i32::from(self.cells.height()) {
            for x in 0..i32::from(self.cells.width()) {
                let pos = Pos::new(x, y);
                let head = self.riders.iter().find(|r| r.riding && r.pos == pos);
                let glyph = match (head, self.cells.get(pos)) {
                    (Some(rider), _) => char::from(b'A' + rider.seat),
                    (None, Some(Spot::Trail(seat))) => char::from(b'0' + seat),
                    (None, Some(Spot::Floor)) => '.',
                    (None, _) => '#',
                };
                text.push(glyph);
            }
            text.push('\n');
        }
        text
    }
}

/// What the arena shows of `round`.
pub fn scene(round: &Round) -> Scene {
    let seats = round.riders().len();
    Scene {
        cells: round.cells().clone(),
        riders: round.riders().to_vec(),
        colors: SEAT_COLORS.iter().copied().cycle().take(seats).collect(),
    }
}

/// The colour named `name` in `palette`, or the engine's text colour.
pub(crate) fn color(palette: &Palette, name: &str) -> Rgb {
    palette
        .lookup(name)
        .unwrap_or_else(|| palette.engine(EngineColor::Text))
}

/// The console pixels of the cell `pos` of a scene `size` cells across,
/// centred in [`ARENA_PX`].
pub(crate) fn cell_px(size: (u16, u16), pos: Pos) -> PxRect {
    let left = ARENA_PX.x + (ARENA_PX.w - i32::from(size.0) * TILE_PX) / 2;
    let top = ARENA_PX.y + (ARENA_PX.h - i32::from(size.1) * TILE_PX) / 2;
    PxRect::new(
        left + pos.x * TILE_PX,
        top + pos.y * TILE_PX,
        TILE_PX,
        TILE_PX,
    )
}

/// One cell's picture: `src` of the tile at `dest`, painted `rgb`; a solid
/// rectangle when the game has no tile.
pub(crate) fn tile(
    buf: &mut GlyphBuffer,
    image: Option<ImageId>,
    src: PxRect,
    dest: PxRect,
    rgb: Rgb,
) {
    match image {
        Some(image) => {
            let sprite = Sprite::new(image, src, dest, Draw::Under).painted(Paint::Solid(rgb));
            buf.add_sprite(sprite);
        }
        None => buf.add_overlay(Overlay::new(dest, rgb, Draw::Under)),
    }
}

/// The skin: paints `scene` over the arena's cells of `buf` in `palette`'s
/// colours, each wall, trail and head a picture cut from the tile `image`.
/// The floor is the arena's one rectangle under them.
pub fn paint(scene: &Scene, palette: &Palette, image: Option<ImageId>, buf: &mut GlyphBuffer) {
    let size = (scene.cells.width(), scene.cells.height());
    let floor = color(palette, FLOOR);
    let whole = cell_px(size, Pos::new(0, 0));
    let area = PxRect::new(
        whole.x,
        whole.y,
        i32::from(size.0) * TILE_PX,
        i32::from(size.1) * TILE_PX,
    );
    buf.add_overlay(Overlay::new(area, floor, Draw::Under));
    let wall = color(palette, WALL);
    let trails: Vec<Rgb> = (scene.colors.iter())
        .map(|&(_, trail)| color(palette, trail))
        .collect();
    for pos in scene.cells.positions() {
        let rgb = match scene.cells.get(pos) {
            Some(Spot::Floor) => continue,
            Some(&Spot::Trail(seat)) => trails.get(usize::from(seat)).copied().unwrap_or(wall),
            Some(Spot::Wall) | None => wall,
        };
        tile(buf, image, BLOCK_SRC, cell_px(size, pos), rgb);
    }
    for rider in scene.riders.iter().filter(|r| r.riding) {
        let head = (scene.colors.get(usize::from(rider.seat)))
            .map_or(wall, |&(head, _)| color(palette, head));
        tile(buf, image, HEAD_SRC, cell_px(size, rider.pos), head);
    }
}

/// The arena: rounds of [`Offline`], stepped by the driver.
#[derive(Debug)]
pub struct Stage {
    /// The rules' state.
    pub offline: Offline,
    /// The seed its luck started from.
    pub seed: u64,
    /// What steps the rules, recording each step.
    pub driver: TickDriver<UiAction>,
    /// The events of the round being ridden, in order.
    pub events: Vec<Event>,
}

impl Stage {
    /// A new game for [`PLAYERS`], its luck from the game's next seed.
    pub fn new(ctx: &mut Ctx<Data>) -> Self {
        let (seed, offline) = ctx.game.own.next_game(PLAYERS);
        Self {
            offline,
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

    /// Whether the round is over and the next waits: the end of the round
    /// shows over the arena.
    pub fn between_rounds(&self) -> bool {
        self.offline.pause().is_some()
    }

    /// The scene of the round being ridden.
    pub fn scene(&self) -> Scene {
        scene(self.offline.round())
    }

    /// The line of wins: each seat's in its colour, the player's marked,
    /// and the round's number at the right.
    fn draw_wins(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer, image: Option<ImageId>) {
        let palette = &ctx.palette;
        let bg = palette.engine(EngineColor::Panel);
        buf.fill_rect(
            Rect::new(0, 0, i32::from(buf.width()), 1),
            Cell::new(' ', bg, bg),
        );
        let (cell_w, cell_h) = CONSOLE_CELL;
        let mut x = 1;
        for (seat, &wins) in self.offline.wins().iter().enumerate() {
            let (head, _) = colors_of(seat);
            let rgb = color(palette, head);
            let dest = PxRect::new(x * cell_w + 1, (cell_h - TILE_PX) / 2, TILE_PX, TILE_PX);
            tile(buf, image, BLOCK_SRC, dest, rgb);
            let player = seat < usize::from(self.offline.players());
            let text = if player {
                ctx.text_with("arena.you", &[("wins", &wins)])
            } else {
                ctx.text_with("arena.wins", &[("wins", &wins)])
            };
            buf.print(x + 1, 0, &text, rgb, bg);
            x += if player { 8 } else { 4 };
        }
        let number = self.offline.number();
        let round = ctx.text_with("arena.round", &[("round", &number)]);
        let width = i32::try_from(round.chars().count()).unwrap_or(0);
        let right = i32::from(buf.width()) - width - 1;
        buf.print(right, 0, &round, palette.engine(EngineColor::Text), bg);
    }
}

/// The end of a round, over the arena: who won (the player's seat being
/// `you`), and the help.
pub(crate) fn draw_over(ctx: &Ctx<Data>, won: Won, you: usize, buf: &mut GlyphBuffer) {
    let palette = &ctx.palette;
    let (title, fg) = match won {
        Won::You => (
            ctx.text("over.you").to_owned(),
            color(palette, colors_of(you).0),
        ),
        Won::Seat(seat) => {
            let (head, _) = colors_of(usize::from(seat));
            let text = ctx.text_with("over.seat", &[("seat", &seat)]);
            (text, color(palette, head))
        }
        Won::Nobody => (
            ctx.text("over.nobody").to_owned(),
            palette.engine(EngineColor::Highlight),
        ),
    };
    // check-text: not player text, the language file's key
    draw_box(ctx, &title, fg, "over.help", buf);
}

/// A box over the arena: `title` in `fg`, and the help line `help` names.
pub(crate) fn draw_box(ctx: &Ctx<Data>, title: &str, fg: Rgb, help: &str, buf: &mut GlyphBuffer) {
    let palette = &ctx.palette;
    let bg = palette.engine(EngineColor::Panel);
    let help = ctx.text_styled(help, &[]);
    let width = 38;
    let x = (i32::from(buf.width()) - width) / 2;
    let rect = Rect::new(x, 5, width, 5);
    // The fill cuts the arena's pictures under the box.
    buf.fill_rect(rect, Cell::new(' ', bg, bg));
    buf.draw_box(
        rect,
        BoxStyle::Single,
        palette.engine(EngineColor::Border),
        bg,
    );
    print_centered(buf, 6, title, fg, bg);
    let colors = palette.text_colors_on(palette.engine(EngineColor::TextDim), bg);
    print_centered_styled(buf, 8, &help, colors);
}

/// The console's cell, in pixels.
pub(crate) const CONSOLE_CELL: (i32, i32) = (8, 16);

impl Screen<Data> for Stage {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "arena"
    }

    /// The four turns, and Cancel for the pause menu (or, between two
    /// rounds, back to the title).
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
        // Cancel reads the arena as it was shown when pressed: the end of
        // a round leaves for the title even when this frame's steps would
        // start the next, and a round ridden pauses even when they end it.
        let cancel = input.actions.contains(&UiAction::Cancel);
        if cancel && self.between_rounds() {
            return Transition::Pop;
        }
        for (_, event) in self.driver.update(&mut self.offline, input) {
            match event {
                Event::Crashed { .. } => ctx.audio.play_sound(CRASH),
                Event::RoundStart { .. } => {
                    ctx.audio.play_sound(START);
                    self.events.clear();
                }
                Event::RoundOver { .. } => {}
            }
            self.events.push(event);
        }
        // Back from a suspend, the game waits in the menu.
        if input.resumed() || cancel {
            return Transition::Push(Box::new(PauseMenu::new()));
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let palette = &ctx.palette;
        let bg = palette.engine(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        let image = ctx.game.images.id(crate::TILE);
        self.draw_wins(ctx, buf, image);
        paint(&self.scene(), palette, image, buf);
        if self.between_rounds() {
            let winner = self.offline.round().winner().flatten();
            draw_over(ctx, won(winner, self.offline.players()), 0, buf);
        }
    }

    /// The rules' state, in each frame's hash in a session record.
    fn state_hash(&self) -> Option<StateHash> {
        self.offline.hash().ok()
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

    /// What the menu chose: the title, or back to the arena.
    fn uncovered(&mut self, _: &mut Ctx<Data>, result: Option<ScreenResult>) -> Transition<Data> {
        match result.and_then(ScreenResult::take::<RunChoice>) {
            Some(RunChoice::Title) => Transition::Pop,
            _ => Transition::None,
        }
    }
}

#[cfg(test)]
mod tests;
