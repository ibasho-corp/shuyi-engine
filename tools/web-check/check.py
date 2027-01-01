#!/usr/bin/env python3
"""Opens a web build in headless Chromium and checks that it runs (ticket 2019).

CI's `web-render` job runs it; `crates/cli/web/README.md`, *Checked in CI*,
says how to run it by hand. It serves a folder on 127.0.0.1, opens its
`index.html`, and records every console message, page error and failed
request (a status of 400 or more counts, `/favicon.ico` aside).

    check.py boot <dir> [--seconds N]   waits for `data-shuyi="running"`,
                                        then N seconds of frames; fails on
                                        `data-shuyi="error"`, a
                                        console error, a page error, a failed
                                        request, a canvas of one colour, or a
                                        right click or a side button over the
                                        canvas the browser acts on (2415), or
                                        a WebGL context with antialiasing,
                                        alpha or depth (4166)
    check.py errors <dir>               the start's states and errors
                                        (ticket 3052) on copies of the build:
                                        each code, a host's wrong type for
                                        `.wasm`, an unfilled size, the bar of
                                        a slow download and no `alert`
    check.py capture <dir>              a capture build (`shuyi-app`'s
                                        `capture` feature): waits for
                                        `shuyi-capture: done`; fails on a
                                        console error (a failed capture is
                                        one), a page error, a failed
                                        request, or no `done`
    check.py fixtures                   the pages in `fixtures/`, each of
                                        which must fail `boot`, naming why
    check.py due <dir>                  Hello, Grid at a cap of 30 frames a
                                        second under a 60 Hz animation loop
                                        (ticket 4167): fails when a frame
                                        the game isn't due for paints, when
                                        what was pressed between two of the
                                        game's frames is lost or out of
                                        order, when a resize waits for the
                                        next due frame, when the game at
                                        rest (ticket 3345) runs or paints
                                        more than 20 frames a second or
                                        a key doesn't wake it, or when a wasm
                                        without the export doesn't run
    check.py frame <dir>                the page inside another site's frame
                                        (ticket 3505): fails when a key
                                        doesn't reach its canvas without a
                                        click, after the site adds the
                                        frame, shows it late, or
                                        fullscreens it
    check.py lifecycle <dir>            Hello, Grid's debug build (ticket 3043),
                                        which logs the system's events: fails
                                        when the game hasn't heard Suspend by
                                        the time the browser's event for a
                                        hidden or a left page returns, when it
                                        hears no Resume after, or on an error
    check.py js-tests <dir>             the shell's JS tests (ticket 3598),
                                        `js-tests/index.html` served beside
                                        the shell's files in <dir>
                                        (`crates/cli/web`): fails on a
                                        `js-test: FAIL`, a console error, a
                                        page error, a failed request, or no
                                        `js-test: done`

`boot`, `errors` and `js-tests` take `--coverage <file>`: the shell's plugins' line
coverage, as V8 measures it, merged into that lcov file (`js-tests` writes
`target/web-check/js-coverage.lcov` unless given). A script counts when
its name and its text are those of a file of `crates/cli/web/`, which the
lcov names from the repository's root (`js_coverage.py`).

`boot` also fails while the browser hasn't answered about a sound it was
asked to decode: such a sound never plays. With `--no-black` (ticket 4173) it fails too on a frame of one
colour in the three seconds after the first picture, or in the ten frames
from it if those take longer. With `--max-frame <ms>` (tickets 4634 and 4751) it fails
when one of the game's frames after its first (the loading card's aside) holds the
page longer than that, when more than `MOST_GAP` lies between two frames, or when the
sound output opens after the first. It prints the longest of each and how many sound files
the browser was asked about. A page that is only slow is opened again, `TRIES` times in all,
each in a browser of its own: a slow machine passes once, work of the page's own never does.

Each run saves the canvas (`page.png`) and the console (`console.txt`) in
`--out` (`target/web-check/<mode>` unless given). The exit code is 0 when the
page passes and 1 when it fails.
"""

from __future__ import annotations

import argparse
import base64
import functools
import http.server
import json
import re
import shutil
import sys
import tempfile
import threading
import time
import urllib.parse
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath

from playwright.sync_api import Browser, BrowserContext, CDPSession, ConsoleMessage, Page, Request, Response, sync_playwright
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

import js_coverage

# The repository, and the web shell's files in it.
ROOT = Path(__file__).resolve().parents[2]
SHELL = ROOT / "crates" / "cli" / "web"

# Where `js-tests` writes its coverage unless given.
JS_COVERAGE = Path("target/web-check/js-coverage.lcov")

# Console errors that don't fail a page: the exact text, and why. Empty to
# start; a new error is fixed, or added here with its reason.
ALLOWED_CONSOLE_ERRORS: dict[str, str] = {}

# What a capture build logs when its run is over (`shuyi_app::capture::DONE`).
DONE = "shuyi-capture: done"

# How long `capture` waits for `DONE`, in seconds.
CAPTURE_TIMEOUT = 120

# What the JS tests log: a case passed, a case failed, and the end.
JS_OK = "js-test: ok "
JS_FAIL = "js-test: FAIL "
JS_DONE = "js-test: done"

# The JS tests' page, served at `/js-tests/` beside the shell's files.
JS_TESTS = Path(__file__).resolve().parent / "js-tests"

# Hello, Grid's window (`WINDOW` in `examples/hello-grid/src/main.rs`).
DEFAULT_SIZE = "784x784"

# The runners have no GPU: WebGL is drawn by SwiftShader, Chromium's software
# renderer, here and on every machine, so the pixels are the same everywhere.
# Chromium has wanted the second flag for software WebGL since version 137.
CHROMIUM_ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]

# The page's state has stopped changing (`shell.js`).
SETTLED = """() => ["running", "error"].includes(document.documentElement.dataset.shuyi)"""

# The attributes of the page's WebGL context, or null where the canvas has
# none (the fixtures' pages draw in 2D, and a canvas keeps its first kind).
CONTEXT_ATTRIBUTES = """() => {
    const canvas = document.querySelector("canvas");
    const gl = canvas && canvas.getContext("webgl");
    return gl ? gl.getContextAttributes() : null;
}"""

# The attributes a running game's context must have false: each is a buffer
# the 2D renderer never uses (ticket 4166).
UNUSED_BUFFERS = ("antialias", "alpha", "depth")

# What the panel shows: the state, the error's code, the line and the
# error's text, and whether the Reload button shows.
PANEL = """() => ({
    state: document.documentElement.dataset.shuyi || "",
    code: document.documentElement.dataset.shuyiError || "",
    line: (document.getElementById("shuyi-line") || {}).textContent || "",
    text: (document.getElementById("shuyi-error") || {}).textContent || "",
    reload: !!document.getElementById("shuyi-reload") && !document.getElementById("shuyi-reload").hidden,
})"""

# Whether the line counts the download.
COUNTS = """() => / of [0-9.]+ MB$/.test(document.getElementById("shuyi-line").textContent)"""

# Each error's first words on the page, and whether it has a Reload button.
ERRORS = {
    "file": ("This page runs only from a web server", False),
    "wasm": ("This browser can't run WebAssembly", False),
    "webgl": ("This browser can't draw with WebGL", False),
    "download": ("The game's file didn't download", True),
    "start": ("The game didn't start", True),
    "crash": ("The game stopped because of an error", True),
}

