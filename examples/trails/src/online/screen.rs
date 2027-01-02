//! The online arena ([`Arena`]): one screen from "Play online" to the title
//! again. It hands the room the player's turns, fifteen times a second, and
//! shows what [`View`] says, plain data built from the [`Link`]: a line
//! while there is no room, or the room's round, drawn as offline.
//!
//! The room never stops for a player, so there is no pause: Cancel asks
//! whether to leave, over a round that rides on.

use std::any::Any;

use shuyi::core::prelude::SeatInput;
use shuyi::net::room::{RoomGame, RoomSession, SeatKind, SessionState};
use shuyi::prelude::text::print_centered_styled;
use shuyi::prelude::*;
use shuyi::ui::frame::glyph_buffer::{Layer as Draw, Overlay, PxRect};
use shuyi::ui::log::LogCategory;
use shuyi::ui::tick::InputSteps;

use super::{At, Link};
use crate::Data;
use crate::room::Trails;
use crate::rules::Event;
use crate::screens::{
    BLOCK_SRC, CONSOLE_CELL, CRASH, START, Scene, TILE_PX, Won, cell_px, color, colors_of,
    draw_box, draw_over, paint, scene, tile, won,
};

/// What the screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum View {
    /// No room: a line says why.
    Line(Line),
    /// The room's round.
    Room(Box<RoomView>),
}

/// The line shown while there is no room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// The server isn't reached yet.
    Connecting,
    /// It is asked for a room.
    Finding,
    /// Every room is full, and it is asked again in this many seconds.
    Busy(u32),
    /// The server plays another build; `reload` when the page brings the
    /// new one.
    NewVersion {
        /// Whether reloading the page brings it.
        reload: bool,
    },
    /// The page may open only a `wss://` server, and there is none.
    Insecure,
    /// The server is gone, or was never reached.
    Lost,
}

/// A room's round, as the screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomView {
    /// The arena.
    pub scene: Scene,
    /// The player's seat, if they have one.
    pub you: Option<usize>,
    /// Each seat's rider and wins, by seat.
    pub seats: Vec<(Who, u32)>,
    /// Whether the player's rider is out of the round, which goes on.
    pub watching: bool,
    /// How the round ended, until the next starts.
    pub over: Option<Won>,
}

/// Who rides a seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// The player.
    You,
    /// Another player.
    Player,
    /// A bot.
    Bot,
}

/// The online arena.
#[derive(Debug)]
pub struct Arena {
    link: Link,
    /// The player's turns, at the room's rate.
    steps: InputSteps<UiAction>,
    /// Whether the question to leave is open.
    leaving: bool,
    /// The round last heard to start.
    round: u32,
}

impl Arena {
    /// A way to a room on the server the game finds.
    pub fn new(ctx: &mut Ctx<Data>) -> Self {
        let own = &ctx.game.own;
        let trails = Trails::new(own.arena.clone(), own.tuning);
        Self {
            link: Link::new(own.online.clone(), trails),
            steps: InputSteps::new(Trails::STEPS_PER_SECOND),
            leaving: false,
            round: 0,
        }
    }

    /// Whether the question to leave is open.
    pub fn is_leaving(&self) -> bool {
        self.leaving
    }

    /// The session, once the link is opened.
    pub fn session(&self) -> Option<&RoomSession<Trails>> {
        self.link.session()
    }

    /// What it shows, `reload` being whether a page brings a new build.
    pub fn view(&self, reload: bool) -> View {
        let line = match self.link.at() {
            At::Looking => Line::Connecting,
            At::Insecure => Line::Insecure,
            At::NoLink => Line::Lost,
            At::Session(state) => match state {
                SessionState::Connecting => Line::Connecting,
                SessionState::Finding => Line::Finding,
                SessionState::Busy { steps_left, .. } => {
                    Line::Busy(steps_left.div_ceil(Trails::STEPS_PER_SECOND))
                }
                SessionState::Refused(_) => Line::NewVersion { reload },
                SessionState::Riding { seat, .. } => return self.room(Some(*seat)),
                SessionState::Watching => return self.room(None),
                _ => Line::Lost,
            },
        };
        View::Line(line)
    }

    /// The room's round, the player in seat `you`.
    fn room(&self, you: Option<usize>) -> View {
        let Some((session, round)) = self.session().and_then(|s| Some((s, s.sim()?))) else {
            return View::Line(Line::Finding);
        };
        let who = |seat: usize| match session.roster().seats.get(seat) {
            _ if you == Some(seat) => Who::You,
            Some(SeatKind::Human) => Who::Player,
            _ => Who::Bot,
        };
        let wins = session.wins().iter().enumerate();
        let over = round.winner().map(|winner| ended(winner, you));
        View::Room(Box::new(RoomView {
            scene: scene(round),
            you,
            seats: wins.map(|(seat, &wins)| (who(seat), wins)).collect(),
            watching: over.is_none() && !you.is_some_and(|seat| round.riding(seat)),
            over,
        }))
    }

