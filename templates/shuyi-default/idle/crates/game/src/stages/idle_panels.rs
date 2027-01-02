//! The idle game: the rules ([`Apiary`]) played on panels. The engine's
//! [`PageHost`] shows one page at a time ([`page`]) beside a menu of them,
//! under a header that stays: the honey in big digits ([`big`]), and what
//! is made each second.
//!
//! [`Hub`] is the screen the title opens. It and its pages share one
//! [`Run`]: the state, the engine's [`TimedTurns`] that moves its time on
//! whatever page is shown, and the save. The time away comes from the save
//! when the game is opened, or from the engine when a laptop slept, and is
//! played in slices, so no frame waits for it.
//!
//! To add a page, give [`Hub::open`] one more `with_page`; to add something
//! to buy, add it to the rules and to a page's list ([`page::SOURCES_PAGE`]).

pub mod big;
pub mod page;
#[cfg(feature = "tools")]
mod tools;

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use rules::{Apiary, Command, SECOND, merge};
use serde::{Deserialize, Serialize};
use shuyi::core::prelude::{
    AwayFor, BigNum, SaveFormat, StateHash, TurnRules, WallTime, state_hash,
};
use shuyi::prelude::text::print_centered_styled;
use shuyi::prelude::*;
use shuyi::ui::screens::pages::{PageHost, PageLayout};
use shuyi::ui::storage::KeptSave;
use shuyi::ui::timed_turns::TimedTurns;

use crate::Data;
use crate::stages::Action;
use page::{IMPROVE_PAGE, Page, SOURCES_PAGE};

#[cfg(feature = "tools")]
pub use tools::{ENTRANTS, HubData, Keeper, MILESTONES, TRIES, Tools, playtest_plan};

/// The longest time away that counts, in seconds: eight hours. *Tunable.*
pub const LONGEST_AWAY: u64 = 8 * 60 * 60;

/// The steps between two saves: half a minute. *Tunable.*
const SAVE_EVERY: u32 = 30 * SECOND;

/// The steps of the time away in one command: ten minutes of them, which
/// the rules work out well within a frame.
const SLICE: u32 = 600 * SECOND;

/// The game's own part of its data: none, since its state is the screen's.
#[derive(Debug)]
pub struct Own;

/// Reads the game's own part from its files: there is none.
pub fn own(_: &Bundle) -> Result<Own, Vec<ContentError>> {
    Ok(Own)
}

/// The panels, as the title opens them.
pub fn first(ctx: &mut Ctx<Data>) -> Box<dyn Screen<Data>> {
    Box::new(Hub::open(ctx))
}

/// Every screen of the game but the title.
pub fn screens(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![first(ctx)]
}

/// The play since the last save, for a crash report: the state then and
/// the commands since, as RON. `None` when the panels aren't open.
pub fn crash_record(game: &Game<Data>) -> Option<String> {
    let run = game.screen::<Hub>()?.run.borrow();
    ron::to_string(&(&run.saved, run.time.record())).ok()
}

/// The tools of `game`, for the engine's `shuyi` (`cargo shuyi
/// <command>`): the engine's, with the idle game's scene and its playtest.
#[cfg(feature = "tools")]
pub fn tools(game: BasicGame<Action, crate::stages::Own>) -> Tools {
    Tools::new(game)
        .with_scene("panels", HubData::scene)
        .with_playtest(|_| playtest_plan(), TRIES)
}

/// The save: the state, and the time it still has to be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Save {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The system's time then, if the platform gave one.
    pub written: Option<WallTime>,
    /// The steps not played yet, of a time away.
    pub owed: u64,
    /// The state.
    pub apiary: Apiary,
}

impl SaveFormat for Save {
    // check-text: not player text, the format's name
    const NAME: &'static str = "{{name}}";
    const VERSION: u32 = 1;
}

