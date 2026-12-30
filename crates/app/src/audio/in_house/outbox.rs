//! The one way to the audio thread, which keeps what it has no room for.
//!
//! The mixer's queue of commands and the boxes of jobs drain only while the output
//! calls back: not before a device's first callback, nor while the output is held.
//! What they refuse then is what the game asked, and nothing would ask it again. So
//! every hand-off goes through here: a command to a voice, a play, a job. What is
//! refused waits, in the order it was asked, and [`Outbox::flush`] stops at the first
//! refusal, so that nothing overtakes what waits: a play finds its sound, a stop the
//! voice it ends. The [`Remote`] that sends and the boxes' [`HandTo`] are this
//! module's own, so a new hand-off can't go round it.
//!
//! **One thing goes ahead: a stream taken out of its slot** ([`Job::Take`]). Its voice
//! is over, so nothing that waits is about it, and a track's start may be waiting for
//! the very slot it empties.
//!
//! **What waits is bounded**, as each item holds a place reserved on this side or
//! takes the place of an earlier one:
//!
//! - a play or a track's start has a voice, and a stop of one drops it;
//! - a stop makes what waited for its voice moot, and nothing after it counts; a pause
//!   or a resume takes the place of one that waited, a volume change that of another;
//! - a command whose voice is over goes when the voice's place is given again;
//! - a sound has its place in the bank, and its removal drops it if it waits still.

use std::collections::VecDeque;

use shuyi_sound::Source;
use shuyi_sound::mix::queue::{Playable, Remote};
use shuyi_sound::mix::{Full, Params, SoundId, StreamId, VoiceId};
use shuyi_sound_out::HandTo;

use super::{JOBS, Job, SOUNDS, STREAMS, VOICES};

/// The most commands that wait: a voice's pause or resume and its volume, or its stop.
const KEPT: usize = VOICES * 2;
/// The most that waits: the plays and the tracks' starts, the sounds and their
/// removals, the streams and their takes, the mixer itself, and the commands.
pub(super) const MOST: usize = VOICES + SOUNDS + STREAMS + 1 + KEPT;

/// A command to a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Command {
    Stop(VoiceId),
    Pause(VoiceId),
    Resume(VoiceId),
    /// A volume, reached over a ramp of milliseconds.
    Fade(VoiceId, u16, u64),
}

impl Command {
    const fn voice(self) -> VoiceId {
        match self {
            Self::Stop(voice)
            | Self::Pause(voice)
            | Self::Resume(voice)
            | Self::Fade(voice, ..) => voice,
        }
    }