    /// What the player asks with this frame's Confirm and Cancel: whether
    /// the screen closes. In a round Cancel opens the question, which
    /// Confirm answers; between two rounds, and with no room, it leaves at
    /// once. A line that ends it all closes on either.
    fn leaves(&mut self, view: &View, input: &FrameInput<UiAction>) -> bool {
        let pressed = |action| input.actions.contains(&action);
        let (confirm, cancel) = (pressed(UiAction::Confirm), pressed(UiAction::Cancel));
        match view {
            View::Line(Line::Connecting | Line::Finding | Line::Busy(_)) => cancel,
            View::Line(_) => confirm || cancel,
            View::Room(_) if self.leaving => {
                self.leaving = !(confirm || cancel);
                confirm
            }
            View::Room(room) if room.over.is_some() => cancel,
            View::Room(_) => {
                self.leaving = cancel;
                false
            }
        }
    }

    /// Plays what the last step of the room did.
    fn sound(&mut self, ctx: &mut Ctx<Data>) {
        let Some(session) = self.link.session() else {
            return;
        };
        for event in session.events() {
            if matches!(event, Event::Crashed { .. }) {
                ctx.audio.play_sound(CRASH);
            }
        }
        if session.round() != self.round {
            self.round = session.round();
            ctx.audio.play_sound(START);
        }
    }
}

/// How the end of a round won by `winner` says it to the player in seat
/// `you`, if they have one.
fn ended(winner: Option<u8>, you: Option<usize>) -> Won {
    match winner {
        Some(seat) if you == Some(usize::from(seat)) => Won::You,
        winner => won(winner, 0),
    }
}

/// Whether the game runs in a page, which brings a new build as it is
/// loaded again.
fn in_a_page(ctx: &Ctx<Data>) -> bool {
    // check-text: not player text, the target's id
    ctx.platform.target == "web"
}

