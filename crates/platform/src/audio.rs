//! [`Audio`]: the sound device a backend gives the engine, and the frame of
//! audio [`App`](crate::App) hands it ([`AudioFrame`]).
//!
//! The screens' requests name the game's voice clips by its own variant
//! type; what reaches the device names their files ([`SoundRequest`]), so
//! a backend is the same for every game. A sound's file and volume are
//! picked before the device, by the cue rules ([`cues`], ADR-0139), so every
//! backend plays the same; the rules of playing (fades, the music clock) are
//! [`player`]'s, so a backend writes only its small
//! [`Backend`](player::Backend) trait.

pub mod cues;
pub mod player;

pub use cues::CopyId;

use crate::alloc_prelude::*;

use shuyi_assets::audio::MAX_VOLUME;
use shuyi_assets::voice::{ClipVariant, clip_file};
use shuyi_ui::audio::{AudioRequest, Gains, MusicCommand, SharedSamples, SoundId};

use crate::platform::Millis;

/// A sound or voice request as the device gets it: a screen's
/// [`AudioRequest`] with each voice clip named by its file in the game's
/// voice folder ([`clip_file`]). The music's requests are already
/// [`MusicCommand`]s.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[non_exhaustive]
pub enum SoundRequest {
    /// Play file `variant` of a sound cue once, at `volume` (0–1) times
    /// `cue_volume`: the cue rules picked both ([`cues`], ADR-0139), and a
    /// backend plays what it is told. It is the copy `copy`, which
    /// [`StopCopy`](Self::StopCopy) may stop alone before it ends. Build it
    /// with [`SoundRequest::sound`], [`with_pick`](Self::with_pick) and
    /// [`with_copy`](Self::with_copy) (ADR-0039).
    #[non_exhaustive]
    Sound {
        /// The sound cue.
        cue: String,
        /// A multiplier on `cue_volume`, 0–1.
        volume: f32,
        /// The file it plays: an index into the cue's `files` (0 by
        /// default).
        variant: usize,
        /// The cue's volume this play picked, in percent (100 by default).
        /// A sound the game added plays at its own volume, full, whatever
        /// this says.
        cue_volume: u8,
        /// Which copy of the cue this play is, as the cue rules count them
        /// ([`CopyId::NONE`] by default: one no rules counted, which nothing
        /// stops alone).
        copy: CopyId,
    },
    /// Stop the copy `copy` of a sound cue alone, at once: the cue rules
    /// cut it to make room for another play (ADR-0139 §4). The other copies
    /// of its file play on, and a copy that has ended already is no error.
    StopCopy {
        /// The copy, as its [`Sound`](Self::Sound) said.
        copy: CopyId,
    },
    /// Play file `variant` of a sound cue until [`Stop`](Self::Stop) of its
    /// `id`, at `volume` times `cue_volume`: looped if the cue says so, else
    /// once. Build it with [`SoundRequest::start`] and
    /// [`with_pick`](Self::with_pick) (ADR-0039).
    #[non_exhaustive]
    Start {
        /// Its handle.
        id: SoundId,
        /// The sound cue.
        cue: String,
        /// A multiplier on `cue_volume`, 0–1.
        volume: f32,
        /// The file it plays: an index into the cue's `files` (0 by
        /// default).
        variant: usize,
        /// The cue's volume this play picked, in percent (100 by default).
        cue_volume: u8,
    },
    /// Stop the sound started as `id`, at once: that one playback, not the
    /// cue's others.
    Stop {
        /// Its handle.
        id: SoundId,
    },
    /// Set the volume of the sound started as `id`.
    Volume {
        /// Its handle.
        id: SoundId,
        /// The new multiplier on the cue's volume, 0–1.
        volume: f32,
    },
    /// Pause every sound started with a handle that is playing now; one
    /// started after it plays. Sound cues played once, the music and the
    /// voice go on. A sound paused keeps the volume it is given and sounds
    /// at it when it resumes; one stopped while paused is gone.
    PauseSounds,
    /// Resume the sounds [`PauseSounds`](Self::PauseSounds) paused.
    ResumeSounds,
    /// Say a line: play its clip once, stopping the voice that is playing.
    /// Build it with [`SoundRequest::voice`] (ADR-0039).
    #[non_exhaustive]
    Voice {
        /// The clip's file in the voice folder.
        clip: String,
    },
    /// Stop the voice that is playing, if any.
    StopVoice,
    /// The clips a scene will ask for, in order, so the device can load
    /// the next few ahead. Replaces the list sent before.
    PreloadVoices {
        /// Their files, in the order they are expected.
        clips: Vec<String>,
    },
    /// The clips to keep loaded until the next such request, whichever is
    /// asked for, beside the [`PreloadVoices`](Self::PreloadVoices) list.
    /// Replaces the set sent before; an empty one lets them go.
    KeepVoices {
        /// Their files, in no particular order.
        clips: Vec<String>,
    },
    /// Make `samples` the sound cue `cue`, which the manifest doesn't have:
    /// [`Sound`](Self::Sound) and [`Start`](Self::Start) of it play it at its
    /// own volume, full, once. A cue added before is replaced. Build it with
    /// [`SoundRequest::add`] (ADR-0039). A record of it holds the samples'
    /// rate, channels and frames, not the samples.
    #[non_exhaustive]
    Add {
        /// The sound cue.
        cue: String,
        /// Its samples.
        #[serde(serialize_with = "samples_summary")]
        samples: SharedSamples,
    },
    /// Forget the sound cue `cue` that [`Add`](Self::Add) made, stopping
    /// what plays it.
    Remove {
        /// The sound cue.
        cue: String,
    },
}

