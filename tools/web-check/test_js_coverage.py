"""Tests of `js_coverage.py` (ticket 3598): V8's ranges to line hits, and lcov.

Run from the repository's root:

    python -m unittest discover -s tools/web-check -p "test_*.py"
"""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from js_coverage import code_lines, line_hits, lines, main, merge_into, of_node, read_lcov, spans, utf16_length, write_lcov

BRANCH = """\
function pick(x) {
  if (x) {
    taken();
  } else {
    skipped();
  }
}
pick(true);
"""

# Ten two-byte characters and ten astral ones (two UTF-16 units, four
# UTF-8 bytes each) before the functions: offsets counted in code points
# would be 10 short, in UTF-8 bytes 30 long.
WIDE = 'var s = "' + "é" * 10 + "\U0001d11e" * 10 + '";\n' + """\
function hit() {
  return 1;
}
function miss() {
  return 2;
}
hit();
"""


def at(source: str, text: str, end: bool = False) -> int:
    """The UTF-16 offset of `text` in `source` (just past it with `end`)."""
    index = source.index(text) + (len(text) if end else 0)
    return utf16_length(source[:index])


def span(source: str, first: str, last: str, count: int) -> dict:
    """A V8 range from `first` to just past `last`, run `count` times."""
    return {"startOffset": at(source, first), "endOffset": at(source, last, end=True), "count": count}


def script(source: str, *functions: list[dict]) -> list[dict]:
    """V8's functions of a script: the whole script once, then `functions`."""
    whole = {"startOffset": 0, "endOffset": utf16_length(source), "count": 1}
    return [{"ranges": [whole]}] + [{"ranges": ranges} for ranges in functions]


class LineHits(unittest.TestCase):
    def test_a_branch_taken_and_one_not(self) -> None:
        functions = script(
            BRANCH,
            [
                span(BRANCH, "function pick", "}\n}", 1),
                span(BRANCH, "{\n    skipped", "skipped();\n  }", 0),
            ],
        )
        # Line 4 is `} else {`: its `}` ran. Lines 6 and 7 are `}` alone.
        self.assertEqual(line_hits(BRANCH, functions), {1: 1, 2: 1, 3: 1, 4: 1, 5: 0, 8: 1})

    def test_the_innermost_range_wins_whatever_the_order_given(self) -> None:
        outer = span(BRANCH, "function pick", "}\n}", 1)
        inner = span(BRANCH, "{\n    skipped", "skipped();\n  }", 0)
        given = script(BRANCH, [inner], [outer])
        self.assertEqual(line_hits(BRANCH, given)[5], 0)

    def test_offsets_count_utf16_units_not_bytes(self) -> None:
        self.assertEqual(utf16_length("é\U0001d11e"), 3)
        self.assertEqual(len("é\U0001d11e".encode("utf-8")), 6)
        functions = script(
            WIDE,
            [span(WIDE, "function hit", "return 1;\n}", 1)],
            [span(WIDE, "function miss", "return 2;\n}", 0)],
        )
        self.assertEqual(at(WIDE, "function hit"), len('var s = "";\n') + 30)
        self.assertEqual(line_hits(WIDE, functions), {1: 1, 2: 1, 3: 1, 5: 0, 6: 0, 8: 1})

    def test_a_function_never_run_is_zero(self) -> None:
        source = "function never() {\n  return 0;\n}\n"
        functions = script(source, [span(source, "function never", "}", 0)])
        self.assertEqual(line_hits(source, functions), {1: 0, 2: 0})

    def test_crlf_and_cr_end_lines(self) -> None:
        source = "a();\r\nb();\rc();\n\nd();"
        self.assertEqual([text for text, _ in lines(source)], ["a();", "b();", "c();", "", "d();"])
        self.assertEqual([offset for _, offset in lines(source)], [0, 6, 11, 16, 17])
        functions = script(source, [span(source, "c();", "c();", 0)])
        self.assertEqual(line_hits(source, functions), {1: 1, 2: 1, 3: 0, 5: 1})


