//! The page's lifecycle on the web: the browser's `visibilitychange`,
//! `pagehide` and `pageshow`, through the `shuyi_lifecycle` miniquad plugin
//! in `crates/cli/web/lifecycle.js` (our own code, loaded by
//! `crates/cli/web/index.html`).

/// The plugin's version, which the JS loader compares with the `version`
/// in `crates/cli/web/lifecycle.js` (a `shuyi-cli` test keeps them equal).
/// Bump both when the function below or its codes change.
const PLUGIN_VERSION: u32 = 1;

// Declaring the function `crates/cli/web/lifecycle.js` provides, and
// exporting the version the loader asks for (game ADR-0034). It takes
// nothing and returns a plain number, so calling it is safe.
#[allow(unsafe_code)]
unsafe extern "C" {
    /// Takes the next code the page queued; 0 when there is none.
    safe fn shuyi_lifecycle_poll() -> u32;
}

/// What the JS loader calls to check the plugin's version.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn shuyi_lifecycle_crate_version() -> u32 {
    PLUGIN_VERSION
}

/// The next code the page queued, taken off its queue; 0 when none waits.
pub(super) fn poll() -> u32 {
    shuyi_lifecycle_poll()
}
