use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use super::super::tests::{FLAC, MP3, decoded_to_wav, wav};
use super::thread::{MOST_OUT, MOST_OUT_BYTES, Thread};
use super::*;

/// A clock that moves on by a millisecond each time it is looked at.
fn ticking() -> impl Fn() -> f64 {
    let now = Cell::new(0.0);
    move || {
        now.set(now.get() + 0.001);
        now.get()
    }
}

/// A loader whose shares decode, as on the web.
fn threadless() -> Loader {
    Loader {
        helper: Helper::Gone,
        ..Loader::default()
    }
}

/// A file of as many frames as its name says.
fn sized(name: &str) -> Found {
    Found::Bytes(wav(name.parse().unwrap()).into())
}

fn samples(loader: &Loader, file: &str) -> Option<Vec<i16>> {
    let decoded = loader.decoded(file)?.as_ref();
    Some(decoded.unwrap().samples().to_vec())
}

/// `file` decoded in one go.
fn whole(file: &str) -> Vec<i16> {
    let Found::Bytes(bytes) = sized(file) else {
        panic!("a file");
    };
    let decoded = Decoding::new(file, bytes).unwrap().run(|| false);
    decoded.unwrap().unwrap().samples().to_vec()
}

/// Shares until nothing is left of `wanted`, however long the thread takes.
fn finish(loader: &mut Loader, wanted: &[&str], mut find: impl FnMut(&str) -> Found) {
    let start = Instant::now();
    while wanted.iter().any(|file| loader.waits(file)) || !loader.started {
        assert!(start.elapsed() < Duration::from_secs(20), "never decoded");
        loader.share(wanted, &mut find, || 0.0);
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_long_file_is_decoded_over_frames_each_held_to_its_share() {
    let mut loader = threadless();
    // Stereo: 2,048 frames a chunk, and a look at the clock after each.
    let mut held = Vec::new();
    while loader.decoded("20000").is_none() {
        loader.share(&["20000", "3"], sized, ticking());
        let begun = loader.begun.get("20000");
        held.push(begun.map_or(0, |decoding| decoding.samples.len() / CHUNK));
    }
    assert_eq!(held, [4, 8, 0]);
    assert!(loader.waits("3") || loader.decoded("3").is_some());
    assert_eq!(samples(&loader, "20000"), Some(whole("20000")));
    loader.share(&["3"], sized, ticking());
    assert_eq!(samples(&loader, "3"), Some(vec![1, -1, 2, -2, 3, -3]));
}

#[test]
fn a_file_wanted_more_goes_ahead_of_one_begun_which_goes_on_after() {
    let mut loader = threadless();
    let looked = RefCell::new(Vec::new());
    let find = |file: &str| {
        looked.borrow_mut().push(file.to_owned());
        sized(file)
    };
    loader.share(&["20000"], find, ticking());
    loader.share(&["3", "20000"], find, ticking());
    assert!(loader.decoded("3").is_some());
    assert!(loader.waits("20000"));
    finish(&mut loader, &["20000"], find);
    assert_eq!(samples(&loader, "20000"), Some(whole("20000")));
    assert_eq!(*looked.borrow(), ["20000", "3"], "each read once");
}

#[test]
fn a_look_costs_nothing_and_an_ask_counts_to_the_share() {
    let mut loader = threadless();
    let looks = Cell::new(0);
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let find = |found: fn() -> Found| {
        looks.set(0);
        let looks = &looks;
        move |_: &str| {
            looks.set(looks.get() + 1);
            found()
        }
    };
    loader.share(&names, find(|| Found::Later), ticking());
    assert_eq!(looks.get(), 8);
    loader.share(&names, find(|| Found::Asked), ticking());
    assert_eq!(looks.get(), 4);
    assert!(names.iter().all(|name| loader.waits(name)));
    loader.share(&names, find(|| Found::Failed("gone")), ticking());
    assert_eq!(looks.get(), 4);
    assert_eq!(loader.decoded("a"), Some(&Err("gone".to_owned())));
    assert!(!loader.waits("a") && loader.waits("e"));
    loader.forget("a");
    assert!(loader.waits("a"));
}

#[test]
fn the_thread_decodes_what_the_share_would_and_ends_when_nothing_is_left() {
    let mut loader = Loader::default();
    let wanted = ["20000", "3", "bad", "100"];
    let find = |file: &str| match file {
        "bad" => Found::Bytes(b"no sound"[..].into()),
        _ => sized(file),
    };
    loader.share(&wanted, find, || 0.0);
    assert!(matches!(loader.helper, Helper::Busy(_)));
    finish(&mut loader, &wanted, find);
    loader.share(&[], find, || 0.0);
    assert!(matches!(loader.helper, Helper::Idle));
    for file in ["20000", "3", "100"] {
        assert_eq!(samples(&loader, file), Some(whole(file)));
    }
    assert_eq!(
        loader.decoded("bad"),
        Some(&Err(super::super::UNREAD.to_owned()))
    );
}

/// A loader whose thread is given files and `decode`s none until told to end.
fn stuck() -> Loader {
    let thread = Thread::start(|_, _, stop| {
        while !stop.load(std::sync::atomic::Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(1));
        }
        None
    });
    Loader {
        helper: Helper::Busy(thread.unwrap()),
        ..Loader::default()
    }
}

#[test]
fn the_thread_is_given_few_files_ahead_and_a_large_one_alone() {
    let names: Vec<String> = (1..=20).map(|frames| frames.to_string()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut loader = stuck();
    let read = RefCell::new(Vec::new());
    let find = |file: &str| {
        read.borrow_mut().push(file.to_owned());
        match file {
            "large" => Found::Bytes(vec![0; MOST_OUT_BYTES].into()),
            _ => sized(file),
        }
    };
    loader.share(&names, find, || 0.0);
    loader.share(&names, find, || 0.0);
    assert_eq!(*read.borrow(), names[..MOST_OUT]);
    read.borrow_mut().clear();
    let mut loader = stuck();
    loader.share(&["1", "large", "2"], find, || 0.0);
    assert_eq!(*read.borrow(), ["1", "large"]);
    // The reads count to the share too.
    read.borrow_mut().clear();
    let mut loader = stuck();
    loader.share(&names, find, ticking());
    assert_eq!(*read.borrow(), names[..4]);
}

/// Dropped while a file is on the thread, as a game that closes during its load: it
/// ends, which it would never do by itself.
#[test]
fn a_loader_dropped_during_the_load_ends_its_thread() {
    let mut loader = stuck();
    loader.share(&["3"], sized, || 0.0);
    drop(loader);
    // As a file being decoded is left where it is.
    let mut decoding = Decoding::new("20000", wav(20_000).into()).unwrap();
    assert!(decoding.run(|| true).is_none());
}

#[test]
fn a_thread_that_dies_fails_its_files_and_the_share_decodes_the_rest() {
    let thread = Thread::start(|_, _, _| None);
    let mut loader = Loader {
        helper: Helper::Busy(thread.unwrap()),
        ..Loader::default()
    };
    loader.share(&["3"], sized, || 0.0);
    finish(&mut loader, &["3"], sized);
    assert!(loader.decoded("3").is_some_and(Result::is_err));
    assert!(matches!(loader.helper, Helper::Gone));
    loader.share(&["100"], sized, || 0.0);
    assert_eq!(samples(&loader, "100"), Some(whole("100")));
}

/// Whatever has to be decoded gives what `decode_to_wav` makes of it.
#[test]
fn a_file_of_each_coded_kind_is_decoded_as_its_wav() {
    let effect = b"(wave: Sine, hz: 440, hold_ms: 20, fade_ms: 60, volume: 37)";
    for (name, bytes) in [("a.sfx.ron", &effect[..]), ("a.flac", FLAC), ("a.mp3", MP3)] {
        let mut decoding = Decoding::new(name, bytes.into()).unwrap();
        let decoded = decoding.run(|| false).unwrap().unwrap();
        assert!(decoded.samples() == decoded_to_wav(name, bytes), "{name}");
    }
    // Its room is asked for once, where the file says how much.
    let decoding = Decoding::new("a.wav", wav(100).into()).unwrap();
    assert_eq!(decoding.samples.capacity(), 200);
}
