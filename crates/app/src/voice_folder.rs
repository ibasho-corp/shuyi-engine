//! Which language's voice clips play: the folder of the language the game
//! wants its voices in ([`GameData::voice_lang`]), read again each time the
//! answer changes. On native the manifest is there at once; on the web it
//! is fetched while the game runs, with no voices until it arrives.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use shuyi_assets::lang::LangCode;
use shuyi_platform::App;
use shuyi_ui::GameData;

use crate::VoiceFiles;
use crate::audio::voice::{platform_voice_dir, read_manifest};

/// A language's voices: their folder, and its manifest's text.
struct Found {
    dir: String,
    manifest: String,
}

/// The folder the voice clips play from.
pub(crate) struct VoiceFolder {
    /// Where the game keeps its voices; `None` for a game without any.
    files: Option<VoiceFiles>,
    /// The game's answer the folder is of: none for [`VoiceFiles::lang`].
    wanted: Option<LangCode>,
    /// The folder read last that has a manifest.
    dir: String,
    /// The voices of `wanted`, while they are being read.
    reading: Option<Pin<Box<dyn Future<Output = Option<Found>>>>>,
}

impl VoiceFolder {
    /// The folder of [`VoiceFiles::lang`], whose manifest the game's setup
    /// has: what plays until the game names a language.
    pub(crate) fn new(files: Option<VoiceFiles>) -> Self {
        Self {
            files,
            wanted: None,
            dir: files.map_or_else(String::new, |v| platform_voice_dir(v.folder, v.lang)),
            reading: None,
        }
    }

    /// The folder in use, e.g. `voice/en`.
    pub(crate) fn dir(&self) -> &str {
        &self.dir
    }

    /// Between two frames: asks `app`'s game, once loaded, which language it
    /// wants its voices in. When that changed, hands it that language's
    /// manifest, or none until it is read, and none if there is no folder.
    /// The folder to play from now on, if it is another.
    pub(crate) fn follow<G: GameData>(&mut self, app: &mut App<G>) -> Option<&str> {
        let files = self.files?;
        let ctx = app.game()?.ctx();
        let wanted = ctx.voice_lang();
        let changed = wanted != self.wanted;
        if changed {
            let langs = wanted.as_ref().map_or_else(
                || vec![files.lang.to_owned()],
                |wanted| languages(wanted, &ctx.game.lang().source_lang().code),
            );
            self.reading = Some(Box::pin(read(files, langs)));
            self.wanted = wanted;
        }
        self.take_read(app, changed)
    }

    /// Hands `app`'s game what was being read, once it is there; until
    /// then none, said once, when the language has just `changed`.
    fn take_read<G: GameData>(&mut self, app: &mut App<G>, changed: bool) -> Option<&str> {
        // Nothing wakes it: it is asked again after each frame.
        let mut asked = Context::from_waker(Waker::noop());
        let Poll::Ready(found) = self.reading.as_mut()?.as_mut().poll(&mut asked) else {
            if changed {
                app.set_voice_manifest(None);
            }
            return None;
        };
        self.reading = None;
        app.set_voice_manifest(found.as_ref().map(|found| found.manifest.as_str()));
        self.dir = found?.dir;
        Some(&self.dir)
    }
}

/// The languages whose folders are tried for voices in `wanted`, in order:
/// itself, then each wider one (`pt` for `pt-BR`), but never the game's
/// `source` language unless it is the one wanted.
fn languages(wanted: &LangCode, source: &LangCode) -> Vec<String> {
    std::iter::successors(Some(wanted.clone()), LangCode::parent)
        .filter(|lang| lang == wanted || lang != source)
        .map(|lang| lang.to_string())
        .collect()
}

/// The voices of the first of `langs` with a manifest. One that is there
/// and can't be read is said in the log, and none are looked for after it.
async fn read(files: VoiceFiles, langs: Vec<String>) -> Option<Found> {
    for lang in langs {
        let dir = platform_voice_dir(files.folder, &lang);
        match read_manifest(&dir, files.manifest).await {
            Ok(Some(manifest)) => return Some(Found { dir, manifest }),
            Ok(None) => {}
            Err(e) => {
                log::warn!(target: "audio", "no voices: {e}");
                return None;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