impl Screen<Data> for Arena {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "online"
    }

    /// The four turns, Cancel to leave, and Confirm to say so.
    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(vec![
            UiAction::Up,
            UiAction::Down,
            UiAction::Left,
            UiAction::Right,
            UiAction::Confirm,
            UiAction::Cancel,
        ])
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        // Cancel answers what was on screen when it was pressed.
        let shown = self.view(in_a_page(ctx));
        if self.leaves(&shown, input) {
            self.link.leave();
            return Transition::Pop;
        }
        self.link.open();
        for turns in self.steps.update(input) {
            // The question is open: no key turns the rider meanwhile.
            let turns = if self.leaving {
                SeatInput::default()
            } else {
                turns
            };
            self.link.step(&turns);
            self.sound(ctx);
        }
        for (level, line) in self.link.take_log() {
            ctx.log(level, LogCategory::Game, line);
        }
        // The room went while the question was open: there is none to leave.
        self.leaving &= matches!(self.view(false), View::Room(_));
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let bg = ctx.palette.engine(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        match self.view(in_a_page(ctx)) {
            View::Line(line) => draw_line(ctx, line, buf),
            View::Room(room) => draw_room(ctx, &room, self.leaving, buf),
        }
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// `line` in the middle of the console, and the way back under it.
// check-text: not player text, the language file's keys
fn draw_line(ctx: &Ctx<Data>, line: Line, buf: &mut GlyphBuffer) {
    let text = match line {
        Line::Connecting => ctx.text("online.connecting").to_owned(),
        Line::Finding => ctx.text("online.finding").to_owned(),
        Line::Busy(seconds) => ctx.text_with("online.busy", &[("seconds", &seconds)]),
        Line::NewVersion { reload: true } => ctx.text("online.reload").to_owned(),
        Line::NewVersion { reload: false } => ctx.text("online.new_version").to_owned(),
        Line::Insecure => ctx.text("online.insecure").to_owned(),
        Line::Lost => ctx.text("online.lost").to_owned(),
    };
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    let middle = i32::from(buf.height()) / 2;
    print_centered(buf, middle - 1, &text, c(EngineColor::Text), bg);
    let dim = ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
    print_centered_styled(buf, middle + 1, &ctx.text_styled("online.back", &[]), dim);
}

/// The room's round under its line of wins, and over it what goes there:
/// the question to leave, the round's end, or that the player is out.
fn draw_room(ctx: &Ctx<Data>, room: &RoomView, leaving: bool, buf: &mut GlyphBuffer) {
    let palette = &ctx.palette;
    draw_wins(ctx, room, buf);
    paint(&room.scene, palette, ctx.game.images.id(crate::TILE), buf);
    if let Some(rider) = room.you.and_then(|seat| room.scene.riders.get(seat))
        && rider.riding
    {
        let size = (room.scene.cells.width(), room.scene.cells.height());
        draw_ring(ctx, cell_px(size, rider.pos), buf);
    }
    if leaving {
        let fg = palette.engine(EngineColor::Highlight);
        // check-text: not player text, the language file's keys
        let (title, help) = (ctx.text("online.leave"), "online.leave_help");
        draw_box(ctx, title, fg, help, buf);
    } else if let Some(over) = room.over {
        draw_over(ctx, over, room.you.unwrap_or(0), buf);
    } else if room.watching {
        let (fg, bg) = (EngineColor::Text, EngineColor::Panel);
        let last = i32::from(buf.height()) - 1;
        let (fg, bg) = (palette.engine(fg), palette.engine(bg));
        let text = ctx.text("online.watching");
        let width = i32::try_from(text.chars().count()).unwrap_or(0) + 2;
        let strip = Rect::new((i32::from(buf.width()) - width) / 2, last, width, 1);
        // The fill cuts the arena's pictures under the line.
        buf.fill_rect(strip, Cell::new(' ', bg, bg));
        print_centered(buf, last, text, fg, bg);
    }
}

/// A dark ring round the player's head, at `head`: a seat is any of the
/// eight, so its colour alone doesn't say which rider is theirs.
fn draw_ring(ctx: &Ctx<Data>, head: PxRect, buf: &mut GlyphBuffer) {
    const W: i32 = 2;
    let ink = ctx.palette.engine(EngineColor::Background);
    let (left, top) = (head.x - W, head.y - W);
    let (wide, tall) = (W + head.w + W, W + head.h + W);
    for side in [
        PxRect::new(left, top, wide, W),
        PxRect::new(left, head.y + head.h, wide, W),
        PxRect::new(left, top, W, tall),
        PxRect::new(head.x + head.w, top, W, tall),
    ] {
        buf.add_overlay(Overlay::new(side, ink, Draw::Under));
    }
}

/// The line over the arena: the player and their wins, each other player's,
/// then the word for the bots and theirs, every seat in its colour. Past 99
/// wins it says so, and the whole line fits the console.
fn draw_wins(ctx: &Ctx<Data>, room: &RoomView, buf: &mut GlyphBuffer) {
    let palette = &ctx.palette;
    let bg = palette.engine(EngineColor::Panel);
    let row = Rect::new(0, 0, i32::from(buf.width()), 1);
    buf.fill_rect(row, Cell::new(' ', bg, bg));
    let image = ctx.game.images.id(crate::TILE);
    let mut x = 1;
    for group in [Who::You, Who::Player, Who::Bot] {
        let seats = || (room.seats.iter().enumerate()).filter(|(_, (who, _))| *who == group);
        if group == Who::Bot && seats().next().is_some() {
            let dim = palette.engine(EngineColor::TextDim);
            x += i32::from(buf.print(x, 0, ctx.text("online.bots"), dim, bg)) + 1;
        }
        for (seat, &(_, wins)) in seats() {
            let rgb = color(palette, colors_of(seat).0);
            let (cell_w, cell_h) = CONSOLE_CELL;
            let dest = PxRect::new(x * cell_w + 1, (cell_h - TILE_PX) / 2, TILE_PX, TILE_PX);
            tile(buf, image, BLOCK_SRC, dest, rgb);
            let wins = if wins > 99 {
                ctx.text("online.many").to_owned()
            } else {
                wins.to_string()
            };
            let text = if group == Who::You {
                ctx.text_with("online.you", &[("wins", &wins)])
            } else {
                wins
            };
            x += 1 + i32::from(buf.print(x + 1, 0, &text, rgb, bg)) + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_win_is_the_players_in_their_own_seat_alone() {
        assert_eq!(ended(Some(3), Some(3)), Won::You);
        assert_eq!(ended(Some(3), Some(0)), Won::Seat(3));
        assert_eq!(ended(Some(0), None), Won::Seat(0));
        assert_eq!(ended(None, Some(3)), Won::Nobody);
    }

    /// The line over a room where every seat has `wins`, the player in
    /// seat 3, on a console wide enough to show what wouldn't fit.
    fn line_of(wins: u32) -> String {
        let game = crate::game();
        let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
        let round = (ctx.game.own).arena.clone();
        let round = crate::rules::Round::new(&round, &ctx.game.own.tuning, 1);
        let mut seats = vec![(Who::Bot, wins); Trails::SEATS];
        seats[3].0 = Who::You;
        let room = RoomView {
            scene: scene(&round),
            you: Some(3),
            seats,
            watching: false,
            over: None,
        };
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(80, 15, blank);
        draw_wins(&ctx, &room, &mut buf);
        (0..80)
            .filter_map(|x| buf.get(x, 0).map(|cell| cell.glyph))
            .collect()
    }

    #[test]
    fn the_line_of_wins_fits_the_console_however_long_the_room_ran() {
        // Every win is counted up to 99.
        let line = line_of(99);
        assert_eq!(line.matches("99").count(), Trails::SEATS, "{line}");
        assert!(!line.contains('+'), "{line}");
        let line = line_of(100);
        let fits = usize::from(crate::CONSOLE.cols);
        assert_eq!(line.matches("99+").count(), Trails::SEATS, "{line}");
        assert!(line.trim_end().chars().count() <= fits, "{line}");
    }
}