class Spans(unittest.TestCase):
    def test_a_record_spans_its_own_text_only(self) -> None:
        self.assertTrue(spans(WIDE, script(WIDE)))
        self.assertFalse(spans(WIDE + "x();\n", script(WIDE)))
        self.assertFalse(spans(WIDE, script(WIDE + "x();\n")))
        self.assertFalse(spans(WIDE, []))


class CodeLines(unittest.TestCase):
    def test_comments_blanks_and_punctuation_are_not_code(self) -> None:
        source = "\n".join(
            [
                "// a comment",
                "/* a block",
                "   still the block */",
                "x(); // after code",
                "",
                "})();",
                "/* one line */ y();",
                "z(); /* opens",
                "closes */",
                "  ",
            ]
        )
        self.assertEqual(
            code_lines(source),
            [False, False, False, True, False, False, True, True, False, False],
        )


class Lcov(unittest.TestCase):
    def test_write_then_read(self) -> None:
        coverage = {"crates/cli/web/net.js": {1: 1, 2: 0, 10: 3}}
        text = write_lcov(coverage)
        self.assertEqual(
            text,
            "TN:\nSF:crates/cli/web/net.js\nDA:1,1\nDA:2,0\nDA:10,3\nLF:3\nLH:2\nend_of_record\n",
        )
        self.assertEqual(read_lcov(text), coverage)

    def test_runs_merge_by_line(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "out" / "js.lcov"
            merge_into(file, {"a.js": {1: 1, 2: 0}})
            merge_into(file, {"a.js": {2: 2, 3: 0}, "b.js": {1: 0}})
            self.assertEqual(
                read_lcov(file.read_text(encoding="utf-8")),
                {"a.js": {1: 1, 2: 2, 3: 0}, "b.js": {1: 0}},
            )


    def test_a_write_stopped_halfway_keeps_the_last_whole_file(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "js.lcov"
            merge_into(file, {"a.js": {1: 1}})
            before = file.read_text(encoding="utf-8")
            with mock.patch("js_coverage.os.replace", side_effect=OSError("stopped")):
                with self.assertRaises(OSError):
                    merge_into(file, {"a.js": {2: 1}, "b.js": {1: 1}})
            self.assertEqual(file.read_text(encoding="utf-8"), before)


class Node(unittest.TestCase):
    def record(self, folder: Path, name: str, scripts: list[tuple[str, list[dict]]]) -> None:
        result = [{"scriptId": "1", "url": url, "functions": functions} for url, functions in scripts]
        (folder / name).write_text(json.dumps({"result": result}), encoding="utf-8")

    def test_the_shells_scripts_are_summed_and_others_left_out(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary) / "a root"
            shell = root / "crates" / "cli" / "web"
            shell.mkdir(parents=True)
            (shell / "sound.js").write_text("a();\nb();\n", encoding="utf-8", newline="\n")
            ran = [{"ranges": [{"startOffset": 0, "endOffset": 10, "count": 1}]}]
            half = [{"ranges": [{"startOffset": 0, "endOffset": 10, "count": 1}, {"startOffset": 5, "endOffset": 10, "count": 0}]}]
            other_text = [{"ranges": [{"startOffset": 0, "endOffset": 7, "count": 1}]}]
            sound = "file:///C:/a%20root/crates/cli/web/sound.js"
            folder = Path(temporary) / "node"
            folder.mkdir()
            self.record(folder, "coverage-1.json", [(sound, ran), (sound, half), (sound, other_text)])
            self.record(folder, "coverage-2.json", [("file:///C:/elsewhere/sound.js", ran), ("node:fs", ran)])
            self.assertEqual(of_node(folder, root), {"crates/cli/web/sound.js": {1: 2, 2: 1}})

    def test_a_run_that_touched_no_script_fails(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            lcov = Path(folder) / "js.lcov"
            self.assertEqual(main(["node", folder, str(lcov)]), 1)
            self.assertFalse(lcov.exists())
            self.assertEqual(main([]), 2)


if __name__ == "__main__":
    unittest.main()