# The crash a panic in a running game makes.
CRASH = """() => window.dispatchEvent(new ErrorEvent("error", {
    error: new WebAssembly.RuntimeError("check: unreachable"),
}))"""

# A slow host's speed, in bytes a second, and the size of each write.
SLOW_RATE = 1024 * 1024
SLOW_CHUNK = 64 * 1024

# The pages `fixtures` opens, each with the text its failure must name.
FIXTURES = {
    "console-error": "console error: fixture: a console error",
    "missing-wasm": "missing.wasm",
    "one-colour": "the canvas is one colour",
    "context-menu": "a right click over the canvas opens the browser's menu",
    "black-frame": "2 frames of one colour",
    "undecoded": "the browser never answered about 1 sound file",
    "frame-gap": "ms in one frame",
    "late-output": "the sound output opened",
}

# The fixtures opened with `--max-frame`, and the milliseconds they get.
FRAME_FIXTURES = ("frame-gap", "late-output")
FIXTURE_FRAME = 50

# The most milliseconds between two frames with `--max-frame`, for what holds the
# page outside the game's own frames. It is loose: with no work of the game's, a
# slow machine of GitHub's left 128 ms there, as the browser's own threads took
# the processor (ticket 4751).
MOST_GAP = 250

# How often `--max-frame` opens a page that is slow, and how such a failure starts.
TRIES = 3
SLOW = "slow: "

# How long after the first picture `--no-black` looks for a frame of one
# colour, in seconds, and how many painted frames it reads at least: a slow
# runner gives few in that time. It stops waiting for them after
# `NO_BLACK_TIMEOUT` seconds.
NO_BLACK_SECONDS = 3
NO_BLACK_FRAMES = 10
NO_BLACK_TIMEOUT = 60

# How long `boot` waits, once its time is up, for the browser's word on the
# sound files it was asked about, in seconds.
DECODE_TIMEOUT = 20

# Counts the browser's decodes (`shuyiDecodes.asked`) and those with no answer
# yet (`out`). A sound that waits for one is silent, which passes for a game
# that runs. The page may put another decoder in its place
# (the `undecoded` fixture does): that one is counted.
WATCH_DECODES = """() => {
    const decodes = window.shuyiDecodes = { asked: 0, out: 0 };
    let decode = BaseAudioContext.prototype.decodeAudioData;
    function counted(...given) {
        const answered = () => { decodes.out -= 1; };
        const answer = decode.apply(this, given);
        decodes.asked += 1;
        decodes.out += 1;
        answer.then(answered, answered);
        return answer;
    }
    Object.defineProperty(BaseAudioContext.prototype, "decodeAudioData", {
        configurable: true,
        get: () => counted,
        set: (other) => { decode = other; },
    });
}"""

# Times the page's animation frames from the game's first on, in milliseconds:
# how long that one took (`first`), how many came after it (`frames`), the longest
# any of those held the page (`held`, `held_at` after the first), and the
# longest from one's start to the next's (`longest`), which began `at` after the
# first. Also when the sound output opened after that frame (`late`), if it did:
# that may take a quarter of a second, by the machine. The game's first frame is the first with more colours than the loading
# card's two. Its own time, in which the game loads and the browser opens its
# sound output, is no gap, as nothing of the game shows until it ends: the next
# is counted from its end. The canvas is read up to that frame and no further.
WATCH_GAPS = """() => {
    const seen = window.shuyiGaps = { first: 0, frames: 0, held: 0, held_at: 0, longest: 0, at: 0, late: null };
    let opened = null;
    const Output = window.AudioContext;
    window.AudioContext = class extends Output {
        constructor(...given) {
            if (opened !== null) seen.late ??= performance.now() - opened;
            super(...given);
        }
    };
    let last = 0;
    const shows = () => {
        const canvas = document.querySelector("canvas");
        const copy = document.createElement("canvas");
        [copy.width, copy.height] = [canvas.width, canvas.height];
        const context = copy.getContext("2d");
        context.drawImage(canvas, 0, 0);
        const bytes = context.getImageData(0, 0, copy.width, copy.height).data;
        return new Set(new Uint32Array(bytes.buffer)).size > 2;
    };
    const ask = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback) => ask((now) => {
        const began = performance.now();
        if (opened === null) {
            callback(now);
            const took = performance.now() - began;
            if (shows()) {
                opened = began;
                seen.first = took;
                last = performance.now();
            }
            return;
        }
        seen.frames += 1;
        if (began - last > seen.longest) {
            seen.longest = began - last;
            seen.at = last - opened;
        }
        last = began;
        callback(now);
        const took = performance.now() - began;
        if (took > seen.held) {
            seen.held = took;
            seen.held_at = began - opened;
        }
    });
}"""

# Reads the game's canvas after each animation frame that painted it, in the
# frame's own task, before the browser takes the picture: the frames of more
# than one colour (`pictures`), and those of one colour after the first of
# them (`black`), until it has read enough (`done`). It waits for the page to make its context and never makes
# one, whose attributes would win over the page's. A frame that draws and
# clears nothing keeps the picture before it, so it isn't read.
WATCH_FRAMES = """() => {
    const seen = { pictures: 0, black: 0, done: false };
    window.shuyiFrames = seen;
    let gl = null;
    let painted = false;
    let until = Infinity;
    const make = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (...args) {
        const made = make.apply(this, args);
        if (gl === null && made && made.readPixels && this.id === "glcanvas") {
            gl = made;
            for (const name of ["clear", "drawArrays", "drawElements"]) {
                const call = gl[name];
                gl[name] = function (...drawn) {
                    painted = true;
                    return call.apply(gl, drawn);
                };
            }
        }
        return made;
    };
    const colours = () => {
        const [width, height] = [gl.drawingBufferWidth, gl.drawingBufferHeight];
        const bytes = new Uint8Array(width * height * 4);
        const bound = gl.getParameter(gl.FRAMEBUFFER_BINDING);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
        gl.bindFramebuffer(gl.FRAMEBUFFER, bound);
        const pixels = new Uint32Array(bytes.buffer);
        return pixels.some((pixel) => pixel !== pixels[0]) ? 2 : 1;
    };
    const ask = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback) => ask((now) => {
        painted = false;
        callback(now);
        if (!painted || seen.done) return;
        if (colours() > 1) {
            if (seen.pictures === 0) until = now + %MS%;
            seen.pictures += 1;
        } else if (seen.pictures > 0) {
            seen.black += 1;
        }
        seen.done = now > until && seen.pictures + seen.black >= %FRAMES%;
    });
}""".replace("%MS%", str(NO_BLACK_SECONDS * 1000)).replace("%FRAMES%", str(NO_BLACK_FRAMES))

# The mouse's other buttons over the canvas, as a browser sends them: a
# right click's `contextmenu`, and the back and forward buttons' `mouseup`,
# on which a browser leaves the page. Whether the page cancelled each
# (ADR-0213).
OTHER_BUTTONS = """() => {
  const canvas = document.querySelector("canvas");
  const cancelled = (type, button) => {
    const event = new MouseEvent(type, { bubbles: true, cancelable: true, button });
    canvas.dispatchEvent(event);
    return event.defaultPrevented;
  };
  return [cancelled("contextmenu", 2), cancelled("mouseup", 3), cancelled("mouseup", 4)];
}"""

