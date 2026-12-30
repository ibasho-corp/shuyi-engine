//! What the browser's own decoder says of a game's sound files, asked about together.
//!
//! An answer never comes in the frame that asked, so asking about one file after
//! another costs a frame each. Here every file that needs the browser's word is asked
//! about before the first wait, at most [`MOST_OUT`] at a time as each ask copies its
//! file's bytes, and the wait is the slowest file's rather than the sum.
//!
//! A file this engine turns into a WAV itself (`decodes_to_wav`) is never asked about:
//! what reaches the mixer is our own writing, not the file.
//!
//! What the browser read is what the mixer gets: the bytes asked about are kept for
//! the load, as a game's own hook may hand over others the next time it is asked.

use std::borrow::Cow;
use std::collections::{BTreeMap, VecDeque};

use shuyi_assets::audio::{Files, decodes_to_wav};

/// The most asks out at once.
const MOST_OUT: usize = 16;

/// Who is asked: the page's decoder, or a test's.
pub(super) trait Browser {
    /// Starts on a file's bytes: a number to ask [`answer`](Self::answer) about.
    fn ask(&mut self, bytes: &[u8]) -> u32;
    /// Whether it could read the file, or `None` while it is at it.
    fn answer(&self, number: u32) -> Option<bool>;
}

/// A sound file's bytes, as the game's hook handed them over.
type Bytes = Cow<'static, [u8]>;

/// What is known of a file that was asked about.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// The browser read it: the very bytes it read.
    Read(Bytes),
    /// The browser refused it.
    Refused,
    /// It wasn't there, the last time it was looked for.
    Absent,
}

/// The files asked about, by name.
#[derive(Default)]
pub(super) struct Vets {
    /// Those waiting for one of the [`MOST_OUT`], in the order they came.
    queued: VecDeque<String>,
    /// Those that weren't there when their turn came: looked for again at each poll.
    absent: Vec<String>,
    /// The asks out, by their number, with the bytes asked about.
    out: Vec<(u32, String, Bytes)>,
    /// The bytes of each file the browser read, and `None` for one it refused.
    answered: BTreeMap<String, Option<Bytes>>,
}

