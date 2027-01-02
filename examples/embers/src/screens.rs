//! The game's screens: the [`Title`], and the [`Fire`], which moves the
//! rules' time through the engine's [`TimedTurns`], sends them what the
//! player buys from a [`Menu`], and keeps the save. Tests of what happened
//! read the rules' state.

use std::any::Any;

use serde::{Deserialize, Serialize};
use shuyi::core::prelude::{
    AwayFor, BigNum, SaveFormat, StateHash, TurnRules, WallTime, state_hash,
};
use shuyi::prelude::text::print_centered_styled;
use shuyi::prelude::*;
use shuyi::ui::storage::KeptSave;
use shuyi::ui::text::ToArg;
use shuyi::ui::timed_turns::TimedTurns;
use shuyi::ui::widgets::menu::{Menu, MenuEvent, MenuItem, glyph};

use crate::Data;
use crate::rules::{Command, Hearth, MAKERS, Maker, SECOND, merge};

/// Every screen the game can show.
pub fn every(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![Box::new(Title), Box::new(Fire::open(ctx))]
}

/// The title: the game's name, what it is, and its two keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Title;

impl Screen<Data> for Title {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "title"
    }

    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(vec![UiAction::Confirm, UiAction::Cancel])
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        if ctx.platform.can_quit() && input.actions.contains(&UiAction::Cancel) {
            return Transition::Quit;
        }
        if input.actions.contains(&UiAction::Confirm) {
            return Transition::Push(Box::new(Fire::open(ctx)));
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let c = |e| ctx.palette.engine(e);
        let bg = c(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        let (name, subtitle) = (ctx.text("title.name"), ctx.text("title.subtitle"));
        print_centered(buf, 4, name, c(EngineColor::Highlight), bg);
        print_centered(buf, 6, subtitle, c(EngineColor::TextDim), bg);
        let colors = ctx.palette.text_colors_on(c(EngineColor::Text), bg);
        print_centered_styled(buf, 9, &ctx.text_styled("title.play", &[]), colors);
        if ctx.platform.can_quit() {
            let colors = ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
            print_centered_styled(buf, LAST, &ctx.text_styled("title.help", &[]), colors);
        }
    }
}

/// The console's last row.
const LAST: i32 = 14;

/// The longest time away that counts, in seconds: eight hours.
pub const LONGEST_AWAY: u64 = 8 * 60 * 60;

/// The steps between two saves: half a minute.
const SAVE_EVERY: u32 = 30 * SECOND;

/// The steps of the time away in one command: ten minutes of them, which
/// the rules work out well within a frame.
const SLICE: u32 = 600 * SECOND;

/// The save: the fire, and the time it still has to be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Save {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The system's time then, if the platform gave one.
    pub written: Option<WallTime>,
    /// The steps not played yet, of a time away.
    pub owed: u64,
    /// The fire.
    pub hearth: Hearth,
}

impl SaveFormat for Save {
    // check-text: not player text, the format's name
    const NAME: &'static str = "Embers";
    const VERSION: u32 = 1;
}

/// The fire, burning.
#[derive(Debug)]
pub struct Fire {
    /// The rules' state.
    pub hearth: Hearth,
    /// The fire as it was last saved, which `time`'s record starts from.
    pub saved: Hearth,
    /// What moves the rules' time, recording each command since the save.
    pub time: TimedTurns<Hearth>,
    /// Which row of the menu has the focus.
    focus: usize,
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

impl Fire {
    /// The fire saved, owed the time since; or a cold one.
    pub fn open(ctx: &Ctx<Data>) -> Self {
        // check-text: not player text, the save's key
        let mut kept = KeptSave::<Save>::new("embers");
        let save = kept.read(&ctx.storage).into_save();
        let mut time = TimedTurns::new(Command::Advance, merge)
            .with_slice(SLICE)
            .recording();
        if let Some(save) = &save {
            time.owe(save.owed + steps(ctx.away_since(save.written, LONGEST_AWAY)));
        }
        let hearth = save.map(|save| save.hearth).unwrap_or_default();
        Self {
            saved: hearth.clone(),
            hearth,
            time,
            focus: 0,
            unsaved: 0,
            kept,
            is_kept: true,
        }
    }

    /// Saves the fire, with the time and what it is still owed, and starts
    /// the record again from here.
    fn save(&mut self, ctx: &mut Ctx<Data>) {
        let save = Save {
            version: Save::VERSION,
            written: ctx.wall_time(),
            owed: self.time.steps_left(),
            hearth: self.hearth.clone(),
        };
        self.is_kept = self.kept.write(&mut ctx.storage, &save).is_ok();
        self.time.take_record();
        self.saved = save.hearth;
        self.unsaved = 0;
    }