# The site `frame` puts the page in, on an origin of its own as itch.io's is
# (served on `localhost` where the page is on `127.0.0.1`: two origins, both
# local, so the browser doesn't block the frame as a public site's request to
# a local address):
# a Run button that adds the frame (hidden for `HIDE_MS` when the URL says
# `hide`), and a Fullscreen button that fullscreens it. It holds focus, as a
# site does, until the page takes it.
HIDE_MS = 1500
FRAME_SITE_HTML = """<!DOCTYPE html>
<html><body>
<button id="run">Run</button> <button id="fullscreen">Fullscreen</button>
<div id="slot"></div>
<script>
  let frame;
  document.getElementById("run").onclick = () => {
    frame = document.createElement("iframe");
    frame.src = new URLSearchParams(location.search).get("page");
    frame.width = 640;
    frame.height = 400;
    frame.allow = "autoplay; fullscreen *; gamepad";
    if (location.search.includes("hide")) {
      frame.style.display = "none";
      setTimeout(() => { frame.style.display = ""; }, %HIDE_MS%);
    }
    document.getElementById("slot").appendChild(frame);
  };
  document.getElementById("fullscreen").onclick = () => frame.requestFullscreen();
</script>
</body></html>
""".replace("%HIDE_MS%", str(HIDE_MS))

# Counts the keys the canvas gets, in the framed page.
COUNT_KEYS = """() => {
    window.shuyiFrameKeys = 0;
    document.getElementById("glcanvas")
        .addEventListener("keydown", () => { window.shuyiFrameKeys += 1; }, true);
}"""

# Hello, Grid as `due` opens it: what it saved in `localStorage`, by key. A
# cap of 30 frames a second, and the right button beside Enter for Confirm,
# so that a key and a mouse button both move its title's menu.
DUE_SAVED = {
    "shuyi-hello-grid/p1-settings": "(frame_cap:Fps(30))",
    "shuyi-hello-grid/p1-keybindings": 'PlayerKeys(version:2,layouts:{"Arrows":{"Confirm":[Some("Enter"),Some("MouseRight"),None]}},pad:None)',
}

# Where `due`'s pointer is, in a window of `DEFAULT_SIZE`: in the game's
# frame (a press outside it is dropped) and off the title's menu (whose rows
# take the focus from a pointer that moves).
DUE_POINTER = (100, 600)

# The page's animation loop and its clock (`Date.now`, which the pacer
# reads), driven by hand: `shuyiDue.step(n)` runs `n` frames of a 60 Hz
# display and says of each what it painted (its draw calls and clears) and
# whether it ran the game. Every way miniquad draws is counted.
DUE_DRIVER = """(() => {
    const due = window.shuyiDue = { paints: 0, ran: false, picture: "" };
    let now = 1.7e12;
    let id = 0;
    let waiting = new Map();
    Date.now = () => now;
    window.requestAnimationFrame = (call) => { waiting.set(++id, call); return id; };
    window.cancelAnimationFrame = (which) => { waiting.delete(which); };
    const count = (object, name) => {
        const paint = object[name];
        object[name] = function (...given) { due.paints += 1; return paint.apply(this, given); };
    };
    const gl = WebGLRenderingContext.prototype;
    for (const name of ["clear", "drawArrays", "drawElements"]) count(gl, name);
    const extension = gl.getExtension;
    gl.getExtension = function (name) {
        const got = extension.call(this, name);
        if (got && name === "ANGLE_instanced_arrays" && !got.shuyiCounted) {
            got.shuyiCounted = true;
            for (const draw of ["drawArraysInstancedANGLE", "drawElementsInstancedANGLE"]) count(got, draw);
        }
        return got;
    };
    // The exports are frozen: the page's scripts read them through this
    // copy. With `exported` false it lacks the question, as an older wasm.
    due.watch = (exported) => {
        const exports = { ...wasm_exports };
        const frame = exports.frame;
        exports.frame = () => { due.ran = true; frame(); };
        if (!exported) delete exports.shuyi_frame_due;
        wasm_exports = exports;
    };
    due.step = (frames) => Array.from({ length: frames }, () => {
        now += 1000 / 60;
        due.paints = 0;
        due.ran = false;
        const calls = waiting;
        waiting = new Map();
        for (const call of calls.values()) call(now);
        // Read here: a canvas shown keeps nothing to read.
        if (due.ran) due.picture = document.getElementById("glcanvas").toDataURL();
        return { ran: due.ran, paints: due.paints };
    });
})();
"""

# Hides the page or leaves it, and shows it again, as the browser's events
# say: `shuyiLifecycle.<step>()`. `hide` and `leave` log a marker before the
# event and one after, in one task, so no animation frame comes between.
LIFECYCLE_DRIVER = """(() => {
    const read = (state) => Object.defineProperty(document, "visibilityState", { configurable: true, value: state });
    const change = (state) => { read(state); document.dispatchEvent(new Event("visibilitychange")); };
    const page = (name) => window.dispatchEvent(new PageTransitionEvent(name, { persisted: true }));
    const marked = (name, event) => () => {
        console.log(`shuyi-lifecycle: ${name} begins`);
        event();
        console.log(`shuyi-lifecycle: ${name} ends`);
    };
    window.shuyiLifecycle = {
        hide: marked("hide", () => change("hidden")),
        show: () => change("visible"),
        leave: marked("leave", () => page("pagehide")),
        back: () => page("pageshow"),
    };
})();
"""

# What a debug build logs of the events `lifecycle` reads.
SUSPEND_LINE = "system event: Suspend"
RESUME_LINE = "system event: Resume"

# Decodes a PNG in a blank page and counts the colours in it, up to two.
COUNT_COLOURS = """async (url) => {
    const image = new Image();
    image.src = url;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(0, 0, image.width, image.height).data;
    for (let i = 4; i < data.length; i += 4) {
        for (let c = 0; c < 4; c++) {
            if (data[i + c] !== data[c]) return 2;
        }
    }
    return data.length > 0 ? 1 : 0;
}"""


class Handler(http.server.SimpleHTTPRequestHandler):
    """The folder's files, `.wasm` as `application/wasm`, with no log."""

    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".ron": "text/plain",
    }

    def log_message(self, *args: object) -> None:
        """Logs nothing: the page's own record is what counts."""


@dataclass
class Record:
    """What the page did: its console, its errors and its failed requests."""

    console: list[tuple[str, str]] = field(default_factory=list)
    page_errors: list[str] = field(default_factory=list)
    failed_requests: list[str] = field(default_factory=list)

    def on_console(self, message: ConsoleMessage) -> None:
        self.console.append((message.type, message.text))

    def on_page_error(self, error: Exception) -> None:
        self.page_errors.append(str(error))

    def on_request_failed(self, request: Request) -> None:
        if not ignored(request.url):
            self.failed_requests.append(f"{request.url}: {request.failure}")

    def on_response(self, response: Response) -> None:
        if response.status >= 400 and not ignored(response.url):
            self.failed_requests.append(f"{response.url}: status {response.status}")

    def has(self, text: str) -> bool:
        """Whether a console message contains `text`."""
        return any(text in line for _, line in self.console)

    def failures(self) -> list[str]:
        """Why the page fails, the canvas aside: one line each."""
        out = [
            f"console error: {text}"
            for kind, text in self.console
            if kind == "error" and text not in ALLOWED_CONSOLE_ERRORS
        ]
        out += [f"page error: {error}" for error in self.page_errors]
        out += [f"failed request: {request}" for request in self.failed_requests]
        return out

    def text(self) -> str:
        """The record as `console.txt` has it."""
        lines = [f"{kind}: {text}" for kind, text in self.console]
        lines += [f"pageerror: {error}" for error in self.page_errors]
        lines += [f"requestfailed: {request}" for request in self.failed_requests]
        return "".join(f"{line}\n" for line in lines)


