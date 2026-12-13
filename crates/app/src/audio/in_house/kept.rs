//! What the mixer's queue refused, kept to be sent once it has room (ticket 3371).
//!
//! The queue fills only while no callback drains it: before a device's first
//! callback, or while the output is held. A stop, a pause or a resume lost then
//! would leave a sound playing that the game stopped, or a voice in a state the
//! player no longer says, and nothing would send it again. So a refused command
//! waits here, in order, and goes before anything sent after it.
//!
//! What waits stays small, as only the last word for a voice matters:
//!
//! - a stop makes what waited for its voice moot, and nothing after it counts;
//! - a pause or a resume takes the place of one that waited for its voice;
//! - a volume change takes the place of one that waited for its voice.
//!
//! Past [`KEPT`], the oldest volume change goes, then the oldest pause or resume:
//! never a stop.

use std::collections::VecDeque;

use shuyi_sound::mix::Full;

/// The most commands kept, stops apart: a voice's pause or resume and its volume.
pub(super) const KEPT: usize = super::VOICES * 2;

/// A command of the backend's to a voice that a full queue may refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kept<V> {
    Stop(V),
    Pause(V),
    Resume(V),
    /// A volume, reached over a ramp of milliseconds.
    Fade(V, u16, u64),
}

impl<V: Copy + Eq> Kept<V> {
    const fn voice(&self) -> V {
        match *self {
            Self::Stop(voice)
            | Self::Pause(voice)
            | Self::Resume(voice)
            | Self::Fade(voice, ..) => voice,
        }
    }

    /// Whether `self` and `other` set the same thing of the same voice, so that the
    /// later one is all that counts.
    fn replaces(&self, other: &Self) -> bool {
        self.voice() == other.voice()
            && matches!(
                (self, other),
                (Self::Stop(_), _)
                    | (
                        Self::Pause(_) | Self::Resume(_),
                        Self::Pause(_) | Self::Resume(_)
                    )
                    | (Self::Fade(..), Self::Fade(..))
            )
    }
}

/// The commands kept, oldest first, and the most there were at once.
#[derive(Debug)]
pub(super) struct Queue<V> {
    waiting: VecDeque<Kept<V>>,
    /// Every command that was kept, for the probe.
    #[cfg_attr(
        not(any(test, all(feature = "sound-probe", not(target_arch = "wasm32")))),
        allow(dead_code)
    )]
    pub(super) kept: u32,
    /// The most kept at once, for the probe.
    #[cfg_attr(
        not(any(test, all(feature = "sound-probe", not(target_arch = "wasm32")))),
        allow(dead_code)
    )]
    pub(super) most: usize,
}

impl<V> Default for Queue<V> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            kept: 0,
            most: 0,
        }
    }
}

impl<V: Copy + Eq> Queue<V> {
    /// Sends what waits, oldest first, until `send` refuses one: whether nothing
    /// waits now.
    pub(super) fn flush(&mut self, mut send: impl FnMut(Kept<V>) -> Result<(), Full>) -> bool {
        while let Some(command) = self.waiting.front() {
            if send(*command).is_err() {
                return false;
            }
            self.waiting.pop_front();
        }
        true
    }

    /// Sends `command` after what waits, or keeps it if the queue refuses it, or
    /// anything before it is still waiting: nothing overtakes what was kept.
    pub(super) fn send(
        &mut self,
        command: Kept<V>,
        mut send: impl FnMut(Kept<V>) -> Result<(), Full>,
    ) {
        if !(self.flush(&mut send) && send(command).is_ok()) {
            self.keep(command);
        }
    }

    /// Keeps `command`, last.
    fn keep(&mut self, command: Kept<V>) {
        let voice = command.voice();
        let stopped = self
            .waiting
            .iter()
            .any(|kept| matches!(kept, Kept::Stop(v) if *v == voice));
        if stopped {
            // The voice will be stopped: whatever follows does nothing.
            return;
        }
        self.waiting.retain(|kept| !command.replaces(kept));
        let stops = self
            .waiting
            .iter()
            .filter(|kept| matches!(kept, Kept::Stop(_)))
            .count();
        if self.waiting.len() - stops >= KEPT && !matches!(command, Kept::Stop(_)) {
            let fade = self
                .waiting
                .iter()
                .position(|kept| matches!(kept, Kept::Fade(..)));
            let other = || {
                self.waiting
                    .iter()
                    .position(|kept| !matches!(kept, Kept::Stop(_)))
            };
            if let Some(oldest) = fade.or_else(other) {
                self.waiting.remove(oldest);
            }
        }
        self.waiting.push_back(command);
        self.kept = self.kept.saturating_add(1);
        self.most = self.most.max(self.waiting.len());
    }