/// The game as it is played, which the panels share.
#[derive(Debug)]
pub struct Run {
    /// The rules' state.
    pub apiary: Apiary,
    /// The state as it was last saved, which `time`'s record starts from.
    pub saved: Apiary,
    /// What moves the rules' time, recording each command since the save.
    pub time: TimedTurns<Apiary>,
    /// The honey made before the time away that is being played.
    before: Option<BigNum>,
    /// What the time away made, until the player does something.
    welcome: Option<BigNum>,
    /// Whether a page has the keys, not the menu of pages.
    in_page: bool,
    /// The steps since the last save.
    unsaved: u32,
    kept: KeptSave<Save>,
    /// Whether the last save was written.
    is_kept: bool,
}

/// The steps of a time away.
const fn steps(away: AwayFor) -> u64 {
    away.0 * SECOND as u64
}

impl Run {
    /// The game saved, owed the time since; or a new one.
    fn open(ctx: &Ctx<Data>) -> Self {
        // check-text: not player text, the save's key
        let mut kept = KeptSave::<Save>::new("idle");
        let save = kept.read(&ctx.storage).into_save();
        let owed = save.as_ref().map_or(0, |save| {
            save.owed + steps(ctx.away_since(save.written, LONGEST_AWAY))
        });
        let apiary = save.map_or_default(|save| save.apiary);
        let mut run = Self {
            saved: apiary.clone(),
            apiary,
            time: TimedTurns::new(Command::Advance, merge)
                .with_slice(SLICE)
                .recording(),
            before: None,
            welcome: None,
            in_page: false,
            unsaved: 0,
            kept,
            is_kept: true,
        };
        run.owe(owed);
        run
    }

    /// Owes the rules `steps` of a time away.
    fn owe(&mut self, steps: u64) {
        if steps > 0 {
            self.time.owe(steps);
            self.before.get_or_insert(self.apiary.made);
        }
    }

    /// Moves the time by one frame, whatever page is shown, and saves now
    /// and then.
    fn tick(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Action>) {
        // A laptop asleep or a hidden tab is a time away too.
        if let Some(away) = input.away() {
            self.owe(steps(away.limited_to(LONGEST_AWAY)));
        }
        let apiary = &mut self.apiary;
        self.time
            .update(input, ctx.work_time(), |command| apiary.apply(command));
        if self.time.catching_up().is_none()
            && let Some(before) = self.before.take()
        {
            let made = self.apiary.made - before;
            self.welcome = (made > BigNum::ZERO).then_some(made);
        }
        self.unsaved = self.unsaved.saturating_add(input.ticks());
        if self.unsaved >= SAVE_EVERY {
            self.save(ctx);
        }
    }

    /// Sends the rules a command of the player's. The panels offer only
    /// what the rules take; any other changes nothing.
    pub fn send(&mut self, command: Command) {
        let apiary = &mut self.apiary;
        if self
            .time
            .send(command, |command| apiary.apply(command))
            .is_ok()
        {
            self.welcome = None;
        }
    }

    /// Saves the state, with the time and what it is still owed, and starts
    /// the record again from here.
    fn save(&mut self, ctx: &mut Ctx<Data>) {
        let save = Save {
            version: Save::VERSION,
            written: ctx.wall_time(),
            owed: self.time.steps_left(),
            apiary: self.apiary.clone(),
        };
        self.is_kept = self.kept.write(&mut ctx.storage, &save).is_ok();
        self.time.take_record();
        self.saved = save.apiary;
        self.unsaved = 0;
    }

    /// The header's and the last line's data.
    pub fn view(&self) -> HubView {
        let last = match self.time.catching_up() {
            Some(owed) => LastLine::Away(owed.done.saturating_mul(100) / owed.total.max(1)),
            None if !self.is_kept => LastLine::NotSaved,
            None => match self.welcome {
                Some(made) => LastLine::Welcome(made),
                None if self.in_page => LastLine::PageHelp,
                None => LastLine::MenuHelp,
            },
        };
        HubView {
            honey: self.apiary.honey,
            rate: self.apiary.rate(),
            last,
        }
    }
}

/// What the panels show round the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubView {
    /// The honey to spend.
    pub honey: BigNum,
    /// The honey made each second.
    pub rate: BigNum,
    /// The last line.
    pub last: LastLine,
}

