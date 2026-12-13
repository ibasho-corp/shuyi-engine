#!/usr/bin/env python3
"""Opens a web build in headless Chromium and checks that it runs (ticket 2019).

CI's `web-render` job runs it; `crates/cli/web/README.md`, *Checked in CI*,
says how to run it by hand. It serves a folder on 127.0.0.1, opens its
`index.html`, and records every console message, page error and failed
request (a status of 400 or more counts, `/favicon.ico` aside).

    check.py boot <dir> [--seconds N]   N seconds of frames; fails on a
                                        console error, a page error, a failed
                                        request, a canvas of one colour, or a
                                        right click or a side button over the
                                        canvas the browser acts on (2415)
    check.py capture <dir>              a capture build (`shuyi-app`'s
                                        `capture` feature): waits for
                                        `shuyi-capture: done`; fails on a
                                        console error (a failed capture is
                                        one), a page error, a failed
                                        request, or no `done`
    check.py fixtures                   the pages in `fixtures/`, each of
                                        which must fail `boot`, naming why
    check.py frame <dir>                the page inside another site's frame
                                        (ticket 3505): fails when a key
                                        doesn't reach its canvas without a
                                        click, after the site adds the
                                        frame, shows it late, or
                                        fullscreens it
    check.py js-tests <dir>             the shell's JS tests (ticket 3598),
                                        `js-tests/index.html` served beside
                                        the shell's files in <dir>
                                        (`crates/cli/web`): fails on a
                                        `js-test: FAIL`, a console error, a
                                        page error, a failed request, or no
                                        `js-test: done`

`boot` and `js-tests` take `--coverage <file>`: the shell's plugins' line
coverage, as V8 measures it, merged into that lcov file (`js-tests` writes
`target/web-check/js-coverage.lcov` unless given). A script counts when
its name and its text are those of a file of `crates/cli/web/`, which the
lcov names from the repository's root (`js_coverage.py`).

Each run saves the canvas (`page.png`) and the console (`console.txt`) in
`--out` (`target/web-check/<mode>` unless given). The exit code is 0 when the
page passes and 1 when it fails.
"""

from __future__ import annotations

import argparse
import base64
import functools
import http.server
import sys
import threading
import time
import urllib.parse
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath

from playwright.sync_api import Browser, BrowserContext, CDPSession, ConsoleMessage, Page, Request, Response, sync_playwright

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

# The pages `fixtures` opens, each with the text its failure must name.
FIXTURES = {
    "console-error": "console error: fixture: a console error",
    "missing-wasm": "missing.wasm",
    "one-colour": "the canvas is one colour",
    "context-menu": "a right click over the canvas opens the browser's menu",
}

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
) -> tuple[list[str], Record]:
    """Opens `folder`'s page as `mode` says: why it fails, if it does, and its record.

    With `coverage`, the shell's plugins' line hits are merged into that file.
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
        cdp = start_coverage(context, page) if coverage else None
        host, port = server.server_address[:2]
        page.goto(f"http://{host}:{port}/index.html", wait_until="load")
        failures = run(page, mode, record, seconds)
        failures = record.failures() + failures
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


def run(page: Page, mode: str, record: Record, seconds: float) -> list[str]:
    """Lets the page run as `mode` says, and gives why it fails, if it does."""
    if mode == "boot":
        page.wait_for_timeout(seconds * 1000)
        return other_buttons(page)
    deadline = time.monotonic() + CAPTURE_TIMEOUT
    while not record.has(DONE):
        if time.monotonic() > deadline:
            return [f"no {DONE!r} in {CAPTURE_TIMEOUT} seconds"]
        page.wait_for_timeout(250)
    return []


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
        failures, _ = check(browser, "boot", here / name, size(DEFAULT_SIZE), 1, out / name)
        if any(reason in failure for failure in failures):
            print(f"{name}: failed as it should: {reason}")
        else:
            print(f"{name}: should fail naming {reason!r}, and gave {failures}")
            passed = False
    return passed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=["boot", "capture", "fixtures", "frame", "js-tests"])
    parser.add_argument("dir", nargs="?", type=Path, help="the folder of the page (index.html)")
    parser.add_argument("--seconds", type=float, default=5, help="how long boot runs (5 unless given)")
    parser.add_argument("--size", type=size, default=size(DEFAULT_SIZE), help=f"the page's size, WxH ({DEFAULT_SIZE} unless given)")
    parser.add_argument("--out", type=Path, help="where page.png and console.txt go")
    parser.add_argument("--coverage", type=Path, help="the lcov file boot and js-tests merge the plugins' coverage into")
    args = parser.parse_args()
    # The capture lines have `×` in them, whatever the terminal's code page.
    sys.stdout.reconfigure(encoding="utf-8")
    if (args.dir is None) != (args.mode == "fixtures"):
        parser.error("boot, capture, frame and js-tests take a folder; fixtures takes none")
    if args.coverage is not None and args.mode not in ("boot", "js-tests"):
        parser.error("only boot and js-tests take --coverage")
    out = args.out or Path("target/web-check") / args.mode
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=CHROMIUM_ARGS)
        print(f"Chromium {browser.version}, {' '.join(CHROMIUM_ARGS)}")
        try:
            if args.mode == "fixtures":
                return 0 if fixtures(browser, out) else 1
            if args.mode == "frame":
                failures = framed(browser, args.dir, min(args.seconds, 2))
                return 0 if report(f"frame {args.dir}", failures, out) else 1
            if args.mode == "js-tests":
                coverage = args.coverage or JS_COVERAGE
                failures, _ = js_tests(browser, args.dir, out, coverage)
                print(f"coverage: {coverage}")
                return 0 if report(f"js-tests {args.dir}", failures, out) else 1
            failures, record = check(browser, args.mode, args.dir, args.size, args.seconds, out, args.coverage)
            for _, text in record.console:
                if "shuyi-capture: " in text:
                    print(text)
            return 0 if report(f"{args.mode} {args.dir}", failures, out) else 1
        finally:
            browser.close()


if __name__ == "__main__":
    sys.exit(main())
