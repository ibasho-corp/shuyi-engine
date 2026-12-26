// The web shell's start: what the page shows while the game's .wasm downloads
// and starts, and what it says when the game can't (README.md, *Loading and
// errors*). This file is Shuyi Engine's own code, unlike the vendored loaders
// next to it.
//
// The bundle's loader gives no progress and only logs its errors, so this
// works around it from outside: `window.fetch`, `WebAssembly.instantiate`,
// `WebAssembly.instantiateStreaming` and `console.error` are wrapped, and
// nothing in the bundle changes. It defines `window.shuyiShell` and nothing
// else: the bundle's strict-mode globals must not be declared twice.
(function () {
    "use strict";

    // A megabyte as `targets/web.ron` counts it.
    var MB = 1048576;

    // What the player reads for each code: what happened, and what to do.
    var WORDS = {
        file: [
            "This page runs only from a web server, not as a file.",
            "Serve the folder with any static file server, for example `python -m http.server`."
        ],
        wasm: [
            "This browser can't run WebAssembly.",
            "Try a current Firefox, Chrome, Edge or Safari."
        ],
        webgl: [
            "This browser can't draw with WebGL here.",
            "Turn on hardware acceleration in its settings, or try another browser."
        ],
        download: [
            "The game's file didn't download.",
            "Check the connection and reload the page."
        ],
        start: [
            "The game didn't start.",
            "Reload the page; if it happens again, the details below help whoever made it."
        ],
        crash: [
            "The game stopped because of an error.",
            "Reload the page to play again."
        ]
    };

    // The codes a reload may get past.
    var RELOADS = ["download", "start", "crash"];

    function element(id) {
        return document.getElementById(id);
    }

    function state() {
        return document.documentElement.getAttribute("data-shuyi");
    }

    // Sets the state scripts read. It only goes forward: an error stays, and
    // a running game doesn't go back to loading.
    function enter(next) {
        var now = state();
        if (now === "error" || (now === "running" && next !== "error")) {
            return false;
        }
        document.documentElement.setAttribute("data-shuyi", next);
        return true;
    }

    function add(parent, text) {
        var paragraph = document.createElement("p");
        paragraph.textContent = text;
        parent.appendChild(paragraph);
    }

    // Shows the error `code` over the canvas. The first one wins.
    function fail(code, detail) {
        if (!enter("error")) {
            return;
        }
        document.documentElement.setAttribute("data-shuyi-error", code);
        var box = element("shuyi-error");
        add(box, WORDS[code][0]);
        add(box, WORDS[code][1]);
        add(box, "Details: " + code + ": " + detail);
        if (RELOADS.indexOf(code) !== -1) {
            var button = element("shuyi-reload");
            button.onclick = function () {
                location.reload();
            };
            button.hidden = false;
            button.focus();
        }
    }

    function describe(error) {
        return error.name + ": " + error.message;
    }

    // What WebGL lacks for the bundle, or "" when it lacks nothing: it would
    // throw on a missing context, and `alert` on a missing extension.
    function webglMissing() {
        var gl = document.createElement("canvas").getContext("webgl");
        if (!gl) {
            return "no WebGL context";
        }
        var missing = ["OES_vertex_array_object", "WEBGL_depth_texture"].filter(function (name) {
            return !gl.getExtension(name);
        });
        var lose = gl.getExtension("WEBGL_lose_context");
        if (lose) {
            lose.loseContext();
        }
        return missing.length ? "no " + missing.join(", ") : "";
    }

    // The bar's part of 100, and the line under it; no number for `null`.
    function show(percent, line) {
        var bar = element("shuyi-bar");
        if (percent === null) {
            bar.removeAttribute("aria-valuenow");
        } else {
            bar.setAttribute("aria-valuenow", String(percent));
            bar.firstElementChild.style.width = percent + "%";
        }
        element("shuyi-line").textContent = line;
    }

    // All of the .wasm is in: it compiles and starts.
    function starting() {
        if (state() === "loading" && enter("starting")) {
            show(100, "Starting");
        }
    }

    // `got` of the `total` bytes are in. With no `total` the line stays.
    function progress(got, total) {
        if (!total) {
            return;
        }
        var part = Math.min(got, total);
        show(
            Math.floor((part * 100) / total),
            (part / MB).toFixed(1) + " of " + (total / MB).toFixed(1) + " MB"
        );
    }

    // `response` with its body counted as it is read, and typed as
    // `compileStreaming` demands, whatever type the host sends.
    function counted(response, url, total) {
        if (!response.ok) {
            fail("download", url + ": HTTP " + response.status + " " + response.statusText);
            return response;
        }
        if (!response.body || !response.body.getReader) {
            show(null, "Loading");
            return response;
        }
        var reader = response.body.getReader();
        var got = 0;
        var body = new ReadableStream({
            pull: function (controller) {
                return reader.read().then(function (part) {
                    if (part.done) {
                        controller.close();
                        starting();
                        return;
                    }
                    got += part.value.byteLength;
                    progress(got, total);
                    controller.enqueue(part.value);
                }, function (error) {
                    fail("download", url + ": HTTP " + response.status + ", then " + describe(error));
                    controller.error(error);
                });
            },
            cancel: function (reason) {
                return reader.cancel(reason);
            }
        });
        var headers = new Headers(response.headers);
        headers.set("Content-Type", "application/wasm");
        return new Response(body, {
            status: response.status,
            statusText: response.statusText,
            headers: headers
        });
    }

    // Counts the loader's fetch of `url`; every other fetch passes through.
    function countFetch(url, total) {
        var fetchFile = window.fetch;
        window.fetch = function (input) {
            var answer = fetchFile.apply(window, arguments);
            if (input !== url) {
                return answer;
            }
            return answer.then(function (response) {
                return counted(response, url, total);
            }, function (error) {
                fail("download", url + ": " + describe(error));
                throw error;
            });
        };
    }

    // The loader calls `main()` in the `then` after the one that resolves
    // `instantiate`, so a timer queued here runs once `main()` has returned
    // or thrown. A timer, not an animation frame: a hidden tab has none.
    function watchStart() {
        ["instantiate", "instantiateStreaming"].forEach(function (name) {
            var original = WebAssembly[name];
            if (typeof original !== "function") {
                return;
            }
            WebAssembly[name] = function () {
                if (name === "instantiate") {
                    starting();
                }
                var result = original.apply(WebAssembly, arguments);
                result.then(function () {
                    setTimeout(function () {
                        enter("running");
                    }, 0);
                }, function () {});
                return result;
            };
        });
    }

    // An error thrown and not caught, or given to `console.error`. A wasm
    // that traps (a Rust panic does) is a crash whenever it comes; another
    // error stops the start, and is only logged once the game runs.
    function heard(error) {
        if (error instanceof WebAssembly.RuntimeError) {
            fail("crash", describe(error));
        } else if (error instanceof Error && state() !== "running") {
            fail("start", describe(error));
        }
    }

    function listen() {
        window.addEventListener("error", function (event) {
            heard(event.error);
        });
        var log = console.error;
        console.error = function () {
            log.apply(console, arguments);
            Array.prototype.forEach.call(arguments, heard);
        };
    }

    // Whether the loader may run: checks the browser, then watches the start
    // of the `.wasm` at `url`, of `bytes` bytes (a string; anything but a
    // whole number counts nothing).
    function start(url, bytes) {
        enter("loading");
        if (location.protocol === "file:") {
            fail("file", location.href);
            return false;
        }
        if (typeof WebAssembly !== "object") {
            fail("wasm", "the browser has no `WebAssembly` object");
            return false;
        }
        var missing = webglMissing();
        if (missing) {
            fail("webgl", missing);
            return false;
        }
        var total = /^[0-9]+$/.test(bytes) ? Number(bytes) : 0;
        show(total ? 0 : null, "Loading");
        listen();
        countFetch(url, total);
        watchStart();
        return true;
    }

    window.shuyiShell = { start: start };
})();