def ignored(url: str) -> bool:
    """Whether a request's failure doesn't count: the browser's own icon."""
    return url.split("?")[0].endswith("/favicon.ico")


class JsTestsHandler(Handler):
    """`Handler`, with `JS_TESTS` at `/js-tests/`.

    Both folders' paths go through the standard handler's own, which drops
    a query, a fragment and every `..`, so no request leaves its folder.
    """

    def translate_path(self, path: str) -> str:
        if path.startswith("/js-tests/"):
            shell = self.directory
            self.directory = str(JS_TESTS)
            try:
                return super().translate_path(path[len("/js-tests") :])
            finally:
                self.directory = shell
        return super().translate_path(path)


def serve(folder: Path, handler_class: type[Handler] = Handler) -> http.server.ThreadingHTTPServer:
    """A server of `folder` on a free port of 127.0.0.1, already running."""
    handler = functools.partial(handler_class, directory=str(folder))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


class SiteHandler(http.server.BaseHTTPRequestHandler):
    """`FRAME_SITE_HTML` at every path, with no log."""

    def do_GET(self) -> None:
        body = FRAME_SITE_HTML.encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args: object) -> None:
        """Logs nothing."""


def size(text: str) -> tuple[int, int]:
    """`WxH` as a width and a height."""
    width, _, height = text.partition("x")
    try:
        return int(width), int(height)
    except ValueError:
        raise argparse.ArgumentTypeError(f"{text!r} isn't WxH, such as {DEFAULT_SIZE}") from None


def colours(browser: Browser, png: bytes) -> int:
    """How many colours `png` has: 0 when empty, 1, or 2 for more than one."""
    page = browser.new_page()
    try:
        url = "data:image/png;base64," + base64.b64encode(png).decode("ascii")
        return int(page.evaluate(COUNT_COLOURS, url))
    finally:
        page.close()


def start_coverage(context: BrowserContext, page: Page) -> CDPSession:
    """Starts V8's precise coverage of `page`, before it loads a script."""
    cdp = context.new_cdp_session(page)
    cdp.send("Profiler.enable")
    cdp.send("Profiler.startPreciseCoverage", {"callCount": True, "detailed": True})
    return cdp


def shell_file(url: str, origin: str, folder: Path) -> Path | None:
    """The file of `SHELL` the script at `url` is, or None.

    It is when the checker's own server (`origin`) served it from
    `folder`'s root, under the name of a file of `SHELL`, with that file's
    bytes: a script of another origin, a game's own script, or a plugin
    changed from the shell's, isn't, as its lines aren't the shell's.
    """
    parts = urllib.parse.urlsplit(url)
    if f"{parts.scheme}://{parts.netloc}" != origin:
        return None
    path = PurePosixPath(urllib.parse.unquote(parts.path))
    if path.suffix != ".js" or len(path.parts) != 2:
        return None
    served, shell = folder / path.name, SHELL / path.name
    if not (served.is_file() and shell.is_file()):
        return None
    if served.read_bytes() != shell.read_bytes():
        print(f"coverage: {served} isn't {shell}'s text, so it is left out")
        return None
    return shell


def take_coverage(cdp: CDPSession, folder: Path, origin: str) -> js_coverage.Coverage:
    """The line hits of each shell plugin the page loaded from `folder` at `origin`.

    Each script is the shell's file `shell_file` names, and V8's record of
    it must span that file's whole text, or it is left out.
    """
    coverage: js_coverage.Coverage = {}
    for script in cdp.send("Profiler.takePreciseCoverage")["result"]:
        shell = shell_file(script["url"], origin, folder)
        if shell is None:
            continue
        source = shell.read_bytes().decode("utf-8")
        if not js_coverage.spans(source, script["functions"]):
            print(f"coverage: what ran at {script['url']} isn't {shell}'s length, so it is left out")
            continue
        name = shell.relative_to(ROOT).as_posix()
        js_coverage.add(coverage, name, js_coverage.line_hits(source, script["functions"]))
    return coverage


def check(
    browser: Browser,
    mode: str,
    folder: Path,
    viewport: tuple[int, int],
    seconds: float,
    out: Path,
    coverage: Path | None = None,
    no_black: bool = False,
    max_frame: float | None = None,
) -> tuple[list[str], Record]:
    """Opens `folder`'s page as `mode` says: why it fails, if it does, and its record.

    With `coverage`, the shell's plugins' line hits are merged into that file.
    With `no_black`, a frame of one colour after the first picture fails it, and
    with `max_frame`, a frame that holds the page for more milliseconds than that.
    """
    record = Record()
    server = serve(folder)
    context = browser.new_context(
        viewport={"width": viewport[0], "height": viewport[1]},
        device_scale_factor=1,
    )
    try:
        page = context.new_page()
        page.on("console", record.on_console)
        page.on("pageerror", record.on_page_error)
        page.on("requestfailed", record.on_request_failed)
        page.on("response", record.on_response)
        if mode == "boot":
            page.add_init_script(f"({WATCH_DECODES})()")
        if no_black:
            page.add_init_script(f"({WATCH_FRAMES})()")
        if max_frame is not None:
            page.add_init_script(f"({WATCH_GAPS})()")
        cdp = start_coverage(context, page) if coverage else None
        host, port = server.server_address[:2]
        page.goto(f"http://{host}:{port}/index.html", wait_until="load")
        failures = run(page, mode, record, seconds)
        if mode == "boot":
            failures += undecoded(page)
        if max_frame is not None:
            print(f"sounds: the browser was asked about {page.evaluate('() => window.shuyiDecodes.asked')}")
            failures += slow_frames(page.evaluate("() => window.shuyiGaps"), max_frame)
        failures = record.failures() + failures
        if no_black:
            waited(page, "() => window.shuyiFrames.done", NO_BLACK_TIMEOUT)
            failures += black_frames(page.evaluate("() => window.shuyiFrames"))
        if cdp is not None and coverage is not None:
            js_coverage.merge_into(coverage, take_coverage(cdp, folder, f"http://{host}:{port}"))
        png = save(page, record, out)
        if mode == "boot" and png is not None and colours(browser, png) < 2:
            failures.append("the canvas is one colour")
        if png is None:
            failures.append("the page has no canvas")
        return failures, record
    finally:
        context.close()
        server.shutdown()
        server.server_close()


def settle(page: Page, seconds: float) -> dict[str, object]:
    """Waits up to `seconds` for the page to run or fail: what it then shows."""
    try:
        page.wait_for_function(SETTLED, timeout=seconds * 1000)
    except PlaywrightTimeoutError:
        pass
    return page.evaluate(PANEL)


