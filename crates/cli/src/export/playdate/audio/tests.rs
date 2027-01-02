//! The Playdate's audio bake, on tones and files made here.

use std::borrow::Cow;
use std::f64::consts::TAU;

use shuyi_assets::audio::{AudioManifest, Bytes, CreditRef, Files, MusicCue, SoundCue};

use std::io::Cursor;

use shuyi_sound::vorbis::VorbisSource;
use shuyi_sound::wav::WavSource;
use shuyi_sound::{Limits, Source, read_all};

use super::*;

/// A 440 Hz tone, `len` samples at 44.1 kHz, at half volume.
fn tone(len: usize) -> Vec<i16> {
    (0..len)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let t = i as f64 / f64::from(SAMPLE_RATE);
            #[allow(clippy::cast_possible_truncation)]
            let s = ((TAU * 440.0 * t).sin() * 16_000.0) as i16;
            s
        })
        .collect()
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// The samples of an ADPCM WAV written by [`adpcm_wav`], as the standard IMA
/// decoder reads them (blocks only, padding included).
fn decode_adpcm(wav: &[u8]) -> Vec<i16> {
    let data = &wav[60..];
    let mut out = Vec::new();
    for block in data.chunks(BLOCK_BYTES) {
        let first = i16::from_le_bytes([block[0], block[1]]);
        let mut coder = Coder {
            predictor: i32::from(first),
            index: i32::from(block[2]),
        };
        out.push(first);
        for &byte in &block[4..] {
            out.push(coder.decode(byte & 0x0f));
            out.push(coder.decode(byte >> 4));
        }
    }
    out
}

