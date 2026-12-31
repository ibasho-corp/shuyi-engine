// The page hidden, left and shown again: a miniquad plugin over the
// browser's `visibilitychange`, `pagehide` and `pageshow`. This file is
// Shuyi Engine's own code, written from MDN's pages on the three events and
// from https://developer.chrome.com/docs/web-platform/page-lifecycle-api.
//
// The Rust side is crates/app/src/lifecycle/web.rs, which declares exactly
// the `shuyi_lifecycle_*` functions below (a test of shuyi-cli compares the
// two lists), and crates/app/src/lifecycle.rs, which turns the codes into the
// game's Suspend and Resume.
//
// A hidden tab gets no animation frame, and the browser may drop it without
// another event. So a suspend isn't left for the next frame: the plugin runs
// one frame itself, inside the browser's event. The game's hook saves in it,
// and storage.js has written the save, or started IndexedDB's write of it,
// when the event returns.
(function () {
    "use strict";

    // Keep equal to PLUGIN_VERSION in crates/app/src/lifecycle/web.rs.
    var VERSION = 1;

    // The codes, kept equal to those in crates/app/src/lifecycle.rs.
    // The page was hidden or left.
    var SUSPEND = 1;
    // The page is shown again.
    var RESUME = 2;

    // The codes Rust hasn't taken yet, oldest first.
    var queue = [];
    // Whether the last code queued was a suspend: leaving a page fires both
    // `pagehide` and `visibilitychange`.
    var suspended = false;

    // Whether the game can run a frame: its wasm has started, and hasn't
    // stopped on an error (shell.js's state). A game that crashed must not
    // save what the crash left.
    function runs() {
        return typeof wasm_exports !== "undefined" && Boolean(wasm_exports)
            && document.documentElement.getAttribute("data-shuyi") !== "error";
    }

    function suspend() {
        if (suspended) {
            return;
        }
        suspended = true;
        queue.push(SUSPEND);
        if (!runs()) {
            return;
        }
        // While the game loads, this frame may not read the code: it then
        // waits for the first that does.
        try {
            wasm_exports.frame();
        } catch (error) {
            // Caught, so the page's own handlers still run.
            console.error(error);
        }
    }

    // The bundle's next animation frame reads it.
    function resume() {
        if (suspended) {
            suspended = false;
            queue.push(RESUME);
        }
    }

    document.addEventListener("visibilitychange", function () {
        if (document.visibilityState === "hidden") {
            suspend();
        } else {
            resume();
        }
    });
    window.addEventListener("pagehide", suspend);
    // Back from the back-forward cache.
    window.addEventListener("pageshow", function (event) {
        if (event.persisted && document.visibilityState === "visible") {
            resume();
        }
    });

    function register_plugin(importObject) {
        // Takes the next code; 0 when there is none.
        importObject.env.shuyi_lifecycle_poll = function () {
            return queue.length ? queue.shift() : 0;
        };
    }

    miniquad_add_plugin({
        register_plugin: register_plugin,
        name: "shuyi_lifecycle",
        version: VERSION
    });
})();