def not_running(shown: dict[str, object]) -> list[str]:
    """Why a page that should run doesn't, if it doesn't."""
    if shown["state"] == "running":
        return []
    if shown["state"] == "error":
        return [f"the page shows the error {shown['code']}: {shown['text']}"]
    return [f"the page never ran: data-shuyi is {shown['state']!r}"]


def run(page: Page, mode: str, record: Record, seconds: float) -> list[str]:
    """Lets the page run as `mode` says, and gives why it fails, if it does."""
    if mode == "boot":
        failures = not_running(settle(page, seconds))
        page.wait_for_timeout(seconds * 1000)
        return failures + other_buttons(page) + unused_buffers(page)
    deadline = time.monotonic() + CAPTURE_TIMEOUT
    while not record.has(DONE):
        if time.monotonic() > deadline:
            return [f"no {DONE!r} in {CAPTURE_TIMEOUT} seconds"]
        page.wait_for_timeout(250)
    return []


def waited(page: Page, until: str, seconds: float) -> bool:
    """Waits up to `seconds` for `until` to hold in the page: whether it does.

    By a timer, not the page's animation frames, which `WATCH_FRAMES` reads.
    """
    try:
        page.wait_for_function(until, timeout=seconds * 1000, polling=50)
    except PlaywrightTimeoutError:
        return False
    return True


def undecoded(page: Page) -> list[str]:
    """Why the page still waits for the browser to decode a sound, if it does."""
    if waited(page, "() => window.shuyiDecodes.out === 0", DECODE_TIMEOUT):
        return []
    out = page.evaluate("() => window.shuyiDecodes.out")
    return [f"the browser never answered about {out} sound file{'' if out == 1 else 's'}, which never play"]


def black_frames(seen: dict[str, int]) -> list[str]:
    """Why the frames `WATCH_FRAMES` read fail the page, if they do."""
    print(f"frames: {seen['pictures']} pictures, {seen['black']} of one colour after the first")
    if seen["pictures"] == 0:
        return ["no frame showed a picture"]
    if seen["black"] > 0:
        return [f"{seen['black']} frames of one colour just after the first picture"]
    if not seen["done"]:
        return [f"{seen['pictures']} frames painted in {NO_BLACK_TIMEOUT} seconds, fewer than {NO_BLACK_FRAMES}"]
    return []


def slow_frames(seen: dict[str, float | None], most: float) -> list[str]:
    """Why the frames `WATCH_GAPS` timed fail the page, if they do."""
    held = f"{seen['held']:.1f} ms in one frame, {seen['held_at'] / 1000:.2f} s after the first"
    longest = f"{seen['longest']:.1f} ms between two frames, {seen['at'] / 1000:.2f} s after the first"
    print(f"gaps: a first frame of {seen['first']:.1f} ms, then {seen['frames']:.0f} frames, at most {held}, and {longest}")
    if seen["frames"] == 0:
        return ["no frame came after the game's first"]
    failures = []
    if seen["late"] is not None:
        failures.append(f"the sound output opened {seen['late'] / 1000:.2f} s after the game's first frame, not in it")
    if seen["held"] > most:
        failures.append(f"{SLOW}{held}: more than {most:g}")
    if seen["longest"] > MOST_GAP:
        failures.append(f"{SLOW}{longest}: more than {MOST_GAP}")
    return failures


def unless_slow_again(boot: Callable[[], tuple[list[str], Record]]) -> tuple[list[str], Record]:
    """What `boot` gives, asked again while the page is slow and nothing else, `TRIES` times in all."""
    for again in range(1, TRIES):
        failures, record = boot()
        if not failures or any(not failure.startswith(SLOW) for failure in failures):
            return failures, record
        print(f"try {again} of {TRIES}: {'; '.join(failures)}")
    return boot()


def other_buttons(page: Page) -> list[str]:
    """Why the mouse's other buttons over the canvas aren't the game's, if they aren't."""
    if page.query_selector("canvas") is None:
        return []
    menu, back, forward = page.evaluate(OTHER_BUTTONS)
    failures = []
    if not menu:
        failures.append("a right click over the canvas opens the browser's menu")
    if not (back and forward):
        failures.append("the back or forward button over the canvas leaves the page")
    return failures


def unused_buffers(page: Page) -> list[str]:
    """Why the canvas's context has a buffer the 2D renderer never uses, if it has."""
    attributes = page.evaluate(CONTEXT_ATTRIBUTES)
    if attributes is None:
        return []
    return [f"the canvas's context has {name}" for name in UNUSED_BUFFERS if attributes[name]]


def save(page: Page, record: Record, out: Path) -> bytes | None:
    """Writes `console.txt` and the canvas's `page.png` into `out`, and gives the picture."""
    out.mkdir(parents=True, exist_ok=True)
    (out / "console.txt").write_text(record.text(), encoding="utf-8", newline="\n")
    canvas = page.query_selector("canvas")
    if canvas is None:
        return None
    png = canvas.screenshot()
    (out / "page.png").write_bytes(png)
    return png


class OctetHandler(Handler):
    """`Handler`, with `.wasm` as a type `compileStreaming` refuses."""

    extensions_map = {**Handler.extensions_map, ".wasm": "application/octet-stream"}


class SlowHandler(Handler):
    """`Handler`, sending the `.wasm` at `SLOW_RATE`."""

    def copyfile(self, source, outputfile) -> None:
        if not self.path.split("?")[0].endswith(".wasm"):
            super().copyfile(source, outputfile)
            return
        try:
            while chunk := source.read(SLOW_CHUNK):
                outputfile.write(chunk)
                time.sleep(len(chunk) / SLOW_RATE)
        except ConnectionError:
            pass


def shows(shown: dict[str, object], code: str) -> list[str]:
    """Why the page doesn't show the error `code` as it should, if it doesn't."""
    words, reload = ERRORS[code]
    if (shown["state"], shown["code"]) != ("error", code):
        return [f"{code}: the page is {shown['state']!r} with the code {shown['code']!r}"]
    failures = []
    if words not in str(shown["text"]):
        failures.append(f"{code}: the panel doesn't say {words!r}: {shown['text']!r}")
    if shown["reload"] != reload:
        failures.append(f"{code}: whether a Reload button shows is {shown['reload']}")
    return failures


@dataclass
class Case:
    """A page `errors` opens: its folder, its server and how it is checked."""

    name: str
    folder: Path
    check: Callable[[Page], list[str]]
    handler: type[Handler] = Handler
    init: str = ""
    from_disk: bool = False


def open_case(browser: Browser, case: Case, out: Path, coverage: Path | None) -> list[str]:
    """Why `case`'s page isn't as it should be, if it isn't, a dialog of its included."""
    failures: list[str] = []

    def on_dialog(dialog) -> None:
        failures.append(f"{case.name}: a dialog: {dialog.message}")
        dialog.dismiss()

    server = serve(case.folder, case.handler)
    context = browser.new_context(viewport={"width": 640, "height": 480})
    try:
        page = context.new_page()
        page.on("dialog", on_dialog)
        if case.init:
            page.add_init_script(case.init)
        cdp = start_coverage(context, page) if coverage else None
        host, port = server.server_address[:2]
        origin = f"http://{host}:{port}"
        url = (case.folder / "index.html").resolve().as_uri() if case.from_disk else f"{origin}/index.html"
        page.goto(url, wait_until="commit")
        failures += case.check(page)
        (out / f"{case.name}.png").write_bytes(page.screenshot())
        if cdp is not None and coverage is not None and not case.from_disk:
            js_coverage.merge_into(coverage, take_coverage(cdp, case.folder, origin))
    finally:
        context.close()
        server.shutdown()
        server.server_close()
    print(f"{case.name}: {'FAILED' if failures else 'as it should be'}")
    return failures


