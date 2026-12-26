//! Saving a session on the web, which has no files: a download, through the
//! player's files' plugin ([`player_files::web`](crate::player_files::web)).

use macroquad::miniquad::date;
use shuyi_platform::Millis;

/// The page's clock now, in ms since the Unix epoch.
pub(super) fn unix_ms() -> u64 {
    // A stamp of the wall time, not a frame clock: the system's time is the
    // one meant here.
    #[allow(clippy::disallowed_methods)]
    let now = date::now();
    Millis::from_secs_f64(now).0
}

/// Offers the player `text` as a file called `name`.
pub(super) fn download(name: &str, text: &str) {
    if !crate::player_files::web::download(name, text) {
        log::warn!(target: "storage", "the browser refused the download of {name}");
    }
}
