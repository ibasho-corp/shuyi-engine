"""Tests of `check.py`'s server (ticket 3598). Needs Playwright, as `check.py` does.

Run from the repository's root, in the checker's venv:

    python -m unittest discover -s tools/web-check -p "test_*.py"
"""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from check import JS_TESTS, MOST_GAP, SHELL, TRIES, JsTestsHandler, Record, shell_file, slow_frames, suspended, unless_slow_again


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


def seen(**given: float) -> dict[str, float | None]:
    """What `WATCH_GAPS` saw of a quick page, but for what is `given`."""
    return {"first": 80, "frames": 300, "held": 6, "held_at": 200, "longest": 20, "at": 300, "late": None} | given


class SlowFrames(unittest.TestCase):
    def test_only_a_frame_over_the_most_fails(self) -> None:
        self.assertEqual(slow_frames(seen(held=100), 100), [])
        self.assertEqual(slow_frames(seen(held=101, held_at=1500), 100), ["slow: 101.0 ms in one frame, 1.50 s after the first: more than 100"])

    def test_a_wait_between_frames_that_did_little_passes(self) -> None:
        # The longest of `main`'s own run 53112005246, which failed (4751).
        self.assertEqual(slow_frames(seen(first=112.7, longest=127.7, at=430), 100), [])

    def test_a_page_held_long_outside_its_frames_fails(self) -> None:
        self.assertEqual(slow_frames(seen(longest=MOST_GAP), 100), [])
        failures = slow_frames(seen(longest=MOST_GAP + 1), 100)
        self.assertEqual(failures, [f"slow: {MOST_GAP + 1:.1f} ms between two frames, 0.30 s after the first: more than {MOST_GAP}"])

    def test_an_output_opened_after_the_first_frame_fails_however_quick(self) -> None:
        self.assertEqual(slow_frames(seen(late=620), 100), ["the sound output opened 0.62 s after the game's first frame, not in it"])

    def test_a_page_with_no_second_frame_fails(self) -> None:
        self.assertEqual(slow_frames(seen(frames=0), 100), ["no frame came after the game's first"])


class UnlessSlowAgain(unittest.TestCase):
    SLOW = slow_frames(seen(held=200), 100)
    LATE = slow_frames(seen(held=200, late=620), 100)

    def boots(self, *each: list[str]) -> tuple[list[str], int]:
        """Why a page whose boots give `each` in turn fails, and how often it was opened."""
        left = list(each)
        failures, _ = unless_slow_again(lambda: (left.pop(0), Record()))
        return failures, len(each) - len(left)

    def test_a_slow_boot_alone_passes(self) -> None:
        self.assertEqual(self.boots(self.SLOW, []), ([], 2))
        self.assertEqual(self.boots(*[self.SLOW] * (TRIES - 1), []), ([], TRIES))

    def test_a_page_slow_at_every_boot_fails(self) -> None:
        self.assertEqual(self.boots(*[self.SLOW] * (TRIES + 1)), (self.SLOW, TRIES))

    def test_any_other_failure_is_final(self) -> None:
        for failures in (["console error: a"], self.LATE):
            with self.subTest(failures=failures):
                self.assertEqual(self.boots(failures, []), (failures, 1))

    def test_a_page_that_passes_is_opened_once(self) -> None:
        self.assertEqual(self.boots([], []), ([], 1))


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