def errors(browser: Browser, without_webgl: Browser, folder: Path, seconds: float, out: Path, coverage: Path | None) -> list[str]:
    """Why the start's states and errors on copies of `folder`'s page aren't right, if they aren't."""
    wasm = next(folder.glob("*.wasm")).name
    out.mkdir(parents=True, exist_ok=True)

    def shows_code(code: str) -> Callable[[Page], list[str]]:
        return lambda page: shows(settle(page, seconds), code)

    def crash(page: Page) -> list[str]:
        ran = not_running(settle(page, seconds))
        page.evaluate(CRASH)
        return ran + shows(page.evaluate(PANEL), "crash")

    def runs(page: Page) -> list[str]:
        return not_running(settle(page, seconds))

    def unsized(page: Page) -> list[str]:
        shown = settle(page, seconds)
        counted = [f"unsized: the line counts: {shown['line']!r}"] if " MB" in str(shown["line"]) else []
        return not_running(shown) + counted

    def slow(page: Page) -> list[str]:
        try:
            page.wait_for_function(COUNTS, timeout=seconds * 1000)
        except PlaywrightTimeoutError:
            return [f"slow: the line never counted: {page.evaluate(PANEL)}"]
        (out / "slow-loading.png").write_bytes(page.screenshot())
        return not_running(settle(page, seconds + (folder / wasm).stat().st_size / SLOW_RATE))

    with tempfile.TemporaryDirectory() as temporary:
        def copy_of(name: str) -> Path:
            copy = Path(temporary) / name
            shutil.copytree(folder, copy)
            return copy

        missing = copy_of("download")
        (missing / wasm).unlink()
        broken = copy_of("start")
        (broken / wasm).write_bytes(b"not a wasm program")
        unfilled = copy_of("unsized")
        text = (unfilled / "index.html").read_text(encoding="utf-8")
        text, filled = re.subn(r'"[0-9]+"\)\) shuyi_fetch_pack', '"%WASM_BYTES%")) shuyi_fetch_pack', text)
        (unfilled / "index.html").write_text(text, encoding="utf-8")

        failures = [] if filled == 1 else ["unsized: the page's last call has no size to take out"]
        for case in [
            Case("download", missing, shows_code("download")),
            Case("start", broken, shows_code("start")),
            Case("file", folder, shows_code("file"), from_disk=True),
            Case("wasm", folder, shows_code("wasm"), init="delete window.WebAssembly;"),
            Case("crash", folder, crash),
            Case("octet-stream", folder, runs, handler=OctetHandler),
            Case("unsized", unfilled, unsized),
            Case("slow", folder, slow, handler=SlowHandler),
        ]:
            failures += open_case(browser, case, out, coverage)
        failures += open_case(without_webgl, Case("webgl", folder, shows_code("webgl")), out, coverage)
    return failures


def framed(browser: Browser, folder: Path, seconds: float) -> list[str]:
    """Why `folder`'s page doesn't get the keys inside another site's frame, if it doesn't.

    Three cases: the site adds the frame and shows it at once; it shows it
    `HIDE_MS` later; and its Fullscreen button fullscreens it. In each, a
    key pressed on the site with no click on the page must reach the
    page's canvas, which the bundle reads the keys on. Headless Chromium
    gives its pages focus, so the frame shown late passes here even when
    the page doesn't take focus; Chrome on a desktop doesn't.
    """
    server = serve(folder)
    host, port = server.server_address[:2]
    url = f"http://{host}:{port}/index.html"
    site_server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), SiteHandler)
    threading.Thread(target=site_server.serve_forever, daemon=True).start()
    site = f"http://localhost:{site_server.server_address[1]}/"
    failures = []
    try:
        for case in ["shown", "hide", "fullscreen"]:
            context = browser.new_context(viewport={"width": 800, "height": 600})
            try:
                page = context.new_page()
                page.goto(f"{site}?{case}&page={url}", wait_until="load")
                page.click("#run")
                game = page.wait_for_selector("iframe", state="attached").content_frame()
                game.wait_for_selector("#glcanvas", state="attached")
                game.wait_for_load_state("load")
                game.evaluate(COUNT_KEYS)
                page.wait_for_timeout(seconds * 1000 + (HIDE_MS if case == "hide" else 0))
                if case == "fullscreen":
                    page.click("#fullscreen")
                    page.wait_for_timeout(1000)
                    if not page.evaluate("document.fullscreenElement !== null"):
                        failures.append(f"{case}: the site's frame didn't go fullscreen")
                        continue
                    game.evaluate("window.shuyiFrameKeys = 0")
                page.keyboard.press("ArrowDown")
                keys = game.evaluate("window.shuyiFrameKeys")
                if keys != 1:
                    failures.append(f"{case}: a key pressed with no click reached the canvas {keys} times, not once")
            finally:
                context.close()
    finally:
        for running in (server, site_server):
            running.shutdown()
            running.server_close()
    return failures


