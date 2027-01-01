"""Tests of `check.py`'s server (ticket 3598). Needs Playwright, as `check.py` does.

Run from the repository's root, in the checker's venv:

    python -m unittest discover -s tools/web-check -p "test_*.py"
"""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from check import JS_TESTS, SHELL, JsTestsHandler, long_gaps, shell_file, suspended


def served(path: str) -> Path:
    """The file `JsTestsHandler` serves at `path`, with `SHELL` at the root."""
    handler = JsTestsHandler.__new__(JsTestsHandler)
    handler.directory = str(SHELL)
    return Path(handler.translate_path(path)).resolve()


def inside(path: Path, folder: Path) -> bool:
    return path == folder.resolve() or folder.resolve() in path.parents


class JsTestsPaths(unittest.TestCase):
    def test_the_page_and_the_shell(self) -> None:
        self.assertEqual(served("/js-tests/index.html"), (JS_TESTS / "index.html").resolve())
        self.assertEqual(served("/js-tests/index.html?a=1#b"), (JS_TESTS / "index.html").resolve())
        self.assertEqual(served("/js-tests/"), JS_TESTS.resolve())
        self.assertEqual(served("/net.js"), (SHELL / "net.js").resolve())

    def test_no_request_leaves_its_folder(self) -> None:
        for path in [
            "/js-tests/../../../Cargo.toml",
            "/js-tests/%2e%2e/%2e%2e/%2e%2e/Cargo.toml",
            "/js-tests/..%2f..%2f..%2fCargo.toml",
            "/js-tests//etc/passwd",
            "/js-tests/C:/Windows/win.ini",
        ]:
            with self.subTest(path=path):
                self.assertTrue(inside(served(path), JS_TESTS), served(path))
        for path in ["/../../../Cargo.toml", "/%2e%2e/%2e%2e/Cargo.toml"]:
            with self.subTest(path=path):
                self.assertTrue(inside(served(path), SHELL), served(path))


class LongGaps(unittest.TestCase):
    def test_only_a_gap_over_the_most_fails(self) -> None:
        seen = {"first": 300, "frames": 9, "longest": 100, "at": 1500}
        self.assertEqual(long_gaps(seen, 100), [])
        self.assertEqual(
            long_gaps(seen, 99),
            ["100.0 ms between two frames, 1.50 s after the first: more than 99"],
        )

    def test_a_page_with_no_second_frame_fails(self) -> None:
        seen = {"first": 5, "frames": 0, "longest": 0, "at": 0}
        self.assertEqual(long_gaps(seen, 100), ["no frame came after the game's first"])


class ShellFile(unittest.TestCase):
    ORIGIN = "http://127.0.0.1:8000"

    def test_the_checkers_own_copy_of_a_plugin(self) -> None:
        self.assertEqual(shell_file(f"{self.ORIGIN}/net.js", self.ORIGIN, SHELL), SHELL / "net.js")
        self.assertEqual(shell_file(f"{self.ORIGIN}/net.js?v=2", self.ORIGIN, SHELL), SHELL / "net.js")

    def test_another_origin_or_path_isnt(self) -> None:
        for url in [
            "http://127.0.0.1:8001/net.js",
            "https://127.0.0.1:8000/net.js",
            "http://cdn.example/net.js",
            f"{self.ORIGIN}/js-tests/net.js",
            f"{self.ORIGIN}/index.html",
            f"{self.ORIGIN}/missing.js",
        ]:
            with self.subTest(url=url):
                self.assertIsNone(shell_file(url, self.ORIGIN, SHELL))

    def test_a_changed_copy_isnt(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            copy = Path(folder) / "net.js"
            copy.write_bytes((SHELL / "net.js").read_bytes() + b"\n")
            self.assertIsNone(shell_file(f"{self.ORIGIN}/net.js", self.ORIGIN, Path(folder)))


class Suspended(unittest.TestCase):
    BEGINS, ENDS = "shuyi-lifecycle: hide begins", "shuyi-lifecycle: hide ends"
    SUSPEND, RESUME = "0.1 INFO platform: system event: Suspend", "0.2 INFO platform: system event: Resume"

    def test_a_suspend_inside_the_event_and_a_resume_after_pass(self) -> None:
        self.assertEqual(suspended("hide", [self.BEGINS, self.SUSPEND, self.ENDS, self.RESUME]), [])

    def test_a_suspend_after_the_event_fails(self) -> None:
        failures = suspended("hide", [self.BEGINS, self.ENDS, self.SUSPEND, self.RESUME])
        self.assertEqual(failures, ["hide: the game heard Suspend 0 times inside the browser's event, not once"])

    def test_no_resume_or_two_fail(self) -> None:
        for resumes in (0, 2):
            with self.subTest(resumes=resumes):
                failures = suspended("hide", [self.BEGINS, self.SUSPEND, self.ENDS] + [self.RESUME] * resumes)
                self.assertEqual(len(failures), 1)
                self.assertIn(f"heard Resume {resumes} times", failures[0])

    def test_an_event_that_never_returns_fails(self) -> None:
        self.assertEqual(suspended("hide", [self.BEGINS, self.SUSPEND]), ["hide: the event didn't return"])


if __name__ == "__main__":
    unittest.main()