/// `samples` as a record writes it: its rate, channels and frames.
fn samples_summary<S: serde::Serializer>(
    samples: &SharedSamples,
    out: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeStruct;
    let mut summary = out.serialize_struct("Samples", 3)?;
    summary.serialize_field("rate", &samples.rate())?;
    summary.serialize_field("channels", &samples.channels())?;
    summary.serialize_field("frames", &samples.frames())?;
    summary.end()
}

impl SoundRequest {
    /// A [`Sound`](Self::Sound) of `cue` at `volume`: its first file, at
    /// full volume, until [`with_pick`](Self::with_pick) says otherwise.
    pub fn sound(cue: impl Into<String>, volume: f32) -> Self {
        Self::Sound {
            cue: cue.into(),
            volume,
            variant: 0,
            cue_volume: MAX_VOLUME,
            copy: CopyId::NONE,
        }
    }

    /// The same request, the copy `copy` of its cue, if it is a
    /// [`Sound`](Self::Sound); any other is left as it is.
    #[must_use]
    pub fn with_copy(mut self, copy: CopyId) -> Self {
        if let Self::Sound { copy: c, .. } = &mut self {
            *c = copy;
        }
        self
    }

    /// The same request, playing file `variant` at `cue_volume` percent, if
    /// it is a [`Sound`](Self::Sound) or a [`Start`](Self::Start); any
    /// other is left as it is.
    #[must_use]
    pub fn with_pick(mut self, variant: usize, cue_volume: u8) -> Self {
        if let Self::Sound {
            variant: v,
            cue_volume: c,
            ..
        }
        | Self::Start {
            variant: v,
            cue_volume: c,
            ..
        } = &mut self
        {
            *v = variant;
            *c = cue_volume;
        }
        self
    }

    /// A [`Voice`](Self::Voice) of the clip in file `clip`.
    pub fn voice(clip: impl Into<String>) -> Self {
        Self::Voice { clip: clip.into() }
    }

    /// A [`Start`](Self::Start) of `cue` as `id` at `volume`: its first
    /// file, at full volume, until [`with_pick`](Self::with_pick) says
    /// otherwise.
    pub fn start(id: SoundId, cue: impl Into<String>, volume: f32) -> Self {
        Self::Start {
            id,
            cue: cue.into(),
            volume,
            variant: 0,
            cue_volume: MAX_VOLUME,
        }
    }

    /// An [`Add`](Self::Add) of `samples` as `cue`.
    pub fn add(cue: impl Into<String>, samples: SharedSamples) -> Self {
        Self::Add {
            cue: cue.into(),
            samples,
        }
    }

