//! The FLAC and MP3 adapters on ticket 2203's fixtures, against the libraries read
//! whole as `shuyi-assets`' `decode_to_wav` reads them. That they equal
//! `decode_to_wav` itself is the in-house backend's test, which has both crates
//! (`crates/app/src/audio/in_house/tests.rs`): here `shuyi-assets` would bring `std`
//! into this crate's runs without it.

use proptest::prelude::*;
use shuyi_sound::flac::FlacSource;
use shuyi_sound::mp3::Mp3Source;
use shuyi_sound::{Channels, Error, Limits, Pcm, Source, read_all};

const FLAC: &[u8] = include_bytes!("../../assets/tests/fixtures/formats/tone.flac");
const MP3: &[u8] = include_bytes!("../../assets/tests/fixtures/formats/tone.mp3");
const MP3_UNTAGGED: &[u8] = include_bytes!("../../assets/tests/fixtures/formats/tone-untagged.mp3");

/// Everything `source` yields, read `room` samples at a time.
fn in_chunks(source: &mut impl Source, room: usize) -> Vec<i16> {
    let channels = usize::from(source.format().channels.count());
    let mut out = vec![0; room];
    let mut all = Vec::new();
    loop {
        let frames = source.read(&mut out).unwrap_or_else(|e| panic!("{e}"));
        assert!(frames * channels <= room, "a read past its room");
        if frames == 0 {
            return all;
        }
        all.extend_from_slice(&out[..frames * channels]);
    }
}

/// A FLAC file's samples as `decode_to_wav` makes them: every one, shifted to 16
/// bits and clamped.
fn flac_whole(bytes: &[u8]) -> Vec<i16> {
    let mut reader = claxon::FlacReader::new(bytes).unwrap_or_else(|e| panic!("{e}"));
    let bits = reader.streaminfo().bits_per_sample;
    reader
        .samples()
        .map(|sample| {
            let sample = sample.unwrap_or_else(|e| panic!("{e}"));
            let shifted = if bits >= 16 {
                sample >> (bits - 16)
            } else {
                sample << (16 - bits)
            };
            i16::try_from(shifted.clamp(-32_768, 32_767)).unwrap_or_default()
        })
        .collect()
}

/// An MP3 file's samples as `decode_to_wav` makes them: the library's reader of a
/// slice, gapless, to 16 bits.
fn mp3_whole(bytes: &[u8]) -> Vec<i16> {
    let mut reader = nanomp3::SliceReader::<i16>::new(bytes);
    let mut all = Vec::new();
    while let Some(samples) = reader.read_frame().unwrap_or_else(|e| panic!("{e}")) {
        all.extend_from_slice(samples);
    }
    all
}

fn flac(bytes: &[u8], limits: &Limits) -> Result<Pcm, Error> {
    read_all(&mut FlacSource::new(bytes, limits)?, limits)
}

fn mp3(bytes: &[u8], limits: &Limits) -> Result<Pcm, Error> {
    read_all(&mut Mp3Source::new(bytes, limits)?, limits)
}

/// The fixture with its `STREAMINFO`'s count of samples zero: a length it doesn't
/// say. The count is the last 36 bits before the MD5, which a frame reader doesn't
/// check.
fn flac_without_length() -> Vec<u8> {
    let mut bytes = FLAC.to_vec();
    bytes[21] &= 0xf0;
    bytes[22..26].fill(0);
    bytes
}

// -- FLAC --

#[test]
fn a_flac_files_samples_are_its_library_ones_shifted_to_16_bits_in_any_chunks() {
    let want = flac_whole(FLAC);
    assert_eq!(want.len(), 2 * 2205, "50 ms, stereo");
    for room in [2, 3, 64, 1001, 4096, 20_000] {
        let mut source =
            FlacSource::new(FLAC, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(source.format().rate, 44_100);
        assert_eq!(source.format().channels, Channels::Stereo);
        assert_eq!(source.total_frames(), Some(2205));
        assert_eq!(in_chunks(&mut source, room), want, "{room}");
        let mut out = [0; 4];
        assert_eq!(source.read(&mut out), Ok(0), "it stays ended");
    }
}

#[test]
fn a_flac_file_that_says_no_length_has_none_and_reads_the_same() {
    let bytes = flac_without_length();
    let mut source =
        FlacSource::new(&bytes[..], &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(source.total_frames(), None);
    assert_eq!(in_chunks(&mut source, 512), flac_whole(FLAC));
}

#[test]
fn a_flac_file_is_held_to_the_limits() {
    let short = Limits::DEFAULT.with_max_frames(2204);
    assert_eq!(
        flac(FLAC, &short).err(),
        Some(Error::TooLong {
            frames: 2205,
            limit: 2204
        }),
        "refused as it opens, by its length"
    );
    assert!(flac(FLAC, &Limits::DEFAULT.with_max_frames(2205)).is_ok());
    // Its length unsaid, the frames decoded count.
    let unsaid = flac_without_length();
    let refused = flac(&unsaid, &Limits::DEFAULT.with_max_frames(100));
    assert!(
        matches!(refused, Err(Error::TooLong { limit: 100, .. })),
        "{refused:?}"
    );
    let slow = Limits::DEFAULT.with_max_rate(22_050);
    assert!(matches!(
        FlacSource::new(FLAC, &slow).err(),
        Some(Error::Rate { rate: 44_100, .. })
    ));
}

/// Its length unsaid, a file of exactly the limit's frames is read whole: only one
/// more is too long.
#[test]
fn a_flac_file_decoded_to_exactly_the_limit_is_read() {
    let unsaid = flac_without_length();
    // The source counts what it decodes itself, not only `read_all`.
    let short = Limits::DEFAULT.with_max_frames(2204);
    let mut source = FlacSource::new(&unsaid[..], &short).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        source.read(&mut vec![0; 2 * 4096]),
        Err(Error::TooLong {
            frames: 2205,
            limit: 2204
        })
    );
    let exact = Limits::DEFAULT.with_max_frames(2205);
    let pcm = flac(&unsaid, &exact).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pcm.frames(), 2205);
    assert!(matches!(
        flac(&unsaid, &Limits::DEFAULT.with_max_frames(2204)),
        Err(Error::TooLong { limit: 2204, .. })
    ));
}

