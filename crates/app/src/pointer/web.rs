//! The back and forward buttons on the web: the canvas's mouse events,
//! through the `shuyi_mouse` miniquad plugin in `crates/cli/web/mouse.js`
//! (our own code, loaded by `crates/cli/web/index.html`), since miniquad's
//! bundle hands both to the game as one `Unknown` button.

use super::SideMasks;

/// The plugin's version, which the JS loader compares with the `version`
/// in `crates/cli/web/mouse.js` (a `shuyi-cli` test keeps them equal).
/// Bump both when the functions below change.
const PLUGIN_VERSION: u32 = 1;

// Declaring the functions `crates/cli/web/mouse.js` provides, and exporting
// the version the loader asks for (game ADR-0034). They take nothing and
// return a plain number, so calling them is safe.
#[allow(unsafe_code)]
unsafe extern "C" {
    /// The side buttons that went down since the last call, bit 0 back and
    /// bit 1 forward.
    safe fn shuyi_mouse_pressed() -> u32;
    /// The side buttons that went up since the last call.
    safe fn shuyi_mouse_released() -> u32;
    /// The side buttons down now.
    safe fn shuyi_mouse_down() -> u32;
}

/// What the JS loader calls to check the plugin's version.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn shuyi_mouse_crate_version() -> u32 {
    PLUGIN_VERSION
}

/// The side buttons since the last read. Only the canvas hears a press, so
/// the window's focus is not asked.
pub(super) fn read() -> SideMasks {
    SideMasks {
        pressed: shuyi_mouse_pressed(),
        released: shuyi_mouse_released(),
        down: shuyi_mouse_down(),
    }
}