    /// `request` as the device gets it; `None` for a music request, which
    /// the frame's music commands already say. A sound plays its first file
    /// at full volume: [`Cues::apply`](cues::Cues::apply) picks them by the
    /// cue's rules, as [`App`](crate::App) does.
    pub fn from_request<V: ClipVariant>(request: &AudioRequest<V>) -> Option<Self> {
        Some(match request {
            AudioRequest::PlaySound { cue, volume, .. } => Self::sound(cue.clone(), *volume),
            AudioRequest::StartSound { id, cue, volume } => Self::start(*id, cue.clone(), *volume),
            AudioRequest::StopSound { id } => Self::Stop { id: *id },
            AudioRequest::SoundVolume { id, volume } => Self::Volume {
                id: *id,
                volume: *volume,
            },
            AudioRequest::PlayVoice { line, variant, .. } => Self::voice(clip_file(line, *variant)),
            AudioRequest::PauseSounds => Self::PauseSounds,
            AudioRequest::ResumeSounds => Self::ResumeSounds,
            AudioRequest::StopVoice => Self::StopVoice,
            AudioRequest::PreloadVoices { lines } => Self::PreloadVoices {
                clips: lines.iter().map(|(l, v)| clip_file(l, *v)).collect(),
            },
            AudioRequest::KeepVoices { lines } => Self::KeepVoices {
                clips: lines.iter().map(|(l, v)| clip_file(l, *v)).collect(),
            },
            AudioRequest::AddSound { cue, samples, .. } => Self::add(cue.clone(), samples.clone()),
            AudioRequest::RemoveSound { cue } => Self::Remove { cue: cue.clone() },
            // The music's, and any request this engine doesn't know yet.
            _ => return None,
        })
    }
}

/// One frame's audio, as [`App`](crate::App) hands it to the device. A view
/// (ADR-0039, kind 3): build it with [`AudioFrame::new`].
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct AudioFrame<'a> {
    /// The sound and voice requests the screens made, in order.
    pub requests: &'a [SoundRequest],
    /// What to do to the music, in order.
    pub music: &'a [MusicCommand],
    /// What every sound, track and voice clip plays at (ADR-0091): each
    /// cue's own volume times its gain ([`Gains::sound`],
    /// [`Gains::music`], [`Gains::voice`]), one already playing too.
    pub gains: Gains<'a>,
}

impl<'a> AudioFrame<'a> {
    /// The frame that makes `requests` and `music`, at `gains`.
    pub const fn new(
        requests: &'a [SoundRequest],
        music: &'a [MusicCommand],
        gains: Gains<'a>,
    ) -> Self {
        Self {
            requests,
            music,
            gains,
        }
    }
}

/// A backend's sound device.
///
/// **Pausing.** A backend that can pause a sound pauses it; one that
/// can't mutes it (volume 0) and lets it run on silently. That holds for
/// [`SoundRequest::PauseSounds`] and for [`suspend`](Self::suspend). A
/// sound held either way keeps the volume it is given and sounds at it
/// when it is released, and [`music_playing`](Self::music_playing) says
/// where the track really is: a paused track's clock holds, a muted one's
/// runs.
pub trait Audio {
    /// The music sounding at `now`: its cue and the seconds since it really
    /// started (once its file had loaded), or `None` in silence: nothing
    /// asked for, a track still loading or whose file failed. Of two
    /// tracks sounding (a crossfade), the newest: the old one until the
    /// new one has loaded. A track that goes round a loop region says where
    /// it is in the track: past the region's end, back by its length as
    /// often as it has gone round; one played whole counts on,
    /// and `ui` wraps it at its length.
    fn music_playing(&self, now: Millis) -> Option<(&str, f64)>;

    /// The voice clip sounding at `now`, by its file
    /// ([`SoundRequest::Voice`]), or asked for and still loading: `None`
    /// once it has ended, and for a clip stopped, replaced, whose file
    /// failed or that loaded too late to be played. A clip held by
    /// [`suspend`](Self::suspend) still sounds. `None` by default, for a
    /// device that plays no voices.
    fn voice_playing(&self, now: Millis) -> Option<&str> {
        let _ = now;
        None
    }