/// One read with room for the whole sound gives it all at once, and the next
/// gives nothing.
#[test]
fn a_first_read_gives_all_it_has_room_for() {
    let mut flac = FlacSource::new(FLAC, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    let mut out = vec![0; 2 * 4096];
    assert_eq!(flac.read(&mut out), Ok(2205));
    assert_eq!(flac.read(&mut out), Ok(0));
    let mut mp3 = Mp3Source::new(MP3, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(mp3.read(&mut out), Ok(2205));
    assert_eq!(mp3.read(&mut out), Ok(0));
}

#[test]
fn a_flac_read_without_room_for_a_frame_says_so() {
    let mut source = FlacSource::new(FLAC, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        source.read(&mut [0; 1]),
        Err(Error::NoRoom {
            samples: 1,
            channels: 2
        })
    );
}

#[test]
fn broken_flac_bytes_are_an_error() {
    for bytes in [
        &b""[..],
        b"fLaC",
        b"junk",
        &FLAC[..40],
        &[0xff; 64],
        b"ID3\x04",
    ] {
        let opened = FlacSource::new(bytes, &Limits::default());
        assert!(
            matches!(opened.err(), Some(Error::Malformed { format: "FLAC", .. })),
            "{bytes:?}"
        );
    }
}

#[test]
fn a_flac_file_cut_anywhere_is_an_error_or_less_never_more() {
    let whole = flac_whole(FLAC);
    let mut cut_in_a_frame = 0;
    for cut in 0..FLAC.len() {
        match flac(&FLAC[..cut], &Limits::default()) {
            Ok(pcm) => assert!(whole.starts_with(pcm.samples()), "{cut}"),
            Err(Error::Malformed { .. }) => cut_in_a_frame += 1,
            Err(other) => panic!("{cut}: {other}"),
        }
    }
    assert!(cut_in_a_frame > 0);
}

#[test]
fn after_an_error_a_flac_source_gives_nothing_more() {
    // The metadata whole, the first frame cut short.
    let cut = &FLAC[..FLAC.len() - 10];
    let mut source = FlacSource::new(cut, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    let mut out = vec![0; 2 * 2205];
    let first = source.read(&mut out);
    assert!(matches!(first, Err(Error::Malformed { .. })), "{first:?}");
    let again = source.read(&mut out);
    assert!(
        matches!(&again, Err(Error::Malformed { reason, .. }) if reason.contains("failed earlier")),
        "{again:?}"
    );
}

// -- MP3 --

#[test]
fn an_mp3_files_samples_are_its_library_ones_gapless_in_any_chunks() {
    for fixture in [MP3, MP3_UNTAGGED] {
        let want = mp3_whole(fixture);
        assert!(want.iter().any(|&sample| sample != 0), "a tone");
        // Mono: a sample a frame, as many as the library counts.
        let frames = want.len() as u64;
        let counted = nanomp3::SliceReader::<i16>::new(fixture).total_samples();
        assert_eq!(counted, Some(frames));
        for room in [1, 3, 64, 1153, 4096, 20_000] {
            let mut source =
                Mp3Source::new(fixture, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(source.format().rate, 44_100);
            assert_eq!(source.format().channels, Channels::Mono);
            assert_eq!(source.total_frames(), Some(frames));
            assert_eq!(in_chunks(&mut source, room), want, "{room}");
            let mut out = [0; 4];
            assert_eq!(source.read(&mut out), Ok(0), "it stays ended");
        }
    }
    // The LAME tag says the encoder's padding: what is left is the tone.
    assert_eq!(mp3_whole(MP3).len(), 2205);
}

/// Without the walk over the headers, the samples are the same, and the length is
/// only what a LAME tag says.
#[test]
fn an_unscanned_mp3_source_reads_the_same_and_knows_only_a_tags_length() {
    for (fixture, total) in [(MP3, Some(2205)), (MP3_UNTAGGED, None)] {
        let mut source =
            Mp3Source::unscanned(fixture, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(source.total_frames(), total);
        assert_eq!(in_chunks(&mut source, 777), mp3_whole(fixture));
    }
    // Its length unsaid, the frames decoded count.
    let limits = Limits::DEFAULT.with_max_frames(100);
    let mut source = Mp3Source::unscanned(MP3_UNTAGGED, &limits).unwrap_or_else(|e| panic!("{e}"));
    let refused = read_all(&mut source, &limits);
    assert!(
        matches!(refused, Err(Error::TooLong { limit: 100, .. })),
        "{refused:?}"
    );
}

#[test]
fn an_mp3_file_decoded_to_exactly_the_limit_is_read() {
    let frames = mp3_whole(MP3_UNTAGGED).len() as u64;
    let exact = Limits::DEFAULT.with_max_frames(frames);
    let mut source = Mp3Source::unscanned(MP3_UNTAGGED, &exact).unwrap_or_else(|e| panic!("{e}"));
    let pcm = read_all(&mut source, &exact).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pcm.frames(), frames);
    let short = Limits::DEFAULT.with_max_frames(frames - 1);
    // The source counts what it decodes itself, not only `read_all`.
    let mut source = Mp3Source::unscanned(MP3_UNTAGGED, &short).unwrap_or_else(|e| panic!("{e}"));
    let room = usize::try_from(frames).unwrap_or(0) + 64;
    assert_eq!(
        source.read(&mut vec![0; room]),
        Err(Error::TooLong {
            frames,
            limit: frames - 1
        })
    );
    let mut source = Mp3Source::unscanned(MP3_UNTAGGED, &short).unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        read_all(&mut source, &short),
        Err(Error::TooLong { .. })
    ));
}

#[test]
fn an_mp3_read_without_room_for_a_frame_says_so() {
    let mut source = Mp3Source::new(MP3, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        source.read(&mut []),
        Err(Error::NoRoom {
            samples: 0,
            channels: 1
        })
    );
}

#[test]
fn an_mp3_file_is_held_to_the_limits() {
    assert_eq!(
        mp3(MP3, &Limits::DEFAULT.with_max_frames(2204)).err(),
        Some(Error::TooLong {
            frames: 2205,
            limit: 2204
        })
    );
    assert!(mp3(MP3, &Limits::DEFAULT.with_max_frames(2205)).is_ok());
    let slow = Limits::DEFAULT.with_max_rate(22_050);
    assert!(matches!(
        Mp3Source::new(MP3, &slow).err(),
        Some(Error::Rate { rate: 44_100, .. })
    ));
}

#[test]
fn broken_mp3_bytes_are_an_error() {
    for bytes in [&b""[..], b"ID3", b"junk", b"fLaC", &[0xff; 64]] {
        let opened = Mp3Source::new(bytes, &Limits::default());
        assert!(
            matches!(opened.err(), Some(Error::Malformed { format: "MP3", .. })),
            "{bytes:?}"
        );
    }
}

#[test]
fn an_mp3_file_cut_anywhere_is_an_error_or_less() {
    for cut in 0..MP3.len() {
        // A cut frame is skipped, as the library resynchronizes: no more is made up.
        if let Ok(pcm) = mp3(&MP3[..cut], &Limits::default()) {
            assert!(pcm.samples().len() <= 2205, "{cut}");
        }
    }
}

proptest! {
    /// Random bytes after each format's start never panic, whatever they give.
    #[test]
    fn random_bytes_after_a_magic_never_panic(
        magic in prop::sample::select(vec![&b"fLaC"[..], b"ID3", &[0xff, 0xfb], &[0xff, 0xf3]]),
        rest in proptest::collection::vec(any::<u8>(), 0..2048),
        room in 1usize..300,
    ) {
        let mut bytes = magic.to_vec();
        bytes.extend_from_slice(&rest);
        let limits = Limits::DEFAULT.with_max_frames(1 << 20);
        if let Ok(mut source) = FlacSource::new(&bytes[..], &limits) {
            drain(&mut source, room);
        }
        if let Ok(mut source) = Mp3Source::new(&bytes[..], &limits) {
            drain(&mut source, room);
        }
    }

    /// The fixtures with bytes changed past their start never panic either.
    #[test]
    fn damaged_fixtures_never_panic(
        at in 4usize..800,
        value: u8,
        room in 1usize..300,
    ) {
        let limits = Limits::DEFAULT.with_max_frames(1 << 20);
        for fixture in [FLAC, MP3, MP3_UNTAGGED] {
            let mut bytes = fixture.to_vec();
            let at = at % bytes.len();
            bytes[at] = value;
            if let Ok(mut source) = FlacSource::new(&bytes[..], &limits) {
                drain(&mut source, room);
            }
            if let Ok(mut source) = Mp3Source::new(&bytes[..], &limits) {
                drain(&mut source, room);
            }
        }
    }
}

/// Reads `source` until it ends or fails, at most a second of sound.
fn drain(source: &mut impl Source, room: usize) {
    let mut out = vec![0; room.max(2)];
    for _ in 0..44_100 {
        match source.read(&mut out) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
    }
}
