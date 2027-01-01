//! What a dialogue log remembers ([`Backlog`]): every line the player has
//! seen, with the scene as it was on it, and which one is on screen. It
//! draws nothing: the dialogue screen tells it what happens, its log lists
//! [`seen`](Backlog::seen), and a [`jump`](Backlog::jump) gives back the
//! scene to show.

use crate::prelude::*;

use shuyi_assets::dialogue::MusicLine;

/// A line the player has seen: a text box, or a reply they picked.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Seen<P> {
    /// The scene as it was there: on that text box or, for a reply, at the
    /// choice, before the reply was picked.
    pub player: P,
    /// For a reply, the one picked (its index in the choice's options).
    pub reply: Option<usize>,
    /// The music playing there, if the scene had set any yet.
    pub music: Option<MusicLine>,
}

/// The lines seen in a scene, oldest first, and which one is on screen.
///
/// `P` is what plays the scene: a
/// [`DialoguePlayer`](super::DialoguePlayer), or a game's own type around
/// one. A copy of it is kept at each line.
///
/// After a jump back, the lines past the one on screen stay, so the player
/// can jump forward to them, except from the first reply on: a reply is
/// asked again. So no reply is ever past the line on screen, and reading on
/// goes through the lines already kept, in order, before it adds new ones.
///
/// ```
/// use shuyi_assets::dialogue::{NoDirective, Present, parse_dlg};
/// use shuyi_ui::dialogue::{DialoguePlayer, Plain, backlog::Backlog};
///
/// let file = "@scene gate\n> Rain.\n> Thunder.\n@end\n";
/// let (scenes, _) = parse_dlg::<NoDirective>("gate.dlg", file);
/// let mut player = DialoguePlayer::new(&scenes[0].scene, Plain, &Present::Everyone);
///
/// let mut log = Backlog::new();
/// log.reached(&player, None);
/// player.advance();
/// log.reached(&player, None);
///
/// player = log.jump(0).expect("two lines are kept").player;
/// assert_eq!(player.current().text.as_deref(), Some("Rain."));
/// assert_eq!((log.at(), log.latest()), (0, 1));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Backlog<P: Clone> {
    seen: Vec<Seen<P>>,
    /// Index in `seen` of the line on screen (0 while there is none).
    at: usize,
}

impl<P: Clone> Default for Backlog<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P: Clone> Backlog<P> {
    /// Nothing seen yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            seen: Vec::new(),
            at: 0,
        }
    }

    /// Every line kept, oldest first.
    pub fn seen(&self) -> &[Seen<P>] {
        &self.seen
    }

    /// Whether no line is kept.
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }

    /// The index in [`seen`](Self::seen) of the line on screen (0 while
    /// there is none).
    pub fn at(&self) -> usize {
        self.at
    }

    /// The index in [`seen`](Self::seen) of the furthest line (0 while
    /// there is none).
    pub fn latest(&self) -> usize {
        self.seen.len().saturating_sub(1)
    }

    /// `player` shows its next text box, with `music` playing. After a jump
    /// back it is the next line already kept, else a new one. Not for a
    /// choice that opens: the line it answers is kept already.
    pub fn reached(&mut self, player: &P, music: Option<MusicLine>) {
        if self.at < self.latest() {
            self.at += 1;
        } else {
            self.push(player, None, music);
        }
    }

    /// The player picks reply `option` of the choice open in `player`, with
    /// `music` playing. Call it before the reply is played
    /// ([`DialoguePlayer::choose`](super::DialoguePlayer::choose)). The
    /// lines kept past the one on screen all come before the choice, so
    /// they stay (a skip to the choice passed them).
    pub fn replied(&mut self, player: &P, option: usize, music: Option<MusicLine>) {
        self.push(player, Some(option), music);
    }

    /// Goes to line `i` and returns what to show there, or `None`, changing
    /// nothing, if there is no such line. The lines from the first reply on,
    /// `i` or past it, are forgotten: that reply is asked again. Going to a
    /// reply shows its open choice, so the line on screen is the one it
    /// answers.
    pub fn jump(&mut self, i: usize) -> Option<Seen<P>> {
        let target = self.seen.get(i)?.clone();
        let reply = self.seen.iter().skip(i).position(|s| s.reply.is_some());
        if let Some(past) = reply {
            self.seen.truncate(i + past);
        }
        self.at = i.min(self.latest());
        Some(target)
    }

    fn push(&mut self, player: &P, reply: Option<usize>, music: Option<MusicLine>) {
        self.seen.push(Seen {
            player: player.clone(),
            reply,
            music,
        });
        self.at = self.latest();
    }
}

#[cfg(test)]
mod tests;
