//! What the browser's own decoder says of a game's sound files, asked about together.
//!
//! An answer never comes in the frame that asked, so asking about one file after
//! another costs a frame each. Here every file that needs the browser's word is asked
//! about before the first wait, at most [`MOST_OUT`] at a time as each ask copies its
//! file's bytes, and the wait is the slowest file's rather than the sum.
//!
//! A file this engine turns into a WAV itself (`decodes_to_wav`) is never asked about:
//! what reaches the mixer is our own writing, not the file.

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

/// The files asked about, by name.
#[derive(Default)]
pub(super) struct Vets {
    /// Those waiting for one of the [`MOST_OUT`], in the order they came.
    queued: VecDeque<String>,
    /// The asks out, by their number.
    out: Vec<(u32, String)>,
    /// Whether the browser could read each file it answered about.
    answered: BTreeMap<String, bool>,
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
                || self.out.iter().any(|(_, out)| out == name);
            if !known && !decodes_to_wav(name) {
                self.queued.push_back(name.to_owned());
            }
        }
        self.top_up(files, browser);
    }

    /// Takes the answers that came, and asks about as many files more.
    pub(super) fn poll(&mut self, files: &Files<'_>, browser: &mut impl Browser) {
        let answered = &mut self.answered;
        self.out.retain(|(number, name)| {
            let answer = browser.answer(*number);
            if let Some(read) = answer {
                answered.insert(name.clone(), read);
            }
            answer.is_none()
        });
        self.top_up(files, browser);
    }

    /// Whether an answer is still to come.
    pub(super) fn pending(&self) -> bool {
        !self.out.is_empty() || !self.queued.is_empty()
    }

    /// Whether the browser could read the file `name`: `None` if it wasn't asked, or
    /// hasn't answered.
    pub(super) fn answer(&self, name: &str) -> Option<bool> {
        self.answered.get(name).copied()
    }

    /// Asks about the next files while there is room. One that isn't there is dropped
    /// with no answer: whoever loads it finds that out, or asks itself if it came since.
    fn top_up(&mut self, files: &Files<'_>, browser: &mut impl Browser) {
        while self.out.len() < MOST_OUT
            && let Some(name) = self.queued.pop_front()
        {
            if let Some(bytes) = (files.sound)(&name) {
                self.out.push((browser.ask(&bytes), name));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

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
        assert!(names.iter().all(|name| vets.answer(name) == Some(true)));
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
        assert_eq!(vets.answer("a.wav"), None, "not in the frame that asked");
        browser.now = 1;
        vets.poll(&files(), &mut browser);
        assert!(!vets.pending());
        assert_eq!(vets.answer("a.wav"), Some(true));
        assert_eq!(vets.answer("broken.ogg"), Some(false));
        vets.ask(["a.wav"], &files(), &mut browser);
        assert_eq!(browser.asked.len(), 2);
    }

    #[test]
    fn a_file_that_isnt_there_holds_nothing_up() {
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        vets.ask(["missing.wav"], &files(), &mut browser);
        assert!(!vets.pending());
        assert_eq!(vets.answer("missing.wav"), None);
    }
}