def due(browser: Browser, folder: Path, seconds: float, out: Path) -> list[str]:
    """Why `folder`'s page (Hello, Grid's) runs or paints the wrong frames, if it does.

    The game is due in every other of the browser's frames; when it isn't,
    the other cases mean nothing and aren't run. Each case opens the page
    afresh and takes up to `seconds` to start.
    """
    server = serve(folder)
    host, port = server.server_address[:2]
    out.mkdir(parents=True, exist_ok=True)
    failures = []

    def opened(name: str, case: Callable[[Page], list[str]], exported: bool = True) -> None:
        context = browser.new_context(viewport={"width": 784, "height": 784}, device_scale_factor=1)
        try:
            page = context.new_page()
            page.add_init_script(DUE_DRIVER)
            for key, value in DUE_SAVED.items():
                page.add_init_script(f"localStorage.setItem({json.dumps(key)}, {json.dumps(value)});")
            record = Record()
            page.on("console", record.on_console)
            page.on("pageerror", record.on_page_error)
            page.goto(f"http://{host}:{port}/index.html", wait_until="load")
            # The page runs before the browser has decoded the game's sounds,
            # which takes real time; the loop paces its frames only then. A
            # page that never does is each case's to fail.
            deadline = time.monotonic() + seconds
            while time.monotonic() < deadline:
                early = not step(page, 1)[0]["paints"]
                if page.evaluate(PANEL)["state"] == "error" or (early and page.evaluate(SETTLED)):
                    break
                page.wait_for_timeout(5)
            why = not_running(page.evaluate(PANEL))
            if not why:
                page.evaluate("(exported) => shuyiDue.watch(exported)", exported)
                page.mouse.move(*DUE_POINTER)
                # Under the 60 of the game's frames it rests after, with the
                # case's own.
                step(page, 40)
                why = case(page)
                (out / f"{name}.png").write_bytes(base64.b64decode(picture(page).partition(",")[2]))
            (out / f"{name}.txt").write_text(record.text(), encoding="utf-8", newline="\n")
            failures.extend(f"{name}: {line}" for line in why + record.failures())
        finally:
            context.close()

    pictures: dict[str, str] = {}

    def pressed(name: str, presses: list[Callable[[Page], None]], frames_between: int) -> Callable[[Page], list[str]]:
        """The title's picture a second after `presses`, `frames_between` of the browser's frames apart."""

        def case(page: Page) -> list[str]:
            to_early(page)
            for press in presses:
                press(page)
                step(page, frames_between)
            step(page, 60)
            pictures[name] = picture(page)
            return []

        return case

    def down(page: Page) -> None:
        page.keyboard.press("ArrowDown")

    def confirm(page: Page) -> None:
        page.mouse.click(*DUE_POINTER, button="right")

    try:
        opened("cadence", cadence)
        if failures:
            return failures
        opened("resting", resting)
        opened("resize", resized)
        opened("no-export", every_frame, exported=False)
        # Between two of the game's frames come two of the browser's: the
        # second press is after the early one.
        opened("together", pressed("together", [down, confirm], 1))
        opened("apart", pressed("apart", [down, confirm], 8))
        opened("reversed", pressed("reversed", [confirm, down], 1))
        opened("key", pressed("key", [down], 1))
        opened("nothing", pressed("nothing", [], 1))
        if len(pictures) == 5:
            if pictures["together"] != pictures["apart"]:
                failures.append("a key and a button pressed between two game frames don't do what they do apart")
            for other in ("reversed", "key", "nothing"):
                if pictures["together"] == pictures[other]:
                    failures.append(f"a key and a button pressed between two game frames show the picture of {other!r}")
    finally:
        server.shutdown()
        server.server_close()
    return failures


def lifecycle(browser: Browser, folder: Path, seconds: float, out: Path) -> list[str]:
    """Why `folder`'s page (a debug build) isn't suspended inside the browser's event, if it isn't.

    The page is hidden and shown, then left and come back to. Its frame cap
    is 30, so the frame run inside the event is often one that isn't due.
    """
    server = serve(folder)
    host, port = server.server_address[:2]
    out.mkdir(parents=True, exist_ok=True)
    context = browser.new_context(viewport={"width": 784, "height": 784}, device_scale_factor=1)
    record = Record()
    failures: list[str] = []
    try:
        page = context.new_page()
        page.add_init_script(LIFECYCLE_DRIVER)
        for key, value in DUE_SAVED.items():
            page.add_init_script(f"localStorage.setItem({json.dumps(key)}, {json.dumps(value)});")
        page.on("console", record.on_console)
        page.on("pageerror", record.on_page_error)
        page.goto(f"http://{host}:{port}/index.html", wait_until="load")
        waited(page, SETTLED, seconds)
        failures = not_running(page.evaluate(PANEL))
        if not failures:
            # The first frames load the game.
            page.wait_for_timeout(2000)
            for away, back in (("hide", "show"), ("leave", "back")):
                page.evaluate(f"shuyiLifecycle.{away}()")
                page.wait_for_timeout(500)
                page.evaluate(f"shuyiLifecycle.{back}()")
                page.wait_for_timeout(500)
                failures.extend(suspended(away, [text for _, text in record.console]))
        (out / "console.txt").write_text(record.text(), encoding="utf-8", newline="\n")
        return failures + record.failures()
    finally:
        context.close()
        server.shutdown()
        server.server_close()


def suspended(away: str, console: list[str]) -> list[str]:
    """Why `console` doesn't show one Suspend inside `away`'s event and one Resume after it, if it doesn't."""
    markers = [f"shuyi-lifecycle: {away} {end}" for end in ("begins", "ends")]
    if any(marker not in console for marker in markers):
        return [f"{away}: the event didn't return"]
    begins, ends = (console.index(marker) for marker in markers)

    def heard(line: str, lines: list[str]) -> int:
        return sum(line in text for text in lines)

    failures = []
    inside, after = console[begins:ends], console[ends:]
    if heard(SUSPEND_LINE, inside) != 1:
        failures.append(f"{away}: the game heard Suspend {heard(SUSPEND_LINE, inside)} times inside the browser's event, not once")
    if heard(RESUME_LINE, inside) != 0 or heard(RESUME_LINE, after) != 1:
        failures.append(f"{away}: the game heard Resume {heard(RESUME_LINE, after)} times after the page came back, not once")
    return failures


def step(page: Page, frames: int) -> list[dict[str, object]]:
    """Runs `frames` of the browser's frames of `due`: whether each ran the game, and what it painted."""
    return page.evaluate("(frames) => shuyiDue.step(frames)", frames)


def picture(page: Page) -> str:
    """The canvas as the game last painted it, as a data URL."""
    return page.evaluate("shuyiDue.picture")


def to_early(page: Page) -> None:
    """Steps `due`'s page until its next frame is one the game isn't due for."""
    if not step(page, 1)[0]["ran"]:
        step(page, 1)


def cadence(page: Page) -> list[str]:
    """Why a second of frames doesn't run and paint every other one, if it doesn't."""
    frames = step(page, 60)
    ran = [bool(frame["ran"]) for frame in frames]
    failures = []
    if ran not in ([True, False] * 30, [False, True] * 30):
        failures.append(f"{sum(ran)} of 60 frames ran the game at a cap of 30, not every other one")
    early = [frame["paints"] for frame in frames if not frame["ran"] and frame["paints"]]
    if early:
        failures.append(f"{len(early)} frames painted with the game not due: {early[0]} draw calls and clears in the first")
    if any(frame["ran"] and not frame["paints"] for frame in frames):
        failures.append("a frame that ran the game painted nothing")
    return failures


def resting(page: Page) -> list[str]:
    """Why the title, left alone, doesn't rest at 20 frames a second until a key, if it doesn't."""
    step(page, 150)
    frames = step(page, 60)
    ran = [index for index, frame in enumerate(frames) if frame["ran"]]
    failures = []
    if not ran or ran[0] > 2 or ran != list(range(ran[0], 60, 3)):
        failures.append(f"{len(ran)} of 60 frames ran the game at rest, not one in three")
    early = [frame["paints"] for frame in frames if not frame["ran"] and frame["paints"]]
    if early:
        failures.append(f"{len(early)} frames painted with the resting game not due")
    if any(frame["ran"] and not frame["paints"] for frame in frames):
        failures.append("a frame that ran the resting game painted nothing")
    before = picture(page)
    page.keyboard.press("ArrowDown")
    # The rest's next frame reads the key, and the one after it is due at once.
    woken = [bool(frame["ran"]) for frame in step(page, 33)]
    first = woken.index(True) if True in woken else len(woken)
    if first > 2 or not all(woken[first:first + 2]):
        failures.append("the frame after a key pressed at rest waited for the rest's rate")
    # Then the player's cap of 30 holds.
    after = woken[first + 2:]
    if not after or any(a == b for a, b in zip(after, after[1:])):
        failures.append(f"{sum(woken)} of 33 frames ran after a key pressed at rest, not every other one")
    if picture(page) == before:
        failures.append("a key pressed at rest changed nothing")
    return failures


