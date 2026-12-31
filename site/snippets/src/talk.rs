//! Chapter 6, a talk with a log to jump back in and an auto mode that
//! waits for the voices.

use shuyi::prelude::*;
use shuyi::ui::dialogue::auto::{AutoAdvance, AutoInput, AutoTimes, VoiceClip};
use shuyi::ui::dialogue::backlog::Backlog;
use shuyi::ui::dialogue::{DialoguePlayer, Plain, Step, TextBox};

use crate::Data;

// ANCHOR: talk
/// A scene being read: its text box, the lines seen, and what moves it on
/// by itself.
pub struct Reading {
    player: DialoguePlayer<Plain>,
    text: TextBox,
    log: Backlog<DialoguePlayer<Plain>>,
    auto: AutoAdvance,
    clip: Option<VoiceClip>,
}

impl Reading {
    /// The scene `player` plays, from the line it is on.
    pub fn new(ctx: &mut Ctx<Data>, player: DialoguePlayer<Plain>) -> Self {
        let mut reading = Self {
            text: TextBox::new("", 44, 3, ctx.widths()),
            log: Backlog::new(),
            auto: AutoAdvance::new(AutoTimes::new()),
            clip: None,
            player,
        };
        reading.log.reached(&reading.player, None);
        reading.show(ctx);
        reading
    }

    /// Puts the player's line in the text box, says it, and has the voices
    /// of the next three loaded.
    fn show(&mut self, ctx: &mut Ctx<Data>) {
        let words = self.player.current().text.unwrap_or_default();
        self.text = TextBox::new(&words, 44, 3, ctx.widths());
        ctx.stop_voice();
        self.clip = None;
        if let Some(line) = self.player.line().filter(|line| ctx.has_voice(line)) {
            ctx.play_voice(line);
            self.clip = Some(VoiceClip::asked());
        }
        ctx.preload_voices(&self.player.coming_lines(3));
    }

    /// Goes back to line `i` of the log: the scene as it was there.
    pub fn go_back(&mut self, ctx: &mut Ctx<Data>, i: usize) {
        if let Some(seen) = self.log.jump(i) {
            self.player = seen.player;
            self.show(ctx);
        }
    }

    /// One frame of reading, with auto mode `on` or not.
    pub fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>, on: bool) {
        let speed = ctx.settings().text_speed.chars_per_s();
        self.text.type_on(input.dt(), speed);

        let mut page = AutoInput::new(input.dt());
        page.on = on;
        page.pressed = !input.actions.is_empty();
        page.revealed = self.text.is_revealed();
        page.last_page = self.text.is_last_page();
        page.chars = self
            .text
            .page_lines()
            .iter()
            .map(|l| l.chars().count())
            .sum();
        let line = self.player.line();
        page.sounding = line.is_some_and(|line| ctx.voice_playing() == Some(line));
        page.clip = self.clip.as_mut();

        let goes_on = self.auto.step(page) || input.actions.contains(&UiAction::Confirm);
        if goes_on && self.text.confirm() == Step::Done {
            self.player.advance();
            if !self.player.is_finished() {
                self.log.reached(&self.player, None);
                self.show(ctx);
            }
        }
    }
}
// ANCHOR_END: talk

#[cfg(test)]
mod tests {
    use shuyi::assets::dialogue::{NoDirective, Present, parse_dlg};

    use super::*;
    use crate::game;

    const RAIN: &str = "@scene rain\n> Rain.\n> Thunder.\n> Quiet.\n@end\n";

    fn text(reading: &Reading) -> String {
        reading.player.current().text.unwrap_or_default().into()
    }

    #[test]
    fn a_talk_reads_on_by_itself_and_goes_back_in_its_log() {
        let (scenes, _) = parse_dlg::<NoDirective>("rain.dlg", RAIN);
        let player = DialoguePlayer::new(&scenes[0].scene, Plain, &Present::Everyone);
        let mut h = game().harness();
        let ctx = h.ctx_mut();
        let mut reading = Reading::new(ctx, player);
        let idle = FrameInput::new(vec![], 0.25, vec![]);

        for _ in 0..40 {
            reading.update(ctx, &idle, false);
        }
        assert_eq!(text(&reading), "Rain.", "auto is off");
        for _ in 0..40 {
            reading.update(ctx, &idle, true);
        }
        assert!(reading.player.is_finished());
        assert_eq!(reading.log.seen().len(), 3);

        reading.go_back(ctx, 0);
        assert_eq!(text(&reading), "Rain.");
        assert_eq!((reading.log.at(), reading.log.latest()), (0, 2));
    }
}