/// What the last line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastLine {
    /// So many percent of the time away is played.
    Away(u64),
    /// The last save failed.
    NotSaved,
    /// The time away made so much honey.
    Welcome(BigNum),
    /// The keys of the menu of pages.
    MenuHelp,
    /// The keys of a page.
    PageHelp,
}

/// Where the parts of the panels are on a console: the header's five rows,
/// the menu on the left with its Back mark at its foot, and the page
/// beside them, over the last line.
fn layout(console: ConsoleSpec) -> PageLayout {
    let (cols, rows) = (i32::from(console.cols), i32::from(console.rows));
    let page = Rect::new(MENU, TOP, cols - MENU, rows - TOP - 1);
    PageLayout::new((0, TOP), page).with_back((1, rows - 2))
}

/// The header's rows.
const TOP: i32 = 6;
/// The menu's columns.
const MENU: i32 = 14;

/// Paints the header and the last line.
fn paint(ctx: &Ctx<Data>, buf: &mut GlyphBuffer, view: &HubView) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    let honey = ctx.text_with("idle.honey", &[("honey", &view.honey)]);
    let number = big::Number::new(&honey, ctx.text("idle.unit"));
    let x = (i32::from(buf.width()) - number.width(buf)) / 2;
    let inks = (c(EngineColor::Highlight), c(EngineColor::Text));
    number.paint(buf, (x, 1), inks, bg);
    let rate = ctx.text_with("idle.rate", &[("rate", &view.rate)]);
    print_centered(buf, 4, &rate, c(EngineColor::Accent), bg);

    let (percent, made) = match view.last {
        LastLine::Away(percent) => (percent, BigNum::ZERO),
        LastLine::Welcome(made) => (0, made),
        _ => (0, BigNum::ZERO),
    };
    let (key, color) = match view.last {
        LastLine::Away(_) => ("idle.away", EngineColor::Accent),
        LastLine::NotSaved => ("idle.not_saved", EngineColor::Warning),
        LastLine::Welcome(_) => ("idle.welcome", EngineColor::Highlight),
        LastLine::MenuHelp => ("idle.help.menu", EngineColor::TextDim),
        LastLine::PageHelp => ("idle.help.page", EngineColor::TextDim),
    };
    let line = ctx.text_styled(key, &[("percent", &percent), ("honey", &made)]);
    let last = i32::from(buf.height()) - 1;
    print_centered_styled(buf, last, &line, ctx.palette.text_colors_on(c(color), bg));
}

/// The panels: the engine's host of pages, and the run they share.
pub struct Hub {
    host: PageHost<Data>,
    /// The game being played.
    pub run: Rc<RefCell<Run>>,
}

impl Hub {
    /// The panels over the game saved, or a new one.
    pub fn open(ctx: &Ctx<Data>) -> Self {
        let run = Rc::new(RefCell::new(Run::open(ctx)));
        let (shown, moved) = (Rc::clone(&run), Rc::clone(&run));
        let page = |rows| Box::new(Page::new(Rc::clone(&run), rows));
        let host = PageHost::new(layout, "idle.sources", page(SOURCES_PAGE))
            .with_page("idle.improve", page(IMPROVE_PAGE))
            .with_header(move |ctx, buf| paint(ctx, buf, &shown.borrow().view()))
            .every_frame(move |ctx, input| moved.borrow_mut().tick(ctx, input));
        Self { host, run }
    }
}

impl Screen<Data> for Hub {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "hub"
    }

    /// The menu's, and every page's.
    fn actions(&self) -> Option<Vec<Action>> {
        self.host.actions()
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Action>) -> Transition<Data> {
        let next = self.host.update(ctx, input);
        let mut run = self.run.borrow_mut();
        run.in_page = self.host.in_page();
        if matches!(next, Transition::Pop) {
            run.save(ctx);
        }
        next
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        self.host.draw(ctx, buf);
    }

    /// The rules' state, in each frame's hash in a session record.
    fn state_hash(&self) -> Option<StateHash> {
        state_hash(&self.run.borrow().apiary).ok()
    }

    /// The window closes, or the system suspends the game.
    fn stopping(&mut self, ctx: &mut Ctx<Data>) {
        self.run.borrow_mut().save(ctx);
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }
}