impl Vets {
    /// Asks `browser` about each of `names`, once each, but for those the engine
    /// decodes itself.
    pub(super) fn ask<'a>(
        &mut self,
        names: impl IntoIterator<Item = &'a str>,
        files: &Files<'_>,
        browser: &mut impl Browser,
    ) {
        for name in names {
            let known = self.answered.contains_key(name)
                || self.queued.iter().any(|queued| queued == name)
                || self.absent.iter().any(|absent| absent == name)
                || self.out.iter().any(|(_, out, _)| out == name);
            if !known && !decodes_to_wav(name) {
                self.queued.push_back(name.to_owned());
            }
        }
        self.top_up(files, browser);
    }

    /// Takes the answers that came, and asks about as many files more, those that
    /// weren't there before included.
    pub(super) fn poll(&mut self, files: &Files<'_>, browser: &mut impl Browser) {
        for (number, name, bytes) in std::mem::take(&mut self.out) {
            match browser.answer(number) {
                Some(read) => {
                    self.answered.insert(name, read.then_some(bytes));
                }
                None => self.out.push((number, name, bytes)),
            }
        }
        self.queued.extend(self.absent.drain(..));
        self.top_up(files, browser);
    }

    /// Whether an answer is still to come. A file that isn't there holds nothing up:
    /// it was looked for in the last poll.
    pub(super) fn pending(&self) -> bool {
        !self.out.is_empty() || !self.queued.is_empty()
    }

    /// Whether the file `name` can't be loaded yet and may be later: its answer is
    /// out, or it waits to be asked about, or it isn't there while more files are
    /// `coming`. It is asked about once it is there, and `false` says that
    /// [`take`](Self::take) has the answer, or that it will never come.
    pub(super) fn still_out(
        &mut self,
        name: &str,
        coming: bool,
        files: &Files<'_>,
        browser: &mut impl Browser,
    ) -> bool {
        if self.answered.contains_key(name) {
            return false;
        }
        if let Some(at) = self.out.iter().position(|(_, out, _)| out == name) {
            let Some(read) = browser.answer(self.out[at].0) else {
                return true;
            };
            let (_, name, bytes) = self.out.swap_remove(at);
            self.answered.insert(name, read.then_some(bytes));
            return false;
        }
        if self.out.len() >= MOST_OUT {
            return true;
        }
        let Some(bytes) = (files.sound)(name) else {
            return coming;
        };
        self.absent.retain(|absent| absent != name);
        self.queued.retain(|queued| queued != name);
        self.out.push((browser.ask(&bytes), name.to_owned(), bytes));
        true
    }

    /// What is known of the file `name`, its bytes given away: `None` if it wasn't
    /// asked about, or has no answer yet.
    pub(super) fn take(&mut self, name: &str) -> Option<Answer> {
        if self.absent.iter().any(|absent| absent == name) {
            return Some(Answer::Absent);
        }
        if self.answered.get(name)?.is_none() {
            return Some(Answer::Refused);
        }
        self.answered.remove(name)?.map(Answer::Read)
    }

    /// Keeps `bytes`, which [`take`](Self::take) gave and the bank didn't, for the next
    /// cue of the file `name`: the browser isn't asked about them again.
    pub(super) fn put_back(&mut self, name: &str, bytes: Bytes) {
        self.answered.insert(name.to_owned(), Some(bytes));
    }

    /// Asks about the next files while there is room.
    fn top_up(&mut self, files: &Files<'_>, browser: &mut impl Browser) {
        while self.out.len() < MOST_OUT
            && let Some(name) = self.queued.pop_front()
        {
            match (files.sound)(&name) {
                Some(bytes) => self.out.push((browser.ask(&bytes), name, bytes)),
                None => self.absent.push(name),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// A browser whose answer to each ask comes `takes` polls after it.
    struct Slow {
        takes: u32,
        now: u32,
        /// When each file was asked about, and whether it reads.
        asked: Vec<(u32, bool)>,
    }

    impl Slow {
        fn new(takes: u32) -> Self {
            Self {
                takes,
                now: 0,
                asked: Vec::new(),
            }
        }

        /// How many asks it hasn't answered.
        fn out(&self) -> usize {
            let late = |(at, _): &&(u32, bool)| self.now < at + self.takes;
            self.asked.iter().filter(late).count()
        }
    }

    impl Browser for Slow {
        fn ask(&mut self, bytes: &[u8]) -> u32 {
            self.asked.push((self.now, bytes != b"broken"));
            u32::try_from(self.asked.len() - 1).unwrap()
        }

        fn answer(&self, number: u32) -> Option<bool> {
            let (at, reads) = self.asked[usize::try_from(number).unwrap()];
            (self.now >= at + self.takes).then_some(reads)
        }
    }

    /// Every file is there and reads, but `broken.*` and `missing.*`.
    fn sound(name: &str) -> Option<Cow<'static, [u8]>> {
        match name.split('.').next() {
            Some("missing") => None,
            Some("broken") => Some(Cow::Borrowed(b"broken")),
            _ => Some(Cow::Borrowed(b"sound")),
        }
    }

    /// The answer about a file that reads.
    fn read() -> Answer {
        Answer::Read(Cow::Borrowed(b"sound"))
    }

    fn files() -> Files<'static> {
        Files::new(&sound, &|name| name.to_owned(), &|_| false, "music")
    }

    #[test]
    fn forty_files_take_three_rounds_of_sixteen() {
        const TAKES: u32 = 5;
        let names: Vec<String> = (0..40).map(|n| format!("{n}.wav")).collect();
        let (mut vets, mut browser) = (Vets::default(), Slow::new(TAKES));
        vets.ask(names.iter().map(String::as_str), &files(), &mut browser);
        let mut polls = 0;
        while vets.pending() {
            assert!(browser.out() <= MOST_OUT);
            browser.now += 1;
            polls += 1;
            vets.poll(&files(), &mut browser);
        }
        assert_eq!(polls, 3 * TAKES);
        assert_eq!(browser.asked.len(), 40);
        assert!(names.iter().all(|name| vets.take(name) == Some(read())));
    }

    #[test]
    fn what_the_engine_decodes_itself_is_never_asked_about() {
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        let names = ["a.sfx.ron", "a.flac", "a.mp3"];
        vets.ask(names, &files(), &mut browser);
        assert!(!vets.pending());
        assert_eq!(browser.asked.len(), 0);
        vets.ask(["a.wav", "a.ogg"], &files(), &mut browser);
        assert_eq!(browser.asked.len(), 2);
    }

    #[test]
    fn a_name_is_asked_about_once_and_a_refusal_is_kept() {
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        vets.ask(["broken.ogg", "a.wav", "a.wav"], &files(), &mut browser);
        vets.ask(["a.wav"], &files(), &mut browser);
        assert_eq!(browser.asked.len(), 2);
        assert_eq!(vets.take("a.wav"), None, "not in the frame that asked");
        browser.now = 1;
        vets.poll(&files(), &mut browser);
        assert!(!vets.pending());
        vets.ask(["a.wav"], &files(), &mut browser);
        assert_eq!(browser.asked.len(), 2);
        assert_eq!(vets.take("a.wav"), Some(read()));
        assert_eq!(vets.take("a.wav"), None, "given away");
        vets.put_back("a.wav", Cow::Borrowed(b"sound"));
        assert_eq!(vets.take("a.wav"), Some(read()));
        assert_eq!(vets.take("broken.ogg"), Some(Answer::Refused));
        assert_eq!(vets.take("broken.ogg"), Some(Answer::Refused));
    }

    #[test]
    fn a_file_that_isnt_there_holds_nothing_up() {
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        vets.ask(["missing.wav"], &files(), &mut browser);
        assert!(!vets.pending());
        assert_eq!(vets.take("missing.wav"), Some(Answer::Absent));
    }

    #[test]
    fn a_file_that_comes_while_others_are_out_is_waited_for_too() {
        let there = Cell::new(false);
        let sound = |name: &str| (name != "late.wav" || there.get()).then_some(b"sound".into());
        let files = Files::new(&sound, &|name| name.to_owned(), &|_| false, "music");
        let (mut vets, mut browser) = (Vets::default(), Slow::new(2));
        vets.ask(["late.wav", "a.wav"], &files, &mut browser);
        assert_eq!(browser.asked.len(), 1);
        browser.now = 1;
        vets.poll(&files, &mut browser);
        there.set(true);
        browser.now = 2;
        vets.poll(&files, &mut browser);
        assert_eq!(vets.take("a.wav"), Some(read()));
        assert!(vets.pending(), "the late file's answer is out");
        browser.now = 4;
        vets.poll(&files, &mut browser);
        assert!(!vets.pending());
        assert_eq!(vets.take("late.wav"), Some(read()));
        assert_eq!(browser.asked.len(), 2);
    }

    #[test]
    fn a_file_that_comes_after_the_start_is_asked_about_once_and_waited_for() {
        let there = Cell::new(false);
        let sound = |_: &str| there.get().then_some(b"sound".into());
        let files = Files::new(&sound, &|name| name.to_owned(), &|_| false, "music");
        let (mut vets, mut browser) = (Vets::default(), Slow::new(2));
        vets.ask(["late.wav"], &files, &mut browser);
        assert!(vets.still_out("late.wav", true, &files, &mut browser));
        assert!(
            !vets.still_out("late.wav", false, &files, &mut browser),
            "nothing more comes"
        );
        assert_eq!(vets.take("late.wav"), Some(Answer::Absent));
        there.set(true);
        // Once it is there its answer is waited for, whatever still comes.
        for now in 0..2 {
            browser.now = now;
            assert!(vets.still_out("late.wav", false, &files, &mut browser));
        }
        browser.now = 2;
        assert!(!vets.still_out("late.wav", false, &files, &mut browser));
        assert!(!vets.still_out("late.wav", false, &files, &mut browser));
        assert_eq!(browser.asked.len(), 1);
        assert_eq!(vets.take("late.wav"), Some(read()));
    }

    #[test]
    fn no_more_than_sixteen_late_files_are_out_at_once() {
        let names: Vec<String> = (0..MOST_OUT + 1).map(|n| format!("{n}.wav")).collect();
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        for _ in 0..2 {
            for name in &names {
                assert!(vets.still_out(name, false, &files(), &mut browser));
            }
            assert_eq!(browser.asked.len(), MOST_OUT);
        }
        browser.now = 1;
        assert!(!vets.still_out(&names[0], false, &files(), &mut browser));
        assert!(vets.still_out(&names[MOST_OUT], false, &files(), &mut browser));
        assert_eq!(browser.asked.len(), MOST_OUT + 1);
    }
}