    /// The menu: a row for each command of the player's, greyed out while
    /// the rules refuse it.
    pub fn menu(&self, ctx: &Ctx<Data>) -> Menu<Command> {
        let hearth = &self.hearth;
        let row = |key: &str, command| {
            MenuItem::keyed(key)
                .with_value(command)
                .with_enabled(hearth.check(&command).is_ok())
                .with_note(ctx.text(&format!("{key}.note")))
        };
        let mut rows = vec![row("fire.stoke", Command::Stoke)];
        for (maker, count) in MAKERS.into_iter().zip(hearth.count) {
            let key = match maker {
                Maker::Match => "fire.match",
                Maker::Campfire => "fire.campfire",
                Maker::Kiln => "fire.kiln",
                Maker::Furnace => "fire.furnace",
            };
            let row = row(key, Command::Buy(maker)).with_arg("count", count);
            rows.push(row.with_arg("price", hearth.price(maker)));
        }
        let bellows = row("fire.bellows", Command::Bellows).with_arg("count", hearth.bellows);
        rows.push(bellows.with_arg("price", hearth.bellows_price()));
        rows.push(row("fire.bank", Command::Bank).with_arg("gain", hearth.gain()));
        Menu::new(rows).browsing_disabled().focused(self.focus)
    }

    /// How much of the time away is played, in percent, while some isn't.
    fn caught_up(&self) -> Option<u64> {
        let owed = self.time.catching_up()?;
        Some(owed.done.saturating_mul(100) / owed.total.max(1))
    }
}

impl Screen<Data> for Fire {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "fire"
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(Menu::<Command>::ACTIONS.to_vec())
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        // A laptop asleep or a hidden tab is a time away too.
        if let Some(away) = input.away() {
            self.time.owe(steps(away.limited_to(LONGEST_AWAY)));
        }
        let hearth = &mut self.hearth;
        self.time
            .update(input, ctx.work_time(), |command| hearth.apply(command));
        self.unsaved = self.unsaved.saturating_add(input.ticks());

        // The keys, then the pointer. What one buys, the next can't spend.
        for action in input.actions.iter().map(Some).chain([None]) {
            let mut menu = self.menu(ctx);
            let event = match action {
                Some(&action) => menu.handle(action),
                None => menu.point(input.pointer()),
            };
            self.focus = menu.focus();
            match event {
                Some(MenuEvent::Chosen(command)) => {
                    let hearth = &mut self.hearth;
                    // The menu offers only what the rules take.
                    let _ = self.time.send(command, |command| hearth.apply(command));
                    if command == Command::Bank {
                        self.save(ctx);
                    }
                }
                Some(MenuEvent::Cancelled) => {
                    self.save(ctx);
                    return Transition::Pop;
                }
                None => {}
            }
        }
        if self.unsaved >= SAVE_EVERY {
            self.save(ctx);
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let c = |e| ctx.palette.engine(e);
        let bg = c(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        let hearth = &self.hearth;
        let say = |key: &str, name: &str, value: BigNum| ctx.text_with(key, &[(name, &value)]);
        let embers = say("fire.embers", "embers", hearth.embers);
        print_centered(buf, 0, &embers, c(EngineColor::Highlight), bg);
        let rate = say("fire.rate", "rate", hearth.rate());
        let coals = say("fire.coals", "coals", hearth.coals);
        let line = format!("{rate} · {coals}");
        print_centered(buf, 1, &line, c(EngineColor::Text), bg);

        let view = self.menu(ctx).view();
        let (width, _) = glyph::size(ctx, &view);
        let x = (i32::from(buf.width()) - width) / 2;
        glyph::paint(ctx, &view, buf, x, 2);

        let percent = self.caught_up();
        let (key, color) = match percent {
            Some(_) => ("fire.away", EngineColor::Accent),
            None if !self.is_kept => ("fire.not_saved", EngineColor::Warning),
            None => ("fire.help", EngineColor::TextDim),
        };
        let percent = percent.unwrap_or_default();
        let args: [(&str, &dyn ToArg); 1] = [("percent", &percent)];
        let colors = ctx.palette.text_colors_on(c(color), bg);
        print_centered_styled(buf, LAST, &ctx.text_styled(key, &args), colors);
    }

    /// The rules' state, in each frame's hash in a session record.
    fn state_hash(&self) -> Option<StateHash> {
        state_hash(&self.hearth).ok()
    }

    /// The window closes, or the system suspends the game.
    fn stopping(&mut self, ctx: &mut Ctx<Data>) {
        self.save(ctx);
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }
}
