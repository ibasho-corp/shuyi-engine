//! What the browser's own decoder says of a game's sound files, asked about together.
//!
//! An answer never comes in the frame that asked, so the files the player waits for
//! are asked about ahead, at most [`MOST_OUT`] at a time as each ask copies its file's
//! bytes, and the game goes on meanwhile.
//!
//! A file this engine turns into a WAV itself (`decodes_to_wav`) is never asked about.
//!
//! What the browser read is what the mixer gets: the bytes asked about are kept for
//! the load, as a game's own hook may hand over others the next time it is asked.

use shuyi_assets::audio::{Files, decodes_to_wav};

use super::loader::{Bytes, Found};
use super::{UNREAD, look};

/// The most asks out at once.
const MOST_OUT: usize = 16;

/// Who is asked: the page's decoder, or a test's.
pub(super) trait Browser {
    /// Starts on a file's bytes: a number to ask [`answer`](Self::answer) about.
    fn ask(&mut self, bytes: &[u8]) -> u32;
    /// Whether it could read the file, or `None` while it is at it.
    fn answer(&self, number: u32) -> Option<bool>;
}

/// The files asked about.
#[derive(Default)]
pub(super) struct Vets {
    /// The asks out, by their number, with the file's name and the bytes asked about.
    out: Vec<(u32, String, Bytes)>,
}

impl Vets {
    /// Looks for the sound file `name`, which may be there later while more files are
    /// `coming`: its bytes come once `browser` has read them, if it must, and only
    /// once.
    pub(super) fn find(
        &mut self,
        name: &str,
        coming: bool,
        files: &Files<'_>,
        browser: &mut dyn Browser,
    ) -> Found {
        if decodes_to_wav(name) {
            return look(name, coming, files);
        }
        if let Some(at) = self.out.iter().position(|(_, out, _)| out == name) {
            return match browser.answer(self.out[at].0) {
                None => Found::Later,
                Some(true) => Found::Bytes(self.out.swap_remove(at).2),
                Some(false) => {
                    self.out.swap_remove(at);
                    Found::Failed(UNREAD)
                }
            };
        }
        if self.out.len() >= MOST_OUT {
            return Found::Later;
        }
        match look(name, coming, files) {
            Found::Bytes(bytes) => {
                self.out.push((browser.ask(&bytes), name.to_owned(), bytes));
                Found::Asked
            }
            found => found,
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
    fn sound(name: &str) -> Option<Bytes> {
        match name.split('.').next() {
            Some("missing") => None,
            Some("broken") => Some(Bytes::Borrowed(b"broken")),
            _ => Some(Bytes::Borrowed(b"sound")),
        }
    }

    /// A file that reads, found.
    fn read() -> Found {
        Found::Bytes(Bytes::Borrowed(b"sound"))
    }

    fn files() -> Files<'static> {
        Files::new(&sound, &|name| name.to_owned(), &|_| false, "music")
    }

    #[test]
    fn a_file_is_asked_about_once_and_its_bytes_come_with_the_answer() {
        let (mut vets, mut browser) = (Vets::default(), Slow::new(2));
        let names = ["a.wav", "broken.ogg"];
        let mut find = |now| {
            browser.now = now;
            let found = names.map(|name| vets.find(name, false, &files(), &mut browser));
            (found, browser.asked.len())
        };
        assert_eq!(find(0), ([Found::Asked, Found::Asked], 2));
        assert_eq!(find(1), ([Found::Later, Found::Later], 2));
        assert_eq!(find(2), ([read(), Found::Failed(UNREAD)], 2));
    }

    #[test]
    fn what_the_engine_decodes_itself_is_never_asked_about() {
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        for name in ["a.sfx.ron", "a.flac", "a.mp3"] {
            assert_eq!(vets.find(name, false, &files(), &mut browser), read());
        }
        assert_eq!(browser.asked.len(), 0);
    }

    #[test]
    fn a_file_that_comes_later_is_asked_about_then() {
        let there = Cell::new(false);
        let sound = |_: &str| there.get().then_some(Bytes::Borrowed(b"sound"));
        let files = Files::new(&sound, &|name| name.to_owned(), &|_| false, "music");
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        let mut find = |coming| vets.find("late.wav", coming, &files, &mut browser);
        assert_eq!(find(true), Found::Later);
        assert_eq!(find(false), Found::Failed(super::super::ABSENT));
        there.set(true);
        // Once it is there its answer is waited for, whatever still comes.
        assert_eq!(find(false), Found::Asked);
        assert_eq!(find(false), Found::Later);
        browser.now = 1;
        assert_eq!(vets.find("late.wav", false, &files, &mut browser), read());
    }

    #[test]
    fn no_more_than_sixteen_files_are_out_at_once() {
        let names: Vec<String> = (0..=MOST_OUT).map(|n| format!("{n}.wav")).collect();
        let (mut vets, mut browser) = (Vets::default(), Slow::new(1));
        for _ in 0..2 {
            for name in &names {
                vets.find(name, false, &files(), &mut browser);
            }
            assert_eq!(browser.asked.len(), MOST_OUT);
        }
        browser.now = 1;
        let last = &names[MOST_OUT];
        assert_eq!(vets.find(last, false, &files(), &mut browser), Found::Later);
        assert_eq!(vets.find(&names[0], false, &files(), &mut browser), read());
        assert_eq!(vets.find(last, false, &files(), &mut browser), Found::Asked);
    }
}
