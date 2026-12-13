// The mouse's back and forward buttons for the web build: a miniquad plugin
// over the canvas's mouse events. miniquad's bundle hands buttons 3 and 4 to
// the game as one `Unknown` button, so the engine reads them here (2419,
// ADR-0213). This file is Shuyi Engine's own code, unlike the vendored
// plugins next to it.
//
// The Rust side is crates/app/src/pointer/web.rs, which declares exactly the
// `shuyi_mouse_*` functions below (a test of shuyi-cli compares the two
// lists). Each answers a mask, bit 0 the back button (the event's button 3)
// and bit 1 the forward button (button 4). A press counts only on the
// canvas; its release counts wherever it happens, so the listener for it is
// on the window. index.html cancels the browser's history step on their
// release over the canvas.
(function () {
    "use strict";

    // Keep equal to PLUGIN_VERSION in crates/app/src/pointer/web.rs.
    var VERSION = 1;

    // Which buttons went down, and went up, since the last call that asked;
    // which are down now.
    var pressed = 0;
    var released = 0;
    var down = 0;

    // Whether the listeners are on yet: register_plugin may run again.
    var listening = false;

    // The mask bit of a MouseEvent's button, or 0 for a button not read here.
    function bit_of(button) {
        if (button === 3) {
            return 1;
        }
        if (button === 4) {
            return 2;
        }
        return 0;
    }

    function listen() {
        var canvas = document.getElementById("glcanvas");
        if (listening || !canvas) {
            return;
        }
        listening = true;
        canvas.addEventListener("mousedown", function (e) {
            var bit = bit_of(e.button);
            pressed |= bit;
            down |= bit;
        });
        window.addEventListener("mouseup", function (e) {
            var bit = bit_of(e.button);
            released |= bit;
            down &= ~bit;
        });
        // A release while the page is away (another tab, another window)
        // may never come: losing the focus lets every button go, so its hold
        // ends and the next press counts. A press not yet asked for stays,
        // a tap.
        window.addEventListener("blur", function () {
            released |= down;
            down = 0;
        });
    }

    function register_plugin(importObject) {
        listen();
        // The buttons that went down since the last call.
        importObject.env.shuyi_mouse_pressed = function () {
            var mask = pressed;
            pressed = 0;
            return mask;
        };
        // The buttons that went up since the last call.
        importObject.env.shuyi_mouse_released = function () {
            var mask = released;
            released = 0;
            return mask;
        };
        // The buttons down now.
        importObject.env.shuyi_mouse_down = function () {
            return down;
        };
    }

    miniquad_add_plugin({
        register_plugin: register_plugin,
        name: "shuyi_mouse",
        version: VERSION
    });
})();