/// `samples` (interleaved, `channels`) as a 16-bit PCM WAV.
fn pcm_wav(samples: &[i16], channels: u16) -> Vec<u8> {
    let spec = hound::WavSpec {
        channels,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for &s in samples {
        writer.write_sample(s).unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

/// The test tone through the whole conversion: its WAV header, its length and
/// its sound.
#[test]
fn a_test_tone_becomes_an_ima_adpcm_wav_with_its_length() {
    // 1.5 blocks: the last is padded.
    let samples = tone(BLOCK_SAMPLES * 3 / 2);
    let pcm = pcm_wav(&samples, 1);
    let decoded = decode("tone.wav", &pcm).unwrap();
    assert_eq!(decoded, samples);
    let wav = adpcm_wav(&decoded);
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(u32_at(&wav, 4) as usize, wav.len() - 8);
    assert_eq!(&wav[8..16], b"WAVEfmt ");
    assert_eq!(u32_at(&wav, 16), 20);
    assert_eq!(u16_at(&wav, 20), 0x11, "IMA ADPCM");
    assert_eq!(u16_at(&wav, 22), 1, "mono");
    assert_eq!(u32_at(&wav, 24), 44_100);
    assert_eq!(u32_at(&wav, 28), 22_125);
    assert_eq!(u16_at(&wav, 32), 1024);
    assert_eq!(u16_at(&wav, 34), 4);
    assert_eq!(u16_at(&wav, 36), 2);
    assert_eq!(u16_at(&wav, 38), 2041);
    assert_eq!(&wav[40..44], b"fact");
    assert_eq!(u32_at(&wav, 48) as usize, samples.len());
    assert_eq!(&wav[52..56], b"data");
    assert_eq!(u32_at(&wav, 56) as usize, 2 * BLOCK_BYTES);
    assert_eq!(wav.len(), 60 + 2 * BLOCK_BYTES);
    // It sounds like the tone: once the coder has caught up with the tone's
    // start, each sample is close; the padding is silent.
    let back = decode_adpcm(&wav);
    assert_eq!(back.len(), 2 * BLOCK_SAMPLES);
    let worst = samples
        .iter()
        .zip(&back)
        .skip(64)
        .map(|(a, b)| (i32::from(*a) - i32::from(*b)).abs())
        .max()
        .unwrap();
    assert!(worst < 300, "{worst}");
    assert!(back[samples.len() + 64..].iter().all(|s| s.abs() < 64));
}

/// The standard IMA ADPCM tables and steps, worked by hand: the step at index
/// 10 is 19.
#[test]
fn the_coder_follows_the_ima_standard() {
    let at = |index| Coder {
        predictor: 100,
        index,
    };
    // Codes 0–3 step the index down one; 4–7 up 2, 4, 6, 8.
    for (code, index) in [
        (0, 9),
        (1, 9),
        (2, 9),
        (3, 9),
        (4, 12),
        (5, 14),
        (6, 16),
        (7, 18),
    ] {
        let mut coder = at(10);
        coder.decode(code);
        assert_eq!(coder.index, index, "code {code}");
    }
    // 7: 19/8 + 19 + 19/2 + 19/4 = 2 + 19 + 9 + 4; 15 is its negative.
    assert_eq!(at(10).decode(7), 134);
    assert_eq!(at(10).decode(15), 66);
    assert_eq!(at(10).decode(0), 102);
    // The same sample again is code 0, not a negative 0.
    assert_eq!(at(10).encode(100), 0);
    assert_eq!(at(10).encode(134), 7);
    assert_eq!(at(10).encode(66), 15);
    // A byte holds two codes, the first in its low half.
    let wav = adpcm_wav(&[0, 34, -34]);
    assert_eq!(wav[64] & 0x0f, 7);
    assert_eq!(wav[64] >> 4, 0x0f);
}

#[test]
fn a_block_starts_with_its_first_sample_exactly() {
    let samples = tone(BLOCK_SAMPLES * 2);
    let back = decode_adpcm(&adpcm_wav(&samples));
    assert_eq!(back[0], samples[0]);
    assert_eq!(back[BLOCK_SAMPLES], samples[BLOCK_SAMPLES]);
    // Nothing at all is still one (silent) block.
    let empty = adpcm_wav(&[]);
    assert_eq!(empty.len(), 60 + BLOCK_BYTES);
    assert_eq!(u32_at(&empty, 48), 0);
    // A full-scale square wave never wraps around: once caught up, each half
    // stays on its side.
    let square: Vec<i16> = (0..4000)
        .map(|i| if i / 50 % 2 == 0 { i16::MAX } else { i16::MIN })
        .collect();
    let back = decode_adpcm(&adpcm_wav(&square));
    assert!(back[90..100].iter().all(|&s| s < -20_000));
    assert!(back[140..150].iter().all(|&s| s > 20_000));
}

#[test]
fn stereo_is_averaged_and_float_is_scaled() {
    let pcm = pcm_wav(&[100, 300, -100, -301, 7, 7], 2);
    assert_eq!(decode("a.wav", &pcm), Ok(vec![200, -200, 7]));
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for s in [0.0f32, 0.5, -1.0, 2.0] {
        writer.write_sample(s).unwrap();
    }
    writer.finalize().unwrap();
    assert_eq!(
        decode("f.wav", &bytes.into_inner()),
        Ok(vec![0, 16_384, -32_767, 32_767])
    );
}

#[test]
fn a_flac_or_mp3_sound_is_baked_from_its_samples() {
    let flac = include_bytes!("../../../../../assets/tests/fixtures/formats/tone.flac");
    // 50 ms of stereo, averaged to mono.
    let mono = decode("sfx/tone.flac", flac).unwrap();
    assert_eq!(mono.len(), 2205);
    let mp3 = include_bytes!("../../../../../assets/tests/fixtures/formats/tone.mp3");
    assert_eq!(decode("sfx/tone.mp3", mp3).map(|s| s.len()), Ok(2205));
    // A hook's WAV under a FLAC's name is read as the WAV it is.
    let pcm = pcm_wav(&[5, 6], 1);
    assert_eq!(decode("sfx/hooked.flac", &pcm), Ok(vec![5, 6]));
    let broken = decode("sfx/broken.flac", &flac[..40]).unwrap_err();
    assert!(
        broken.starts_with("sfx/broken.flac: not a readable FLAC file"),
        "{broken}"
    );
}

#[test]
fn a_sound_effect_is_baked_from_its_render() {
    let coin = shuyi_assets::sfx::preset_source("coin").unwrap().as_bytes();
    let def = shuyi_assets::sfx::preset("coin", 0).unwrap();
    let samples = shuyi_assets::sfx::render(&def);
    assert_eq!(decode("sfx/coin.sfx.ron", coin), Ok(samples.clone()));
    // Rendered already by a hook (`audio::playable`), the same.
    let wav = shuyi_assets::sfx::to_wav(&samples);
    assert_eq!(decode("sfx/coin.sfx.ron", &wav), Ok(samples));
    let broken = decode("sfx/bad.sfx.ron", b"(wave: Sine)").unwrap_err();
    assert!(broken.starts_with("sfx/bad.sfx.ron: line 1: "), "{broken}");
}

#[test]
fn a_file_it_cannot_play_is_an_error_naming_it() {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 96_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = Cursor::new(Vec::new());
    hound::WavWriter::new(&mut bytes, spec)
        .unwrap()
        .finalize()
        .unwrap();
    assert_eq!(
        decode("slow.wav", &bytes.into_inner()),
        Err("slow.wav: 96000 Hz; must be 22050, 24000, 32000, 44100 or 48000 Hz".to_owned())
    );
    let eight = hound::WavSpec {
        bits_per_sample: 8,
        sample_rate: SAMPLE_RATE,
        ..spec
    };
    let mut bytes = Cursor::new(Vec::new());
    hound::WavWriter::new(&mut bytes, eight)
        .unwrap()
        .finalize()
        .unwrap();
    // An 8-bit WAV is one the desktop plays, so it bakes (ticket 3393).
    assert_eq!(decode("byte.wav", &bytes.into_inner()), Ok(Vec::new()));
    let not_ogg = decode("x.ogg", b"not ogg").unwrap_err();
    assert!(not_ogg.starts_with("x.ogg: "), "{not_ogg}");
    let not_wav = decode("x.wav", b"not wav").unwrap_err();
    assert!(not_wav.starts_with("x.wav: "), "{not_wav}");
}

/// A sound file of the game's: `sfx/gone.wav` isn't there.
fn sound(file: &str) -> Bytes {
    (file != "sfx/gone.wav").then(|| Cow::Owned(file.as_bytes().to_vec()))
}

fn shown(file: &str) -> String {
    format!("base/{file}")
}

fn left_out(file: &str) -> bool {
    file == "sfx/out.wav"
}

fn music(file: &str) -> Bytes {
    (file == "theme.ogg").then_some(Cow::Borrowed(b"theme" as &[u8]))
}

/// The manifest with `sounds` as one cue each, and the track `theme`.
fn manifest(sounds: &[&str]) -> AudioManifest {
    let mut m = AudioManifest::default();
    for (at, file) in sounds.iter().enumerate() {
        let cue = SoundCue::new(vec![(*file).to_owned()], 100, CreditRef::Own);
        m.sounds.insert(format!("cue{at}"), cue);
    }
    let track = MusicCue::new("theme.ogg".into(), 1000, CreditRef::Own);
    m.music.insert("theme".into(), track);
    m
}

fn audio(sounds: &[&str]) -> GameAudio {
    let files = Files::new(&sound, &shown, &left_out, "music").with_music(Some(&music));
    GameAudio::new(manifest(sounds), files)
}

#[test]
fn each_sound_file_goes_once_and_each_track_of_what_ships() {
    let audio = audio(&["sfx/a.wav", "sfx/b.ogg", "sfx/a.wav", "sfx/out.wav"]);
    let jobs = jobs(&audio, Path::new("/game")).unwrap();
    let outs: Vec<&str> = jobs.iter().map(|job| job.out.as_str()).collect();
    assert_eq!(
        outs,
        ["audio/sfx/a.wav", "audio/sfx/b.wav", "music/theme.wav"]
    );
    assert_eq!(jobs[0].name, "base/sfx/a.wav");
    assert_eq!(jobs[0].bytes, b"sfx/a.wav");
    assert_eq!(jobs[2].name, "music/theme.ogg");
    assert_eq!(jobs[2].bytes, b"theme");
}

#[test]
fn a_track_the_game_leaves_out_of_what_ships_is_not_baked() {
    let mut audio = audio(&[]);
    audio.manifest.music.clear();
    assert_eq!(jobs(&audio, Path::new("/game")), Ok(Vec::new()));
}

#[test]
fn a_file_that_is_not_there_is_an_error_naming_it() {
    assert_eq!(
        jobs(&audio(&["sfx/gone.wav"]), Path::new("/game")),
        Err("sound \"cue0\": base/sfx/gone.wav: no such file".to_owned())
    );
    // The game can't read its music folder: it is beside its project.
    let mut unseen = audio(&[]);
    unseen.files.music = None;
    assert_eq!(
        jobs(&unseen, Path::new("/nowhere")),
        Err("music \"theme\": music/theme.ogg: no such file".to_owned())
    );
}

#[test]
fn two_files_on_one_path_are_an_error() {
    assert_eq!(
        jobs(&audio(&["sfx/a.wav", "sfx/a.ogg"]), Path::new("/game")),
        Err(
            "base/sfx/a.wav and base/sfx/a.ogg would both be audio/sfx/a.wav on the Playdate"
                .to_owned()
        )
    );
}

#[test]
fn the_bake_is_cached_by_what_the_source_holds() {
    let dir = std::env::temp_dir().join(format!("shuyi-playdate-audio-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let cache = cache_dir(&dir);
    assert!(cache.ends_with(format!("audio-v{FORMAT}")));
    let into = dir.join("Source");
    let job = |bytes: Vec<u8>| Job {
        name: "beep.wav".to_owned(),
        bytes,
        out: "audio/beep.wav".to_owned(),
    };
    let first = job(pcm_wav(&tone(3000), 1));
    bake(std::slice::from_ref(&first), &cache, &into).unwrap();
    let out = into.join("audio/beep.wav");
    assert_eq!(
        fs::metadata(&out).unwrap().len(),
        60 + 2 * BLOCK_BYTES as u64
    );
    // The same source again doesn't decode: the cached file is used.
    let key = fs::read_dir(&cache)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    write(&key, b"cached").unwrap();
    bake(std::slice::from_ref(&first), &cache, &into).unwrap();
    assert_eq!(fs::read(&out).unwrap(), b"cached");
    // Another source is baked anew.
    bake(&[job(pcm_wav(&tone(10), 1))], &cache, &into).unwrap();
    assert_eq!(fs::metadata(&out).unwrap().len(), 60 + BLOCK_BYTES as u64);
    assert!(bake(&[job(b"not wav".to_vec())], &cache, &into).is_err());
    let _ = fs::remove_dir_all(&dir);
}

/// The sound-parity corpus's Ogg files (ticket 3393).
const ONE_PAGE: &[u8] = include_bytes!("../../../../../../tools/sound-parity/corpus/fmt_22k_m.ogg");
const PAGED: &[u8] = include_bytes!("../../../../../../tools/sound-parity/corpus/fmt_44k_s.ogg");

/// The CRC-32 of an Ogg page: polynomial `0x04c11db7`, not reflected, over the
/// page with its checksum field at 0.
fn ogg_crc(page: &[u8]) -> u32 {
    page.iter().fold(0, |crc, &byte| {
        (0..8).fold(crc ^ (u32::from(byte) << 24), |crc, _| {
            if crc & 0x8000_0000 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ 0x04c1_1db7
            }
        })
    })
}

/// [`ONE_PAGE`] (22,050 frames, all on one page) saying it is at `rate`.
fn one_page_at(rate: u32) -> Vec<u8> {
    let mut bytes = ONE_PAGE.to_vec();
    // The identification header's rate, in the first page, which is its
    // 27-byte header, one segment length and the 30-byte packet.
    bytes[40..44].copy_from_slice(&rate.to_le_bytes());
    let page = 28 + usize::from(bytes[27]);
    bytes[22..26].fill(0);
    let crc = ogg_crc(&bytes[..page]);
    bytes[22..26].copy_from_slice(&crc.to_le_bytes());
    bytes
}

/// What the desktop plays of `bytes`, mixed to mono: the adapters' own reading.
fn played(mut source: impl Source) -> Vec<i16> {
    let channels = source.format().channels.count();
    let pcm = read_all(&mut source, &Limits::DEFAULT).unwrap();
    mono(pcm.samples(), channels)
}

#[test]
fn an_ogg_file_of_one_page_of_sound_bakes_to_where_it_ends() {
    let bytes = one_page_at(SAMPLE_RATE);
    let samples = decode("one.ogg", &bytes).unwrap();
    assert_eq!(samples.len(), 22_050);
    assert_eq!(u32_at(&adpcm_wav(&samples), 48), 22_050);
}

/// A WAV of `bits`-bit samples (`float` for 32-bit floats) at 44.1 kHz.
fn wav_of(bits: u16, float: bool, channels: u16) -> Vec<u8> {
    let spec = hound::WavSpec {
        channels,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: bits,
        sample_format: if float {
            hound::SampleFormat::Float
        } else {
            hound::SampleFormat::Int
        },
    };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    // The whole range of the width, in steps that fill its low bits too.
    let full = 1i64 << (bits - 1);
    for i in 0..600i64 {
        let value = (i * (full / 97 + 1)) % (2 * full) - full;
        let value = i32::try_from(value).unwrap();
        match (float, bits) {
            (true, _) => {
                #[allow(clippy::cast_precision_loss)]
                let s = value as f32 / full as f32 * 1.5;
                writer.write_sample(s).unwrap();
            }
            (false, 8) => writer.write_sample(i8::try_from(value).unwrap()).unwrap(),
            (false, _) => writer.write_sample(value).unwrap(),
        }
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

/// The guard against a second reader (AGENTS.md rule 14): each kind of WAV, and
/// each Ogg file of the corpus at 44.1 kHz, bakes to the samples the desktop's
/// adapters read.
#[test]
fn every_wav_and_ogg_bakes_to_what_the_desktop_plays() {
    for (bits, float) in [
        (8, false),
        (16, false),
        (24, false),
        (32, false),
        (32, true),
    ] {
        for channels in [1, 2] {
            let bytes = wav_of(bits, float, channels);
            let name = format!("{bits}-{float}-{channels}.wav");
            let source = WavSource::new(&bytes[..], &Limits::DEFAULT).unwrap();
            assert_eq!(decode(&name, &bytes), Ok(played(source)), "{name}");
        }
    }
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/sound-parity/corpus");
    let mut seen = 0;
    let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(corpus)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext == "ogg" || ext == "wav")
        })
        .map(|path| (path.display().to_string(), fs::read(&path).unwrap()))
        .collect();
    files.push(("one.ogg".to_owned(), one_page_at(SAMPLE_RATE)));
    for (name, bytes) in files {
        let want = if Path::new(&name).extension().is_some_and(|ext| ext == "wav") {
            let source = WavSource::new(&bytes[..], &Limits::DEFAULT).unwrap();
            (source.format().rate == SAMPLE_RATE).then(|| played(source))
        } else {
            let source = VorbisSource::new(&bytes[..], &Limits::DEFAULT).unwrap();
            (source.format().rate == SAMPLE_RATE).then(|| played(source))
        };
        if let Some(want) = want {
            assert_eq!(decode(&name, &bytes), Ok(want), "{name}");
            seen += 1;
        }
    }
    // `fmt_44k_s`, `intro_loop`, `long`, two music files and the one made here.
    assert!(seen >= 6, "{seen}");
}

/// A 16-bit WAV and an Ogg file of several pages bake to the bytes they did
/// before the export read them with the adapters: the WAV's CRC-32 taken then,
/// and the Ogg file's packets as `lewton` gives them, which is how it was read.
/// Not a CRC-32: a decoder's floats may round apart on another system.
#[test]
fn a_16_bit_wav_and_a_paged_ogg_bake_to_the_bytes_they_did() {
    let samples: Vec<i16> = (0..10_000i32)
        .map(|i| i16::try_from(i * 331 % 30_000 - 15_000).unwrap())
        .collect();
    let bake = |name, bytes: &[u8]| adpcm_wav(&decode(name, bytes).unwrap());
    let wav = bake("a.wav", &pcm_wav(&samples, 2));
    assert_eq!(crc32fast::hash(&wav), 0xe9b3_d7c4);
    let mut reader = lewton::inside_ogg::OggStreamReader::new(Cursor::new(PAGED)).unwrap();
    let mut old = Vec::new();
    while let Some(packet) = reader.read_dec_packet_itl().unwrap() {
        old.extend(packet);
    }
    assert_eq!(bake("a.ogg", PAGED), adpcm_wav(&mono(&old, 2)));
}

#[test]
fn a_damaged_ogg_file_is_an_error_never_a_panic() {
    // Cut inside each header, and every byte of the setup header's page flipped.
    for cut in [0, 4, 27, 60, 200, 1000] {
        let error = decode("cut.ogg", &PAGED[..cut]).unwrap_err();
        assert!(error.starts_with("cut.ogg: "), "{error}");
    }
    for at in (0..PAGED.len()).step_by(53) {
        let mut bytes = PAGED.to_vec();
        bytes[at] ^= 0xff;
        // An error or samples; a panic fails the test.
        let _ = decode("flipped.ogg", &bytes);
    }
}

/// A 16-bit WAV of `samples` at `rate`.
fn wav_at(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let mut bytes = pcm_wav(samples, channels);
    let second = rate * 2 * u32::from(channels);
    bytes[24..28].copy_from_slice(&rate.to_le_bytes());
    bytes[28..32].copy_from_slice(&second.to_le_bytes());
    bytes
}

#[test]
fn a_file_at_another_accepted_rate_is_resampled_then_mixed_to_mono() {
    // A tenth of a second at 22.05, 24 (mono) and 48 kHz.
    for (rate, channels) in [(22_050, 2), (24_000, 1), (48_000, 2)] {
        let frames = rate / 10;
        let samples: Vec<i16> = (0..frames * u32::from(channels))
            .map(|i| i16::try_from(i % 3_000).unwrap())
            .collect();
        let baked = decode("a.wav", &wav_at(rate, channels, &samples)).unwrap();
        let of = shuyi_sound::Channels::from_count(channels.into()).unwrap();
        let want = resample(&samples, of, rate, SAMPLE_RATE);
        assert_eq!(baked, mono(&want, channels), "{rate}");
        assert_eq!(baked.len(), 4_410, "{rate}");
    }
}

#[test]
fn a_48_khz_ogg_bakes_at_44_1_khz_and_is_listed_cached_or_not() {
    let dir = std::env::temp_dir().join(format!("shuyi-bake-rates-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let job = Job {
        name: "audio/fast.ogg".to_owned(),
        bytes: one_page_at(48_000),
        out: "audio/fast.wav".to_owned(),
    };
    for into in [dir.join("first"), dir.join("second")] {
        bake(std::slice::from_ref(&job), &dir.join("cache"), &into).unwrap();
        let wav = fs::read(into.join("audio/fast.wav")).unwrap();
        assert_eq!(u32_at(&wav, 24), 44_100);
        assert_eq!(u32_at(&wav, 48), 22_050 * 44_100 / 48_000);
        assert_eq!(
            fs::read_to_string(into.join(RESAMPLED)).unwrap(),
            "audio/fast.ogg: 48000 Hz to 44100 Hz\n"
        );
    }
    // Nothing resampled, nothing listed.
    let job = Job {
        name: "audio/slow.wav".to_owned(),
        bytes: pcm_wav(&[1, 2], 1),
        ..job
    };
    bake(&[job], &dir.join("cache"), &dir.join("third")).unwrap();
    assert!(!dir.join("third").join(RESAMPLED).exists());
    let _ = fs::remove_dir_all(&dir);
}