    /// How many wait.
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.waiting.len()
    }

    /// What waits, oldest first.
    #[cfg(test)]
    pub(super) fn waiting(&self) -> Vec<Kept<V>> {
        self.waiting.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A queue of `room` commands, as the mixer's refuses past it.
    struct Room {
        room: usize,
        sent: Vec<Kept<u32>>,
    }

    impl Room {
        fn new(room: usize) -> Self {
            Self {
                room,
                sent: Vec::new(),
            }
        }

        fn take(&mut self, command: Kept<u32>) -> Result<(), Full> {
            if self.sent.len() < self.room {
                self.sent.push(command);
                Ok(())
            } else {
                Err(Full)
            }
        }
    }

    fn send(queue: &mut Queue<u32>, room: &mut Room, command: Kept<u32>) {
        queue.send(command, |c| room.take(c));
    }

    #[test]
    fn with_room_a_command_goes_at_once_and_nothing_is_kept() {
        let (mut queue, mut room) = (Queue::default(), Room::new(4));
        send(&mut queue, &mut room, Kept::Stop(1));
        assert_eq!(room.sent, [Kept::Stop(1)]);
        assert_eq!((queue.len(), queue.kept, queue.most), (0, 0, 0));
    }

    #[test]
    fn what_was_refused_goes_first_in_order_once_there_is_room() {
        let (mut queue, mut room) = (Queue::default(), Room::new(0));
        send(&mut queue, &mut room, Kept::Stop(1));
        send(&mut queue, &mut room, Kept::Pause(2));
        send(&mut queue, &mut room, Kept::Resume(3));
        assert_eq!(room.sent.len(), 0, "nothing had room");
        assert_eq!((queue.kept, queue.most), (3, 3));
        // Room for one: the oldest goes, and the later ones still wait.
        room.room = 1;
        assert!(!queue.flush(|c| room.take(c)));
        assert_eq!(room.sent, [Kept::Stop(1)]);
        // A command sent now waits behind them, never overtaking them.
        room.room = 3;
        send(&mut queue, &mut room, Kept::Fade(4, 0, 8));
        assert_eq!(room.sent, [Kept::Stop(1), Kept::Pause(2), Kept::Resume(3)]);
        assert_eq!(queue.waiting(), [Kept::Fade(4, 0, 8)]);
        room.room = 4;
        assert!(queue.flush(|c| room.take(c)));
        assert_eq!(room.sent[3], Kept::Fade(4, 0, 8));
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn a_later_volume_for_a_voice_takes_the_place_of_the_kept_one() {
        let (mut queue, mut room) = (Queue::default(), Room::new(0));
        send(&mut queue, &mut room, Kept::Fade(1, 100, 8));
        send(&mut queue, &mut room, Kept::Fade(2, 200, 8));
        send(&mut queue, &mut room, Kept::Fade(1, 300, 8));
        assert_eq!(
            queue.waiting(),
            [Kept::Fade(2, 200, 8), Kept::Fade(1, 300, 8)]
        );
    }

    #[test]
    fn a_later_pause_or_resume_for_a_voice_takes_the_place_of_the_kept_one() {
        let (mut queue, mut room) = (Queue::default(), Room::new(0));
        send(&mut queue, &mut room, Kept::Pause(1));
        send(&mut queue, &mut room, Kept::Fade(1, 100, 8));
        send(&mut queue, &mut room, Kept::Resume(1));
        assert_eq!(queue.waiting(), [Kept::Fade(1, 100, 8), Kept::Resume(1)]);
        send(&mut queue, &mut room, Kept::Pause(1));
        assert_eq!(queue.waiting(), [Kept::Fade(1, 100, 8), Kept::Pause(1)]);
    }

    #[test]
    fn a_stop_ends_what_waited_for_its_voice_and_what_follows_it() {
        let (mut queue, mut room) = (Queue::default(), Room::new(0));
        send(&mut queue, &mut room, Kept::Pause(1));
        send(&mut queue, &mut room, Kept::Fade(2, 100, 8));
        send(&mut queue, &mut room, Kept::Fade(1, 100, 8));
        send(&mut queue, &mut room, Kept::Stop(1));
        assert_eq!(queue.waiting(), [Kept::Fade(2, 100, 8), Kept::Stop(1)]);
        send(&mut queue, &mut room, Kept::Resume(1));
        send(&mut queue, &mut room, Kept::Stop(1));
        assert_eq!(queue.waiting(), [Kept::Fade(2, 100, 8), Kept::Stop(1)]);
        assert_eq!(queue.kept, 4, "what followed the stop was never kept");
    }

    #[test]
    fn past_the_bound_the_oldest_volume_goes_then_a_pause_and_never_a_stop() {
        let (mut queue, mut room) = (Queue::default(), Room::new(0));
        let voices = u32::try_from(KEPT).unwrap_or(0);
        for voice in 0..voices {
            send(&mut queue, &mut room, Kept::Stop(1000 + voice));
        }
        send(&mut queue, &mut room, Kept::Fade(0, 1, 8));
        for voice in 1..voices {
            send(&mut queue, &mut room, Kept::Pause(voice));
        }
        assert_eq!(queue.len(), KEPT * 2, "at the bound, stops apart");
        // One more: the volume change goes, the oldest kept but a stop.
        send(&mut queue, &mut room, Kept::Pause(voices));
        assert_eq!(queue.len(), KEPT * 2);
        assert!(!queue.waiting().contains(&Kept::Fade(0, 1, 8)));
        // With no volume change left, the oldest pause goes.
        send(&mut queue, &mut room, Kept::Pause(voices + 1));
        assert!(!queue.waiting().contains(&Kept::Pause(1)));
        assert!(queue.waiting().contains(&Kept::Pause(2)));
        // A stop is never what goes, nor turned away.
        send(&mut queue, &mut room, Kept::Stop(voices + 2));
        assert_eq!(queue.len(), KEPT * 2 + 1);
        let stops = queue
            .waiting()
            .iter()
            .filter(|kept| matches!(kept, Kept::Stop(_)))
            .count();
        assert_eq!(stops, KEPT + 1);
        assert_eq!(queue.most, KEPT * 2 + 1);
    }
}