def every_frame(page: Page) -> list[str]:
    """Why a wasm without the export doesn't run in every frame, if it doesn't."""
    ran = sum(bool(frame["ran"] and frame["paints"]) for frame in step(page, 60))
    return [] if ran == 60 else [f"{ran} of 60 frames ran and painted, not all"]


def resized(page: Page) -> list[str]:
    """Why a resize, which clears the canvas, isn't painted in the next frame, if it isn't."""
    to_early(page)
    page.set_viewport_size({"width": 700, "height": 784})
    page.wait_for_function("document.getElementById('glcanvas').width === 700", polling=20)
    first, second = step(page, 2)
    if not (first["ran"] and first["paints"]):
        return ["the frame after a resize painted nothing"]
    return ["the frame after the one a resize forced ran the game too"] if second["ran"] else []


def js_tests(browser: Browser, folder: Path, out: Path, coverage: Path) -> tuple[list[str], Record]:
    """Runs the JS tests over the shell's files in `folder`: why they fail, if they do.

    Each case's line is printed; the plugins' line hits are merged into
    `coverage`.
    """
    record = Record()
    server = serve(folder, JsTestsHandler)
    context = browser.new_context()
    try:
        page = context.new_page()
        page.on("console", record.on_console)
        page.on("pageerror", record.on_page_error)
        page.on("requestfailed", record.on_request_failed)
        page.on("response", record.on_response)
        cdp = start_coverage(context, page)
        host, port = server.server_address[:2]
        page.goto(f"http://{host}:{port}/js-tests/index.html", wait_until="load")
        failures = []
        deadline = time.monotonic() + CAPTURE_TIMEOUT
        while not record.has(JS_DONE) and not record.page_errors:
            if time.monotonic() > deadline:
                break
            page.wait_for_timeout(250)
        cases = [text for _, text in record.console if text.startswith((JS_OK, JS_FAIL))]
        for case in cases:
            print(case)
        failures += [case for case in cases if case.startswith(JS_FAIL)]
        if not any(case.startswith(JS_OK) for case in cases):
            failures.append("no case passed")
        if not record.has(JS_DONE):
            failures.append(f"no {JS_DONE!r}")
        js_coverage.merge_into(coverage, take_coverage(cdp, folder, f"http://{host}:{port}"))
        out.mkdir(parents=True, exist_ok=True)
        (out / "console.txt").write_text(record.text(), encoding="utf-8", newline="\n")
        return record.failures() + failures, record
    finally:
        context.close()
        server.shutdown()
        server.server_close()


def report(name: str, failures: list[str], out: Path) -> bool:
    """Prints whether the page passed and why not, and gives whether it did."""
    if not failures:
        print(f"{name}: passed ({out})")
        return True
    print(f"{name}: FAILED ({out})")
    for failure in failures:
        print(f"  {failure}")
    return False


def fixtures(browser: Browser, out: Path) -> bool:
    """Checks that each page in `fixtures/` fails `boot`, naming why."""
    here = Path(__file__).resolve().parent / "fixtures"
    passed = True
    for name, reason in FIXTURES.items():
        max_frame = FIXTURE_FRAME if name in FRAME_FIXTURES else None
        no_black = name == "black-frame"
        failures, _ = check(browser, "boot", here / name, size(DEFAULT_SIZE), 1, out / name, no_black=no_black, max_frame=max_frame)
        if any(reason in failure for failure in failures):
            print(f"{name}: failed as it should: {reason}")
        else:
            print(f"{name}: should fail naming {reason!r}, and gave {failures}")
            passed = False
    return passed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=["boot", "capture", "due", "errors", "fixtures", "frame", "js-tests", "lifecycle"])
    parser.add_argument("dir", nargs="?", type=Path, help="the folder of the page (index.html)")
    parser.add_argument("--seconds", type=float, default=5, help="how long boot runs (5 unless given)")
    parser.add_argument("--size", type=size, default=size(DEFAULT_SIZE), help=f"the page's size, WxH ({DEFAULT_SIZE} unless given)")
    parser.add_argument("--out", type=Path, help="where page.png and console.txt go")
    parser.add_argument("--coverage", type=Path, help="the lcov file boot and js-tests merge the plugins' coverage into")
    parser.add_argument("--no-black", action="store_true", help="boot also fails on a frame of one colour just after the first picture")
    parser.add_argument("--max-frame", type=float, metavar="MS", help="boot also fails on a frame that holds the page for more than MS milliseconds")
    args = parser.parse_args()
    # The capture lines have `×` in them, whatever the terminal's code page.
    sys.stdout.reconfigure(encoding="utf-8")
    if (args.dir is None) != (args.mode == "fixtures"):
        parser.error("every mode but fixtures takes a folder; fixtures takes none")
    if args.coverage is not None and args.mode not in ("boot", "errors", "js-tests"):
        parser.error("only boot, errors and js-tests take --coverage")
    if args.no_black and args.mode != "boot":
        parser.error("only boot takes --no-black")
    if args.max_frame is not None and args.mode != "boot":
        parser.error("only boot takes --max-frame")
    out = args.out or Path("target/web-check") / args.mode
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=CHROMIUM_ARGS)
        print(f"Chromium {browser.version}, {' '.join(CHROMIUM_ARGS)}")
        try:
            if args.mode == "fixtures":
                return 0 if fixtures(browser, out) else 1
            if args.mode == "errors":
                without_webgl = playwright.chromium.launch(args=["--disable-webgl"])
                try:
                    failures = errors(browser, without_webgl, args.dir, args.seconds * 4, out, args.coverage)
                finally:
                    without_webgl.close()
                return 0 if report(f"errors {args.dir}", failures, out) else 1
            if args.mode == "due":
                failures = due(browser, args.dir, args.seconds * 4, out)
                return 0 if report(f"due {args.dir}", failures, out) else 1
            if args.mode == "lifecycle":
                failures = lifecycle(browser, args.dir, args.seconds * 4, out)
                return 0 if report(f"lifecycle {args.dir}", failures, out) else 1
            if args.mode == "frame":
                failures = framed(browser, args.dir, min(args.seconds, 2))
                return 0 if report(f"frame {args.dir}", failures, out) else 1
            if args.mode == "js-tests":
                coverage = args.coverage or JS_COVERAGE
                failures, _ = js_tests(browser, args.dir, out, coverage)
                print(f"coverage: {coverage}")
                return 0 if report(f"js-tests {args.dir}", failures, out) else 1

            def opened(browser: Browser) -> tuple[list[str], Record]:
                return check(browser, args.mode, args.dir, args.size, args.seconds, out, args.coverage, args.no_black, args.max_frame)

            def afresh() -> tuple[list[str], Record]:
                # A browser that opened the page before has its sound output and its wasm at hand.
                own = playwright.chromium.launch(args=CHROMIUM_ARGS)
                try:
                    return opened(own)
                finally:
                    own.close()

            failures, record = opened(browser) if args.max_frame is None else unless_slow_again(afresh)
            for _, text in record.console:
                if "shuyi-capture: " in text:
                    print(text)
            return 0 if report(f"{args.mode} {args.dir}", failures, out) else 1
        finally:
            browser.close()


if __name__ == "__main__":
    sys.exit(main())