    /// The sound cues that stream whose file couldn't be opened since the last
    /// call ([`SoundCue::streams`](shuyi_assets::audio::SoundCue::streams)):
    /// the game is told, and starts of them play nothing from then on. None by
    /// default, for a device that opens no such file.
    fn take_failed_sounds(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Plays one frame's `frame` of audio at `now`: the gains first, then
    /// the requests and the music commands in order. It also checks on
    /// what is still loading, so it is called every frame, with nothing to
    /// play too.
    fn play(&mut self, frame: &AudioFrame<'_>, now: Millis);

    /// Stops the music, the voice and the sounds started with a handle:
    /// the game has quit.
    fn stop_all(&mut self);

    /// Holds everything sounding (the sounds started with a handle, the
    /// voice and the music) while the system suspends the game
    /// ([`SystemEvent::Suspend`](crate::SystemEvent::Suspend)); sound
    /// cues played once finish. Pauses, or mutes where the backend can't
    /// pause. A second call does nothing.
    ///
    /// It has no default: every backend says what it can hold (ADR-0056).
    fn suspend(&mut self);

    /// Brings back what [`suspend`](Self::suspend) held, and leaves a
    /// [`SoundRequest::PauseSounds`] pause in place. A call while not
    /// suspended does nothing.
    fn resume(&mut self);
}

/// A device that plays nothing: for a backend with no sound yet, and tests.
#[derive(Debug, Clone, Copy, Default)]
pub struct Silent;

impl Audio for Silent {
    fn music_playing(&self, _: Millis) -> Option<(&str, f64)> {
        None
    }

    fn play(&mut self, _: &AudioFrame<'_>, _: Millis) {}

    fn stop_all(&mut self) {}

    fn suspend(&mut self) {}

    fn resume(&mut self) {}
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use shuyi_assets::dialogue::LineId;
    use shuyi_ui::toy::Voice;

    use super::*;

    fn line(id: &str) -> LineId {
        LineId::new(id)
    }

    #[test]
    fn each_constructor_builds_what_a_literal_built() {
        assert_eq!(
            SoundRequest::sound("click", 0.5),
            SoundRequest::Sound {
                cue: "click".into(),
                volume: 0.5,
                variant: 0,
                cue_volume: 100,
                copy: CopyId::NONE,
            }
        );
        assert_eq!(
            SoundRequest::sound("click", 0.5)
                .with_pick(2, 40)
                .with_copy(CopyId::new(7)),
            SoundRequest::Sound {
                cue: "click".into(),
                volume: 0.5,
                variant: 2,
                cue_volume: 40,
                copy: CopyId::new(7),
            }
        );
        let id = shuyi_ui::audio::AudioQueue::<Voice>::default().start_sound("hum");
        assert_eq!(
            SoundRequest::start(id, "hum", 1.0).with_copy(CopyId::new(7)),
            SoundRequest::start(id, "hum", 1.0),
            "a sound started with a handle is no copy"
        );
        let id = shuyi_ui::audio::AudioQueue::<Voice>::default().start_sound("hum");
        assert_eq!(
            SoundRequest::start(id, "hum", 0.5).with_pick(1, 30),
            SoundRequest::Start {
                id,
                cue: "hum".into(),
                volume: 0.5,
                variant: 1,
                cue_volume: 30,
            }
        );
        assert_eq!(
            SoundRequest::StopVoice.with_pick(1, 30),
            SoundRequest::StopVoice,
            "only a sound has a file to pick"
        );
        assert_eq!(
            SoundRequest::voice("intro.hello.ogg"),
            SoundRequest::Voice {
                clip: "intro.hello.ogg".into()
            }
        );
        let groups = shuyi_ui::audio::SoundGroups::default();
        let gains = shuyi_ui::audio::GroupGains::full(&groups);
        let requests = [SoundRequest::StopVoice];
        let music = [MusicCommand::start("theme", 1.0)];
        let frame = AudioFrame::new(&requests, &music, Gains::new(&groups, &gains));
        let literal = AudioFrame {
            requests: &requests,
            music: &music,
            gains: Gains::new(&groups, &gains),
        };
        assert_eq!(
            (frame.requests, frame.music),
            (literal.requests, literal.music)
        );
    }

    #[test]
    fn a_voice_is_its_clips_file_and_music_stays_with_the_commands() {
        let play = |request: AudioRequest<Voice>| SoundRequest::from_request(&request);
        assert_eq!(
            play(AudioRequest::play_sound("click", 0.5)),
            Some(SoundRequest::sound("click", 0.5))
        );
        let hello = line("intro.hello");
        let only = clip_file(&hello, Voice::Only);
        assert_eq!(
            play(AudioRequest::play_voice(hello.clone(), Voice::Only)),
            Some(SoundRequest::Voice { clip: only.clone() })
        );
        assert_eq!(
            play(AudioRequest::PreloadVoices {
                lines: vec![(hello.clone(), Voice::Only), (hello.clone(), Voice::Low)]
            })
            .map(|r| match r {
                SoundRequest::PreloadVoices { clips } => clips.len(),
                _ => 0,
            }),
            Some(2)
        );
        let low = clip_file(&hello, Voice::Low);
        assert_eq!(
            play(AudioRequest::KeepVoices {
                lines: vec![(hello.clone(), Voice::Only), (hello.clone(), Voice::Low)]
            }),
            Some(SoundRequest::KeepVoices {
                clips: vec![only.clone(), low]
            })
        );
        assert_eq!(
            play(AudioRequest::KeepVoices { lines: vec![] }),
            Some(SoundRequest::KeepVoices { clips: vec![] }),
            "an empty set is passed on: it lets the clips go"
        );
        assert_eq!(play(AudioRequest::StopVoice), Some(SoundRequest::StopVoice));
        let mut queue = shuyi_ui::audio::AudioQueue::<Voice>::default();
        let id = queue.start_sound_at("hum", 0.5);
        queue.set_sound_volume(id, 0.25);
        queue.stop_sound(id, 0);
        let got: Vec<_> = queue
            .take()
            .iter()
            .filter_map(SoundRequest::from_request)
            .collect();
        assert_eq!(
            got,
            [
                SoundRequest::start(id, "hum", 0.5),
                SoundRequest::Volume { id, volume: 0.25 },
                SoundRequest::Stop { id },
            ]
        );
        assert_eq!(
            play(AudioRequest::PauseSounds),
            Some(SoundRequest::PauseSounds)
        );
        assert_eq!(
            play(AudioRequest::ResumeSounds),
            Some(SoundRequest::ResumeSounds)
        );
        assert_eq!(play(AudioRequest::play_music("theme", None)), None);
        assert_eq!(play(AudioRequest::StopMusic), None);
    }

    #[test]
    fn a_sound_added_reaches_the_device_and_its_record_holds_no_samples() {
        let samples = shuyi_ui::audio::Samples::from_u8(11_025, 2, &[128; 8]);
        let mut queue = shuyi_ui::audio::AudioQueue::<Voice>::default();
        assert_eq!(
            queue.add_sound("tone", samples.unwrap_or_else(|e| panic!("{e}"))),
            Ok(())
        );
        queue.remove_sound("tone");
        let got: Vec<_> = queue
            .take()
            .iter()
            .filter_map(SoundRequest::from_request)
            .collect();
        let [
            SoundRequest::Add { cue, samples, .. },
            SoundRequest::Remove { cue: removed },
        ] = &got[..]
        else {
            panic!("{got:?}");
        };
        assert_eq!((cue.as_str(), removed.as_str()), ("tone", "tone"));
        assert_eq!(samples.frames(), 4);
        let record = ron::to_string(&got[0]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            record,
            "Add(cue:\"tone\",samples:(rate:11025,channels:2,frames:4))"
        );
    }

    #[test]
    fn silence_plays_nothing() {
        let mut silent = Silent;
        let groups = shuyi_ui::audio::SoundGroups::default();
        let gains = shuyi_ui::audio::GroupGains::full(&groups);
        let frame = AudioFrame {
            requests: &[SoundRequest::StopVoice],
            music: &[],
            gains: Gains::new(&groups, &gains),
        };
        silent.play(&frame, Millis(0));
        silent.suspend();
        silent.resume();
        silent.stop_all();
        assert_eq!(silent.music_playing(Millis(0)), None);
        assert_eq!(silent.voice_playing(Millis(0)), None, "it plays no voices");
        assert_eq!(silent.take_failed_sounds(), Vec::<String>::new());
    }
}
