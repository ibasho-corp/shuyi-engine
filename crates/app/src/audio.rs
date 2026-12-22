//! The sound device on desktop and the web: the engine's own mixer and output
//! ([`in_house`]) under the shared player's rules
//! ([`shuyi_platform::audio::player`], ADR-0063), and where the folders that ship
//! beside the game are.

pub(crate) mod in_house;
#[cfg(not(target_arch = "wasm32"))]
mod pending;
pub(crate) mod voice;

use std::path::{Path, PathBuf};

/// Where a `folder` that ships beside the game is: next to the executable
/// when it's there (a shipped build), or in a macOS bundle's
/// `Contents/Resources` when the executable is in its `Contents/MacOS`, else
/// relative to the working directory (`cargo run` from the repo root, or the
/// web build, which fetches `music/…` from beside the page).
pub(crate) fn folder_beside(
    folder: &str,
    exe: Option<&Path>,
    is_dir: impl Fn(&Path) -> bool,
) -> String {
    let exe_dir = exe.and_then(Path::parent);
    let in_bundle = exe_dir
        .filter(|dir| dir.ends_with("Contents/MacOS"))
        .and_then(Path::parent)
        .map(|contents| contents.join("Resources"));
    exe_dir
        .into_iter()
        .chain(in_bundle.as_deref())
        .map(|dir| dir.join(folder))
        .find(|dir| is_dir(dir))
        .as_deref()
        .and_then(Path::to_str)
        .map_or_else(|| folder.to_owned(), |dir| dir.replace('\\', "/"))
}

/// Where a `folder` that ships beside the game is on this platform: beside
/// the executable when it's there ([`folder_beside`]); on the web, beside
/// the page.
pub(crate) fn platform_folder(folder: &str) -> String {
    if cfg!(target_arch = "wasm32") {
        folder.to_owned()
    } else {
        let exe: Option<PathBuf> = std::env::current_exe().ok();
        folder_beside(folder, exe.as_deref(), Path::is_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_music_folder_is_beside_the_exe_when_there() {
        let exe = Path::new("/games/some-game/some-game.exe");
        let music = |exe, is_dir: fn(&Path) -> bool| folder_beside("music", exe, is_dir);
        assert_eq!(music(Some(exe), |_| true), "/games/some-game/music");
        assert_eq!(music(Some(exe), |_| false), "music");
        assert_eq!(music(None, |_| true), "music");
        let windows = Path::new(r"C:\games\some-game\some-game.exe");
        let found = music(Some(windows), |d| d.ends_with("music"));
        assert!(!found.contains('\\'), "{found}");
        assert!(found.ends_with("music"), "{found}");
        let exe = std::env::current_exe().ok();
        assert_eq!(
            platform_folder("music"),
            folder_beside("music", exe.as_deref(), Path::is_dir)
        );
    }

    #[test]
    fn a_macos_bundles_folder_is_in_its_resources() {
        let exe = Path::new("/Applications/Game.app/Contents/MacOS/game");
        let resources = "/Applications/Game.app/Contents/Resources/music";
        assert_eq!(
            folder_beside("music", Some(exe), |d| d.ends_with("Resources/music")),
            resources
        );
        assert_eq!(
            folder_beside("music", Some(exe), |_| true),
            "/Applications/Game.app/Contents/MacOS/music"
        );
        let plain = Path::new("/games/MacOS/game");
        assert_eq!(
            folder_beside("music", Some(plain), |d| d.ends_with("Resources/music")),
            "music"
        );
    }

    #[test]
    fn a_folder_beside_the_game_is_found_by_its_name() {
        let exe = Path::new("/games/some-game/some-game.exe");
        assert_eq!(
            folder_beside("voice", Some(exe), |_| true),
            "/games/some-game/voice"
        );
        assert_eq!(folder_beside("voice", Some(exe), |_| false), "voice");
        assert_eq!(folder_beside("voice", None, |_| true), "voice");
        let only_voice = |d: &Path| d.ends_with("voice");
        assert_eq!(folder_beside("music", Some(exe), only_voice), "music");
    }
}