    /// Whether `self` and `other` set the same thing of the same voice, so that the
    /// later one is all that counts.
    fn replaces(self, other: Self) -> bool {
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

/// A hand-off to the audio thread.
enum Item {
    Command(Command),
    /// The play of a reserved voice.
    Play(VoiceId, Playable, Params),
    /// A track's start: its stream, which takes the first slot free once its turn
    /// comes, and the play of its reserved voice.
    Track(VoiceId, Box<dyn Source + Send>, Params),
    Job(Box<Job>),
}

impl Item {
    /// The voice it is about, if it is about one.
    fn voice(&self) -> Option<VoiceId> {
        match self {
            Self::Command(command) => Some(command.voice()),
            Self::Play(voice, ..) | Self::Track(voice, ..) => Some(*voice),
            Self::Job(_) => None,
        }
    }

    fn is_job(&self, wanted: impl FnOnce(&Job) -> bool) -> bool {
        matches!(self, Self::Job(job) if wanted(job))
    }
}

/// What [`Outbox::waiting`] says with nothing waiting.
#[cfg(test)]
pub(super) const NOTHING: [&str; 0] = [];

/// What goes to the audio thread, and what waits for room there, oldest first.
pub(super) struct Outbox {
    remote: Remote,
    jobs: HandTo<Job>,
    /// How many boxes are away.
    away: usize,
    waiting: VecDeque<Item>,
    /// The slot each track's stream was given, until it is taken out.
    slots: Vec<(VoiceId, StreamId)>,
    /// Everything that was kept, for the probe.
    kept: u32,
    /// The most kept at once, for the probe.
    most: usize,
}

impl Outbox {
    pub(super) fn new(remote: Remote, jobs: HandTo<Job>) -> Self {
        Self {
            remote,
            jobs,
            away: 0,
            waiting: VecDeque::with_capacity(MOST),
            slots: Vec::with_capacity(STREAMS),
            kept: 0,
            most: 0,
        }
    }

    /// Sends what waits, oldest first, until the audio thread has no room for one.
    pub(super) fn flush(&mut self) {
        while let Some(item) = self.waiting.pop_front() {
            if let Err(refused) = self.deliver(item) {
                self.waiting.push_front(refused);
                return;
            }
        }
    }

    /// Hands `item` over, or gives it back where there is no room for it.
    fn deliver(&mut self, item: Item) -> Result<(), Item> {
        let remote = &mut self.remote;
        match item {
            Item::Command(command) => match command {
                Command::Stop(voice) => remote.stop(voice),
                Command::Pause(voice) => remote.pause(voice),
                Command::Resume(voice) => remote.resume(voice),
                Command::Fade(voice, volume, millis) => remote.fade_to(voice, volume, millis),
            }
            .map_err(|Full| item),
            Item::Play(voice, what, params) => remote
                .play_reserved(voice, what, params)
                .map_err(|Full| item),
            Item::Track(voice, feed, params) => {
                let Ok(stream) = remote.reserve_stream() else {
                    return Err(Item::Track(voice, feed, params));
                };
                // The two go next, the stream first.
                self.slots.push((voice, stream));
                let play = Item::Play(voice, Playable::Stream(stream), params);
                self.waiting.push_front(play);
                let job = Box::new(Job::Stream(stream, Some(feed)));
                self.waiting.push_front(Item::Job(job));
                Ok(())
            }
            // As many as may come back at once, so that the callback always has room to
            // send one back.
            Item::Job(job) if self.away >= JOBS => Err(Item::Job(job)),
            Item::Job(job) => {
                self.jobs.send(job).map_err(Item::Job)?;
                self.away += 1;
                Ok(())
            }
        }
    }

    /// Sends `item` after what waits, or keeps it.
    fn put(&mut self, item: Item) {
        self.waiting.push_back(item);
        self.flush();
        // The last: it went only if everything did.
        self.count(!self.waiting.is_empty());
    }

    /// Counts what was just handed over, if it was `kept`.
    fn count(&mut self, kept: bool) {
        self.kept = self.kept.saturating_add(u32::from(kept));
        self.most = self.most.max(self.waiting.len());
    }

    /// Sends `command` after what waits, or keeps it. One to a voice that is over, or
    /// whose stop waits, does nothing.
    pub(super) fn send(&mut self, command: Command) {
        let voice = command.voice();
        let stopped = |item: &Item| matches!(item, Item::Command(Command::Stop(v)) if *v == voice);
        if !self.remote.is_playing(voice) || self.waiting.iter().any(stopped) {
            return;
        }
        if matches!(command, Command::Stop(_)) && self.drop_play(voice) {
            return;
        }
        self.waiting
            .retain(|item| !matches!(item, Item::Command(kept) if command.replaces(*kept)));
        self.put(Item::Command(command));
    }

    /// Drops the play of `voice` with all that waits for it, if the play waits, and
    /// frees the voice: whether it did.
    fn drop_play(&mut self, voice: VoiceId) -> bool {
        let play =
            |item: &Item| matches!(item, Item::Play(v, ..) | Item::Track(v, ..) if *v == voice);
        if !self.waiting.iter().any(play) {
            return false;
        }
        self.waiting.retain(|item| item.voice() != Some(voice));
        self.remote.release_voice(voice);
        // Its stream may wait too, its slot named: a stream that went is taken out as
        // any other is, at `end_track`.
        if let Some(at) = self.slots.iter().position(|(v, _)| *v == voice) {
            let stream = self.slots[at].1;
            if self.drop_job(|job| matches!(job, Job::Stream(id, _) if *id == stream)) {
                self.slots.swap_remove(at);
                self.remote.release_stream(stream);
            }
        }
        true
    }

    /// Drops the first job that waits and is `wanted`: whether there was one.
    fn drop_job(&mut self, wanted: impl Fn(&Job) -> bool) -> bool {
        let at = self.waiting.iter().position(|item| item.is_job(&wanted));
        at.and_then(|at| self.waiting.remove(at)).is_some()
    }

    /// Sends the play of `voice`, which was reserved, after what waits, or keeps it.
    pub(super) fn play(&mut self, voice: VoiceId, sound: SoundId, params: Params) {
        self.put(Item::Play(voice, Playable::Sound(sound), params));
    }

    /// Starts a track on `voice`, which was reserved, after what waits: `feed` in the
    /// first slot free. The caller sees that one will be: that fewer tracks than there
    /// are slots go on playing.
    pub(super) fn start_track(
        &mut self,
        voice: VoiceId,
        feed: Box<dyn Source + Send>,
        params: Params,
    ) {
        self.put(Item::Track(voice, feed, params));
    }

    /// Takes the stream of `voice`, which is over, out of its slot, ahead of what
    /// waits. A track dropped before it had a slot has none to empty.
    pub(super) fn end_track(&mut self, voice: VoiceId) {
        let Some(at) = self.slots.iter().position(|(v, _)| *v == voice) else {
            return;
        };
        let (_, stream) = self.slots.swap_remove(at);
        let take = |item: &Item| item.is_job(|job| matches!(job, Job::Take(..)));
        let after = self.waiting.iter().take_while(|item| take(item)).count();
        let job = Item::Job(Box::new(Job::Take(stream, None)));
        self.waiting.insert(after, job);
        self.flush();
        self.count(self.waiting.front().is_some_and(take));
    }

    /// Hands `job` over after what waits, or keeps it. The removal of a sound that
    /// waits still drops the sound.
    pub(super) fn give(&mut self, job: Job) {
        if let Job::Unsound(gone, _) = job
            && self.drop_job(|job| matches!(job, Job::Sound(id, _) if *id == gone))
        {
            self.remote.release_sound(gone);
            return;
        }
        self.put(Item::Job(Box::new(job)));
    }

    /// A box came back, `job` done.
    pub(super) fn came_back(&mut self, job: &Job) {
        self.away = self.away.saturating_sub(1);
        self.done(job);
    }

    /// Frees the place `job` emptied, now that the mixer has.
    pub(super) fn done(&mut self, job: &Job) {
        match *job {
            Job::Take(stream, _) => self.remote.release_stream(stream),
            Job::Unsound(sound, _) => self.remote.release_sound(sound),
            Job::Start(_) | Job::Sound(..) | Job::Stream(..) => {}
        }
    }

    /// A voice for a play, or [`Full`] with every voice busy.
    pub(super) fn reserve_voice(&mut self) -> Result<VoiceId, Full> {
        let voice = self.remote.reserve_voice()?;
        // The voice that had its place is over, and so is what waits for it.
        let remote = &mut self.remote;
        self.waiting.retain(|item| match item {
            Item::Command(command) => remote.is_playing(command.voice()),
            _ => true,
        });
        Ok(voice)
    }

    /// A place in the bank, or [`Full`].
    pub(super) fn reserve_sound(&mut self) -> Result<SoundId, Full> {
        self.remote.reserve_sound()
    }

    /// Whether `voice` is playing, or will once its play has gone.
    pub(super) fn is_playing(&mut self, voice: VoiceId) -> bool {
        self.remote.is_playing(voice)
    }

    /// Whether the audio thread has the play of `voice`.
    pub(super) fn reached(&self, voice: VoiceId) -> bool {
        self.remote.reached(voice)
    }

    /// Holds what is sent until [`publish`](Self::publish).
    pub(super) fn hold(&mut self) {
        self.remote.hold();
    }

    /// Lets what was held go, all at once.
    pub(super) fn publish(&mut self) {
        self.remote.publish();
    }

    /// Everything that was kept, and the most at once.
    #[cfg(any(test, all(feature = "sound-probe", not(target_arch = "wasm32"))))]
    pub(super) const fn kept(&self) -> (u32, usize) {
        (self.kept, self.most)
    }

    /// The way round, for a test to fill the queue and count the places free.
    #[cfg(test)]
    pub(super) const fn remote(&mut self) -> &mut Remote {
        &mut self.remote
    }

    /// How many boxes are away.
    #[cfg(test)]
    pub(super) const fn away(&self) -> usize {
        self.away
    }

    /// What waits, oldest first, each by its kind.
    #[cfg(test)]
    pub(super) fn waiting(&self) -> Vec<&'static str> {
        let kind = |item: &Item| match item {
            Item::Command(Command::Stop(_)) => "stop",
            Item::Command(Command::Pause(_)) => "pause",
            Item::Command(Command::Resume(_)) => "resume",
            Item::Command(Command::Fade(..)) => "volume",
            Item::Play(..) => "play",
            Item::Track(..) => "track",
            Item::Job(job) => match **job {
                Job::Start(_) => "mixer",
                Job::Sound(..) => "sound",
                Job::Stream(..) => "stream",
                Job::Take(..) => "take",
                Job::Unsound(..) => "removal",
            },
        };
        self.waiting.iter().map(kind).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{AudioSide, COMMANDS, Engine, sides};
    use super::*;
    use shuyi_sound::mix::SharedPcm;
    use shuyi_sound::{Channels, Limits, Pcm, PcmFormat};

    const RATE: u32 = 48_000;

    fn pcm() -> SharedPcm {
        let format = PcmFormat::new(RATE, Channels::Mono, &Limits::default());
        let pcm = format.and_then(|format| Pcm::new(format, vec![1; 9], &Limits::default()));
        SharedPcm::new(pcm.unwrap_or_else(|e| panic!("{e}")))
    }

    fn feed() -> Box<dyn Source + Send> {
        Box::new(shuyi_sound::SharedSource::new(pcm()))
    }

    /// The engine with its mixer on the callback's side, and a sound of the bank.
    fn seated() -> (Engine, AudioSide, SoundId) {
        let (mut engine, mut side) = sides(RATE);
        let sound = reserve_sound(&mut engine.outbox);
        engine.give(Job::Sound(sound, Some(pcm())));
        engine.seat();
        call(&mut engine, &mut side);
        (engine, side, sound)
    }

    /// The output calls back once, and what came back is collected.
    fn call(engine: &mut Engine, side: &mut AudioSide) {
        side.fill(&mut [0; 2]);
        engine.collect();
    }

    fn reserve_sound(outbox: &mut Outbox) -> SoundId {
        outbox.reserve_sound().unwrap_or_else(|e| panic!("{e}"))
    }

    fn reserve_voice(outbox: &mut Outbox) -> VoiceId {
        outbox.reserve_voice().unwrap_or_else(|e| panic!("{e}"))
    }

    /// A looped play of `sound`.
    fn play(outbox: &mut Outbox, sound: SoundId) -> VoiceId {
        let voice = reserve_voice(outbox);
        outbox.play(voice, sound, Params::new().looped());
        voice
    }

    /// Leaves the queue room for `room` commands.
    fn fill_queue(outbox: &mut Outbox, voice: VoiceId, room: usize) {
        for _ in room..COMMANDS {
            let _ = outbox.remote().set_volume(voice, 1);
        }
    }

    fn fill_boxes(outbox: &mut Outbox) {
        while outbox.away() < JOBS {
            outbox.give(Job::Start(None));
        }
    }

    #[test]
    fn with_room_each_goes_at_once_and_nothing_is_kept() {
        let (mut engine, _side, sound) = seated();
        let outbox = &mut engine.outbox;
        let voice = play(outbox, sound);
        outbox.send(Command::Fade(voice, 1, 8));
        outbox.send(Command::Stop(voice));
        let added = reserve_sound(outbox);
        outbox.give(Job::Sound(added, Some(pcm())));
        assert_eq!(outbox.waiting(), NOTHING);
        assert_eq!((outbox.away(), outbox.kept()), (1, (0, 0)));
    }

    #[test]
    fn what_waits_goes_oldest_first_and_stops_at_the_first_refusal() {
        let (mut engine, mut side, sound) = seated();
        let outbox = &mut engine.outbox;
        let old = play(outbox, sound);
        // The play is one of them.
        fill_queue(outbox, old, 2);
        outbox.send(Command::Fade(old, 1, 8));
        outbox.send(Command::Stop(old));
        let added = reserve_sound(outbox);
        // A box is there for it, but the stop waits before it.
        outbox.give(Job::Sound(added, Some(pcm())));
        let new = play(outbox, added);
        assert_eq!(outbox.waiting(), ["stop", "sound", "play"]);
        assert_eq!((outbox.away(), outbox.kept()), (0, (3, 3)));
        outbox.flush();
        assert_eq!(outbox.waiting().len(), 3, "still no room");
        call(&mut engine, &mut side);
        fill_queue(&mut engine.outbox, old, 1);
        engine.outbox.flush();
        // Room for the stop, and a box for the sound: the play still waits.
        assert_eq!(engine.outbox.waiting(), ["play"]);
        call(&mut engine, &mut side);
        engine.outbox.flush();
        assert_eq!(engine.outbox.waiting(), NOTHING);
        call(&mut engine, &mut side);
        assert!(!engine.outbox.is_playing(old));
        assert!(engine.outbox.is_playing(new) && engine.outbox.reached(new));
        assert_eq!(engine.outbox.kept(), (3, 3), "each counted once");
    }

    #[test]
    fn a_later_word_for_a_voice_takes_the_place_of_the_one_that_waits() {
        let (mut engine, _side, sound) = seated();
        let outbox = &mut engine.outbox;
        let (a, b) = (play(outbox, sound), play(outbox, sound));
        fill_queue(outbox, a, 0);
        outbox.send(Command::Fade(a, 100, 8));
        outbox.send(Command::Pause(a));
        outbox.send(Command::Fade(b, 200, 8));
        outbox.send(Command::Fade(a, 300, 8));
        assert_eq!(outbox.waiting(), ["pause", "volume", "volume"]);
        outbox.send(Command::Resume(a));
        assert_eq!(outbox.waiting(), ["volume", "volume", "resume"]);
        outbox.send(Command::Pause(a));
        assert_eq!(outbox.waiting(), ["volume", "volume", "pause"]);
        // A stop is the last word for its voice, and leaves the other's.
        outbox.send(Command::Stop(a));
        assert_eq!(outbox.waiting(), ["volume", "stop"]);
        outbox.send(Command::Resume(a));
        outbox.send(Command::Stop(a));
        assert_eq!(outbox.waiting(), ["volume", "stop"]);
        assert_eq!(outbox.kept(), (7, 3));
    }

    #[test]
    fn a_stop_of_a_play_that_waits_drops_it_and_frees_its_voice() {
        let (mut engine, _side, sound) = seated();
        let outbox = &mut engine.outbox;
        let old = play(outbox, sound);
        fill_queue(outbox, old, 0);
        let (dropped, stays) = (play(outbox, sound), play(outbox, sound));
        outbox.send(Command::Fade(dropped, 1, 8));
        assert!(outbox.is_playing(dropped) && !outbox.reached(dropped));
        outbox.send(Command::Stop(dropped));
        assert_eq!(outbox.waiting(), ["play"]);
        assert!(!outbox.is_playing(dropped) && outbox.is_playing(stays));
        outbox.send(Command::Fade(dropped, 1, 8));
        assert_eq!(outbox.waiting(), ["play"], "a voice that is over");
    }

    #[test]
    fn a_track_dropped_while_its_stream_waits_or_its_play_does_gives_its_slot_back() {
        for stream_went in [false, true] {
            let (mut engine, mut side, sound) = seated();
            let outbox = &mut engine.outbox;
            let old = play(outbox, sound);
            fill_queue(outbox, old, 0);
            if !stream_went {
                fill_boxes(outbox);
            }
            let voice = reserve_voice(outbox);
            outbox.start_track(voice, feed(), Params::new());
            let waits: &[_] = if stream_went {
                &["play"]
            } else {
                &["stream", "play"]
            };
            assert_eq!(outbox.waiting(), waits);
            outbox.send(Command::Stop(voice));
            assert_eq!(outbox.waiting(), NOTHING);
            outbox.end_track(voice);
            assert_eq!(outbox.slots.len(), 0);
            call(&mut engine, &mut side);
            let remote = engine.outbox.remote();
            for _ in 0..STREAMS {
                assert!(remote.reserve_stream().is_ok(), "{stream_went}");
            }
        }
    }

    #[test]
    fn a_stream_taken_out_goes_ahead_of_what_waits_and_after_the_takes_before_it() {
        let (mut engine, mut side, _) = seated();
        let outbox = &mut engine.outbox;
        let voices: Vec<_> = (0..=STREAMS).map(|_| reserve_voice(outbox)).collect();
        for voice in &voices {
            outbox.start_track(*voice, feed(), Params::new());
        }
        assert_eq!(outbox.waiting(), ["track"], "no slot for the last");
        call(&mut engine, &mut side);
        let outbox = &mut engine.outbox;
        fill_boxes_ahead(outbox);
        let slots = [outbox.slots[0].1, outbox.slots[1].1];
        outbox.end_track(voices[0]);
        outbox.end_track(voices[1]);
        assert_eq!(outbox.waiting(), ["take", "take", "track"]);
        let first = |outbox: &Outbox| match &outbox.waiting[0] {
            Item::Job(job) => match **job {
                Job::Take(stream, _) => Some(stream),
                _ => None,
            },
            _ => None,
        };
        assert_eq!(first(outbox), Some(slots[0]));
        assert_eq!(outbox.kept().0, 3);
        // The boxes come back, the takes go, and the track has the slot they empty.
        for _ in 0..3 {
            call(&mut engine, &mut side);
            engine.outbox.flush();
        }
        assert_eq!(engine.outbox.waiting(), NOTHING);
        call(&mut engine, &mut side);
        assert!(engine.outbox.reached(voices[STREAMS]));
    }

    /// Every box away while a track waits: they don't go behind it as a hand-off would.
    fn fill_boxes_ahead(outbox: &mut Outbox) {
        while outbox.away() < JOBS {
            assert!(
                outbox
                    .deliver(Item::Job(Box::new(Job::Start(None))))
                    .is_ok()
            );
        }
    }

    #[test]
    fn a_sound_removed_while_it_waits_never_goes_and_its_place_is_free() {
        let (mut engine, _side, _) = seated();
        let outbox = &mut engine.outbox;
        fill_boxes(outbox);
        let (gone, stays) = (reserve_sound(outbox), reserve_sound(outbox));
        outbox.give(Job::Sound(gone, Some(pcm())));
        outbox.give(Job::Sound(stays, Some(pcm())));
        outbox.give(Job::Unsound(gone, None));
        assert_eq!(outbox.waiting(), ["sound"]);
        let again = reserve_sound(outbox);
        assert_ne!(again, gone);
        for _ in 0..SOUNDS - 3 {
            reserve_sound(outbox);
        }
        assert_eq!(outbox.reserve_sound(), Err(Full), "one place came back");
    }

    /// Each kind is asked for past its limit, everything full and nothing called back.
    #[test]
    fn what_waits_never_passes_its_bound() {
        let (mut engine, mut side, sound) = seated();
        let outbox = &mut engine.outbox;
        // Half the voices play, and every slot is a track's of theirs.
        let sent: Vec<_> = (0..VOICES / 2 - STREAMS)
            .map(|_| play(outbox, sound))
            .collect();
        let tracks: Vec<_> = (0..STREAMS).map(|_| reserve_voice(outbox)).collect();
        for track in &tracks {
            outbox.start_track(*track, feed(), Params::new());
        }
        call(&mut engine, &mut side);
        let outbox = &mut engine.outbox;
        fill_boxes(outbox);
        fill_queue(outbox, sent[0], 0);
        outbox.give(Job::Start(None));
        outbox.give(Job::Unsound(sound, None));
        for track in &tracks {
            outbox.end_track(*track);
            outbox.end_track(*track);
        }
        let mut kept = Vec::new();
        while let Ok(voice) = outbox.reserve_voice() {
            if kept.len() % 2 == 0 {
                outbox.play(voice, sound, Params::new());
            } else {
                outbox.start_track(voice, feed(), Params::new());
            }
            kept.push(voice);
        }
        while let Ok(sound) = outbox.reserve_sound() {
            outbox.give(Job::Sound(sound, Some(pcm())));
        }
        for _ in 0..3 {
            for voice in sent.iter().chain(&tracks).chain(&kept) {
                outbox.send(Command::Pause(*voice));
                outbox.send(Command::Fade(*voice, 1, 8));
                outbox.send(Command::Resume(*voice));
            }
        }
        let waiting = outbox.waiting();
        let count = |kinds: &[&str]| waiting.iter().filter(|kind| kinds.contains(kind)).count();
        assert_eq!(count(&["take", "stream"]), STREAMS);
        assert_eq!(count(&["mixer"]), 1);
        assert_eq!(count(&["play", "track"]), VOICES / 2);
        assert_eq!(count(&["sound", "removal"]), SOUNDS);
        assert_eq!(count(&["resume", "volume"]), KEPT);
        assert_eq!(waiting.len(), MOST - VOICES / 2, "half the voices play");
        assert_eq!(outbox.kept().1, waiting.len());
        // A stop each leaves one item a voice at the most.
        for voice in sent.iter().chain(&tracks).chain(&kept) {
            outbox.send(Command::Stop(*voice));
        }
        let stops = outbox
            .waiting()
            .iter()
            .filter(|kind| **kind == "stop")
            .count();
        assert_eq!(stops, VOICES / 2, "those that waited were dropped");
        assert_eq!(outbox.waiting().len(), STREAMS + 1 + SOUNDS + VOICES / 2);
    }

    #[test]
    fn what_waits_for_a_voice_that_is_over_goes_when_its_place_is_given_again() {
        let (mut engine, mut side, sound) = seated();
        let outbox = &mut engine.outbox;
        let voices: Vec<_> = (0..VOICES)
            .map(|_| {
                let voice = reserve_voice(outbox);
                outbox.play(voice, sound, Params::new());
                voice
            })
            .collect();
        fill_queue(outbox, voices[0], 0);
        for voice in &voices {
            outbox.send(Command::Fade(*voice, 1, 8));
        }
        assert_eq!(outbox.waiting().len(), VOICES);
        // Every sound plays to its end, and the next callback says so.
        side.fill(&mut [0; 64]);
        call(&mut engine, &mut side);
        let outbox = &mut engine.outbox;
        reserve_voice(outbox);
        assert_eq!(outbox.waiting(), NOTHING);
    }
}
