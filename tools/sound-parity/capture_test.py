#!/usr/bin/env python3
"""`capture.py`'s choice to record a play again (tickets 2047 and 2048), run in CI's jobs."""

from __future__ import annotations

import array
import contextlib
import dataclasses
import io
import json
import os
import re
import shutil
import sys
import tempfile
import threading
import unittest
from itertools import permutations
from pathlib import Path
from random import Random
from types import SimpleNamespace
from unittest import mock

import capture
from capture import (
    PREFIX,
    RATE,
    DeviceRecorder,
    LoopbackRecorder,
    LostFrames,
    Mac,
    Native,
    GAP,
    Patience,
    RunnerLosesFrames,
    heard_after,
    heard_ms,
    mac_usage,
    markers_said,
    output_path,
    pulse_latency_row,
    read_probe,
    recorder_losses,
    write_mac_device_loss,
    replayed,
    dropped,
    output_owns,
    skipped,
    sound_facts,
    stalls_said,
    whole,
    write_backends,
)
import loopback_test
from loopback_test import compare


def plays(*outcomes: object):
    """A play that answers each outcome in turn, raising those that are errors."""
    left = list(outcomes)
    played = []

    def play() -> object:
        played.append(None)
        outcome = left.pop(0)
        if isinstance(outcome, BaseException):
            raise outcome
        return outcome

    return play, played


class Clock:
    """A clock the plays and pauses move, and nothing else."""

    def __init__(self) -> None:
        self.now = 0.0
        self.slept: list[float] = []

    def __call__(self) -> float:
        return self.now

    def sleep(self, seconds: float) -> None:
        self.slept.append(seconds)
        self.now += seconds

    def patience(self, tries: int = capture.MAC_TRIES, window: float = capture.MAC_WINDOW_S) -> Patience:
        """macOS's limits on this clock, on no ledger: one process's alone."""
        return Patience(tries, window, capture.MAC_PAUSE_S, capture.MAC_BURSTS, capture.MAC_LOSSY, clock=self, sleep=self.sleep)

    def plays(self, seconds: float, *outcomes: object):
        """`plays`, each recording taking `seconds` of this clock."""
        play, played = plays(*outcomes)

        def timed() -> object:
            self.now += seconds
            return play()

        return timed, played


# A macOS recording's length in the burst that failed run 16 of calibration run
# 49724715213: its last play's six tries began 7 s apart (ticket 4045).
BURST_RECORDING_S = 7.0
# That burst, at the least: 12 of the last 14 recordings lost frames, and the burst
# hadn't ended when the job failed.
BURST_S = 97.0


class Whole(unittest.TestCase):
    def test_a_whole_recording_is_played_once(self):
        play, played = plays("lines")
        self.assertEqual(whole(play), "lines")
        self.assertEqual(len(played), 1)

    def test_a_recording_that_lost_frames_is_made_again_and_only_the_whole_one_answers(self):
        play, played = plays(LostFrames("lost"), "lines")
        with contextlib.redirect_stderr(io.StringIO()) as said:
            self.assertEqual(whole(play), "lines")
        self.assertEqual(len(played), 2)
        self.assertIn("::warning::lost: recording it again", said.getvalue())

    def test_each_recording_losing_frames_fails_the_step(self):
        play, played = plays(LostFrames("lost"), LostFrames("lost"), LostFrames("lost"))
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as failed:
            whole(play, tries=3)
        self.assertEqual(len(played), 3)
        self.assertIn("in each of 3 recordings", str(failed.exception))

    def test_any_other_failure_isnt_played_again(self):
        play, played = plays(SystemExit("no frames"), "lines")
        with self.assertRaises(SystemExit):
            whole(play)
        self.assertEqual(len(played), 1)


class Burst(unittest.TestCase):
    """macOS's runner stops in bursts longer than six tries, which are waited out
    (ticket 4045)."""

    def test_a_burst_of_lossy_plays_longer_than_the_tries_is_outlasted(self):
        clock = Clock()
        left = []

        def play() -> str:
            began = clock.now
            clock.now += BURST_RECORDING_S
            left.append(None)
            if began < BURST_S:
                raise LostFrames("the machine stopped 8 ms at frame 173568")
            return "lines"

        with contextlib.redirect_stderr(io.StringIO()) as said:
            self.assertEqual(whole(play, clock.patience()), "lines")
        quick = capture.MAC_TRIES * BURST_RECORDING_S
        self.assertGreater(BURST_S, quick, "the burst is longer than the quick tries")
        self.assertEqual(clock.slept, [capture.MAC_PAUSE_S] * (len(left) - capture.MAC_TRIES))
        self.assertIn(f"recording it again in {capture.MAC_PAUSE_S:.0f} s", said.getvalue())

    def test_the_window_outlasts_three_times_the_longest_burst_seen(self):
        self.assertGreaterEqual(capture.MAC_WINDOW_S, 3 * BURST_S)

    def test_a_burst_past_the_window_fails_in_bounded_time_saying_how_long(self):
        clock = Clock()
        play, played = clock.plays(BURST_RECORDING_S, *[LostFrames("lost")] * 100)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(RunnerLosesFrames) as failed:
            whole(play, clock.patience())
        self.assertLessEqual(clock.now, capture.MAC_WINDOW_S + BURST_RECORDING_S)
        self.assertIn(f"in each of {len(played)} recordings over {clock.now:.0f} s", str(failed.exception))
        self.assertIn("this runner keeps losing frames", str(failed.exception))

    def test_a_runner_is_given_up_in_the_annotation_flaky_rerun_reads(self):
        """`cargo xtask flaky rerun` re-runs a job that gave its runner up (ticket 4234):
        one GitHub annotation, on one line, whose message starts with its title, as
        the log keeps the message alone (`##[error]runner given up: …`)."""
        clock = Clock()
        play, _ = clock.plays(BURST_RECORDING_S, *[LostFrames("lost")] * 100)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(RunnerLosesFrames) as failed:
            whole(play, clock.patience())
        said = str(failed.exception)
        self.assertTrue(said.startswith("::error title=runner given up::runner given up: this runner keeps losing frames: "), said)
        self.assertNotIn("\n", said)
        self.assertEqual(capture.give_up("why"), "::error title=runner given up::runner given up: why")

    def test_a_second_play_past_its_quick_tries_gives_the_runner_up_at_once(self):
        clock = Clock()
        patience = clock.patience()
        play, played = clock.plays(BURST_RECORDING_S, *[LostFrames("first")] * (capture.MAC_TRIES + 2), "lines")
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(whole(play, patience), "lines")
        play, played = clock.plays(BURST_RECORDING_S, *[LostFrames("second")] * 100)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(RunnerLosesFrames) as failed:
            whole(play, patience)
        self.assertEqual(len(played), capture.MAC_TRIES, "no window for it")
        self.assertIn("the job's second play to lose all 6 quick tries (the first: first)", str(failed.exception))

    def test_without_a_window_the_tries_are_all(self):
        clock = Clock()
        play, played = clock.plays(BURST_RECORDING_S, *[LostFrames("lost")] * 10)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as failed:
            whole(play, Patience(3, clock=clock, sleep=clock.sleep))
        self.assertEqual((len(played), clock.slept), (3, []))
        self.assertTrue(str(failed.exception).endswith("in each of 3 recordings"))

    def test_a_macos_player_waits_bursts_out_on_a_patience_of_its_own(self):
        stage = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.assertEqual(Mac(Path("probe"), stage).patience, capture.mac_patience(stage))
        self.assertIsNot(Mac(Path("probe"), stage).patience, Mac(Path("probe"), stage).patience)


class EveryMacRecording(unittest.TestCase):
    """Every macOS recording, the loopback's or the device loss's, in any script, is
    refused unless a retry that waits bursts out makes it (ticket 4045), on the job's
    ledger (ticket 4228): calibration run 50133805957 failed in `loopback_test.py`,
    whose three tries 4045's first fix missed, and run 11 of 50227763334 in a
    `--perf-only` re-run whose patience started afresh."""

    class Started(Exception):
        """The recorder got past the check and started."""

    def started(self, *_args: object, **_kwargs: object) -> None:
        raise self.Started

    def record(self) -> None:
        DeviceRecorder(Path("mac-record"), Path("rec.pcm"))

    def device_loss(self) -> None:
        stage = Path(self.enterContext(tempfile.TemporaryDirectory()))
        capture.mac_device_loss(Mac(Path("probe"), stage))

    def test_a_recording_made_outside_a_retry_or_with_quick_tries_alone_is_refused(self):
        self.enterContext(mock.patch("capture.subprocess.Popen", self.started))
        self.enterContext(mock.patch("capture.subprocess.run", self.started))
        for make in (self.record, self.device_loss):
            with self.assertRaises(SystemExit) as refused:
                make()
            self.assertIn("waits a burst of the machine's stops out", str(refused.exception))
            with self.assertRaises(SystemExit) as refused:
                whole(make, capture.TRIES)
            self.assertIn("tickets 4045 and 4228", str(refused.exception))
            with self.assertRaises(SystemExit) as refused:
                whole(make, Patience(capture.MAC_TRIES, capture.MAC_WINDOW_S, capture.MAC_PAUSE_S))
            self.assertIn("on the job's ledger", str(refused.exception))

    def test_one_a_macos_patience_retries_starts(self):
        self.enterContext(mock.patch("capture.subprocess.Popen", self.started))
        self.enterContext(mock.patch("capture.subprocess.run", self.started))
        for make in (self.record, self.device_loss):
            with self.assertRaises(self.Started):
                whole(make, capture.mac_patience(Path(self.enterContext(tempfile.TemporaryDirectory()))))
            self.assertIsNone(capture.RETRYING.get(), "the retry's patience ends with it")


# What ticket 4228 read in the 59 healthy macOS jobs of calibration runs 50160650942,
# 50227763334 and 50456622300: at most this many recordings of a job lost frames (32,
# 37 and 52), and at most this many of its plays lost all their quick tries.
HEALTHY_LOSSY = 52
HEALTHY_BURSTS = 1
# Run 11 of 50227763334, the job that failed (154910343877): its loopback test lost
# nothing; its main step lost frames in 26 recordings, each made again once or twice;
# its first `--perf-only` re-run in 10 more before a play lost all six quick tries
# and 3 window tries (05:48), then 12 more, then a play that lost all six and 11
# window tries (05:53 to 05:57). Its second re-run then failed on a burst past the
# window, 53 minutes in.
RUN_11 = [("loopback", []), ("main", [1] * 26), ("perf", [1] * 10 + [9] + [1] * 12 + [17] + [1] * 40)]


class JobLedger(unittest.TestCase):
    """Every process of a macOS job that records the loopback shares one ledger under
    `--dir` (ticket 4228): a runner that keeps losing frames is given up in bounded
    time, whichever path it shows in, and never passed. The paths: `loopback_test.py`,
    `capture.py macos`'s plays and its device loss, and each `--perf-only` re-run, a
    process of its own."""

    LOST = "the recorder lost frames 1 times (the machine stopped 19 ms at frame 15872)"

    def setUp(self):
        self.fresh()
        real = capture.mac_patience

        def timed(job: Path) -> Patience:
            return dataclasses.replace(real(job), clock=self.clock, sleep=self.clock.sleep)

        self.enterContext(mock.patch("capture.mac_patience", timed))
        self.enterContext(mock.patch("loopback_test.mac_patience", timed))
        self.enterContext(contextlib.redirect_stderr(io.StringIO()))
        self.enterContext(contextlib.redirect_stdout(io.StringIO()))

    def fresh(self) -> None:
        """A new job: its folder, and a clock that its recordings and pauses move."""
        self.job = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.clock = Clock()
        self.recordings = 0

    def runner(self, lossy: int | None):
        """A runner on which each play loses frames in its first `lossy` recordings
        (every one if `None`), each recording taking a burst's recording."""
        made = [0]

        def record() -> None:
            self.clock.now += BURST_RECORDING_S
            self.recordings += 1
            made[0] += 1
            if lossy is None or made[0] <= lossy:
                raise LostFrames(self.LOST)

        return record

    def loopback(self, record) -> None:
        whole_one = LoopbackRoundTrip.QUIET + loopback_test.signal() + LoopbackRoundTrip.QUIET

        def played(*_: object) -> array.array:
            record()
            return whole_one

        with mock.patch("loopback_test.played", played):
            self.assertEqual(loopback_test.main(["loopback_test.py", "mac-record", str(self.job)]), 0)

    def main(self, record) -> None:
        with mock.patch.object(Mac, "play_once", lambda *_a, **_k: record() or ["played"]):
            Mac(Path("probe"), self.job).play("scenario x\n", Path("x.pcm"))

    def device_loss(self, record) -> None:
        def once(_player: object) -> dict:
            try:
                record()
            except LostFrames as lost:
                return {"heard_ms": 1.0, "lost": str(lost)}
            return {"heard_ms": 380.0}

        with mock.patch("capture.mac_device_loss", once):
            write_mac_device_loss(Mac(Path("probe"), self.job), self.job)

    def perf(self, record) -> None:
        """A `--perf-only` re-run's timing: a new process, so a new patience on the job's ledger."""
        with mock.patch.object(Mac, "play_once", lambda *_a, **_k: record() or ["played"]):
            Mac(Path("probe"), self.job).play("perf 0\n", Path("perf.pcm"))

    def paths(self):
        return {"loopback": self.loopback, "main": self.main, "device loss": self.device_loss, "perf": self.perf}

    def test_a_burst_longer_than_the_window_never_passes_and_ends_in_bounded_time_in_every_path(self):
        for name, path in self.paths().items():
            with self.subTest(path=name):
                self.fresh()
                with self.assertRaises(RunnerLosesFrames) as given_up:
                    path(self.runner(None))
                self.assertIn("this runner keeps losing frames", str(given_up.exception))
                self.assertLessEqual(self.clock.now, capture.MAC_WINDOW_S + BURST_RECORDING_S)

    def test_a_second_burst_in_any_later_path_or_process_gives_the_runner_up_at_once(self):
        outlasted = capture.MAC_TRIES + 3
        for (first, one), (then, other) in permutations(self.paths().items(), 2):
            with self.subTest(first=first, then=then):
                self.fresh()
                one(self.runner(outlasted))
                waited = self.clock.now
                with self.assertRaises(RunnerLosesFrames) as given_up:
                    other(self.runner(outlasted))
                self.assertEqual(self.clock.now - waited, capture.MAC_TRIES * BURST_RECORDING_S, "no window for the second")
                self.assertIn("the job's second play to lose all 6 quick tries", str(given_up.exception))

    def test_the_jobs_lossy_recordings_are_counted_across_its_paths_and_processes(self):
        paths = list(self.paths().values())
        with self.assertRaises(RunnerLosesFrames) as given_up:
            for play in range(capture.MAC_LOSSY):
                paths[play % len(paths)](self.runner(1))
        self.assertEqual(play + 1, capture.MAC_LOSSY)
        self.assertIn(f"{capture.MAC_LOSSY} of the job's recordings lost frames", str(given_up.exception))

    def test_the_healthiest_jobs_seen_are_never_given_up(self):
        self.assertGreaterEqual(capture.MAC_LOSSY, 2 * HEALTHY_LOSSY)
        self.assertGreaterEqual(capture.MAC_BURSTS, HEALTHY_BURSTS)
        paths = list(self.paths().values())
        paths[1](self.runner(int(BURST_S // BURST_RECORDING_S)))
        for play in range(HEALTHY_LOSSY):
            paths[play % len(paths)](self.runner(1))

    def test_run_11_is_given_up_at_its_second_burst_not_53_minutes_in(self):
        paths = self.paths()
        with self.assertRaises(RunnerLosesFrames) as given_up:
            for name, plays in RUN_11:
                for lossy in plays or [0]:
                    paths[name](self.runner(lossy))
        said = str(given_up.exception)
        self.assertIn("the job's second play to lose all 6 quick tries", said)
        ledger = json.loads((self.job / capture.MAC_LEDGER).read_text(encoding="utf-8"))
        self.assertEqual(ledger["lossy"], 26 + 10 + 9 + 12 + capture.MAC_TRIES)
        self.assertEqual(len(ledger["bursts"]), 2)

    def test_the_ledger_is_the_jobs_folder_outside_the_uploaded_ones_for_every_step(self):
        self.assertEqual(capture.mac_patience(self.job).ledger, self.job / capture.MAC_LEDGER)
        self.assertNotIn(capture.MAC_LEDGER, ("macos", "macos-in-house"))
        players = []
        args = SimpleNamespace(dir=self.job, recorder=Path("mac-record"), set_device=False, probe=Path("old"), new_probe=Path("new"), only=None, take_device=False)
        with mock.patch("capture.write_backends", lambda _args, old, new, _platforms: players.extend([old, new])):
            capture.macos(args)
        self.assertEqual({player.patience.ledger for player in players}, {self.job.resolve() / capture.MAC_LEDGER})


class NativeUnderrun(unittest.TestCase):
    """quad-snd prints its ALSA underruns on stdout; a scenario played through one is made again."""

    def player(self, *stdouts: str) -> tuple[Native, list[None]]:
        left = list(stdouts)
        ran = []

        def run(*_args: object, **_kwargs: object) -> SimpleNamespace:
            ran.append(None)
            return SimpleNamespace(returncode=0, stdout=left.pop(0), stderr=f"{PREFIX}{{\"event\":\"step\"}}\n")

        recorder = SimpleNamespace(flowing=lambda: None, stop=lambda: None, start=1.0)
        self.enterContext(mock.patch("capture.subprocess.run", run))
        self.enterContext(mock.patch("capture.Recorder", lambda *_: recorder))
        self.enterContext(mock.patch("capture.time.sleep", lambda _: None))
        stage = Path(self.enterContext(tempfile.TemporaryDirectory()))
        return Native(Path("probe"), stage, SimpleNamespace(env={})), ran

    UNDERRAN = "Underrun occured: -EPIPE, attempting recover\n"

    def test_a_scenario_quad_snd_underran_in_is_recorded_again_and_only_the_whole_one_answers(self):
        native, ran = self.player(self.UNDERRAN, "")
        perf: dict[str, float] = {}
        with contextlib.redirect_stderr(io.StringIO()) as said:
            lines = native.play("scenario wav_48k\n", Path("wav_48k.pcm"), perf)
        self.assertEqual(len(ran), 2)
        self.assertEqual(lines, ['{"event":"step"}'])
        self.assertEqual(perf, {"_start": 1.0})
        self.assertIn("::warning::quad-snd underran 1 times (Underrun occured: -EPIPE", said.getvalue())

    def test_three_scenarios_in_a_row_underrunning_fail_the_step(self):
        native, ran = self.player(self.UNDERRAN, self.UNDERRAN, self.UNDERRAN)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as failed:
            native.play("scenario wav_48k\n", Path("wav_48k.pcm"), {})
        self.assertEqual(len(ran), 3)
        self.assertIn("in each of 3 recordings", str(failed.exception))

    def test_a_scenario_the_in_house_output_ran_late_in_is_recorded_again(self):
        native, ran = self.player("", "")
        late = f'{PREFIX}{{"event":"output","xruns":2}}\n'
        stderrs = [late, f'{PREFIX}{{"event":"output","xruns":0}}\n']
        def run(*_args: object, **_kwargs: object) -> SimpleNamespace:
            ran.append(None)
            return SimpleNamespace(returncode=0, stdout="", stderr=stderrs.pop(0))
        with mock.patch("capture.subprocess.run", run), contextlib.redirect_stderr(io.StringIO()) as said:
            native.play("scenario ogg_48k\n", Path("ogg_48k.pcm"), {})
        self.assertEqual(len(ran), 2)
        self.assertIn("device ran late 2 times: recording it again", said.getvalue())

    def test_a_timing_counts_its_own_gaps_and_isnt_played_again(self):
        native, ran = self.player(self.UNDERRAN)
        with contextlib.redirect_stdout(io.StringIO()) as echoed:
            native.play("perf 0\n", Path("perf-a.pcm"), {})
        self.assertEqual(len(ran), 1)
        self.assertEqual(echoed.getvalue(), self.UNDERRAN)


class Stop(unittest.TestCase):
    def recorder(self, losses: list[str], silences=()) -> LoopbackRecorder:
        recorder = LoopbackRecorder.__new__(LoopbackRecorder)
        recorder.loopback = SimpleNamespace(losses=losses, longest_ms=12.0, stop=lambda: None, path=Path("loop.pcm"), silences=list(silences))
        return recorder

    def test_a_recording_with_a_loss_is_refused_and_says_where(self):
        with self.assertRaises(LostFrames) as refused:
            self.recorder(["441 frames after frame 9000"]).stop()
        self.assertIn("lost frames 1 times (441 frames after frame 9000", str(refused.exception))

    def test_a_recording_without_one_is_kept(self):
        self.recorder([]).stop()

    def test_flagged_packets_are_said_in_the_log_joined(self):
        with contextlib.redirect_stderr(io.StringIO()) as said:
            self.recorder([], ((0, 441), (441, 441), (9000, 441))).stop()
        self.assertIn("loop.pcm: the loopback flagged silent 882 frames at 0, 441 frames at 9000", said.getvalue())


class DeviceStop(unittest.TestCase):
    """macOS's recorder says each loss on stderr, and a recording with one is refused (ticket 3348)."""

    def stop(self, said: bytes, exit: int = 0) -> str:
        recorder = DeviceRecorder.__new__(DeviceRecorder)
        recorder.losses = []
        recorder.process = SimpleNamespace(stderr=io.BytesIO(said), terminate=lambda: None, wait=lambda _timeout: exit, returncode=exit)
        recorder.thread = threading.Thread(target=lambda: None)
        recorder.listener = threading.Thread(target=recorder.listen)
        with contextlib.redirect_stderr(io.StringIO()) as echoed:
            recorder.thread.start()
            recorder.listener.start()
            recorder.stop()
        return echoed.getvalue()

    def test_a_recording_with_a_jump_or_an_overload_is_refused_and_says_where(self):
        said = b'{"event":"lost","at":9000,"frames":441,"overload":false}\n{"event":"lost","at":12000,"frames":0,"overload":true}\n'
        with self.assertRaises(LostFrames) as refused:
            self.stop(said)
        self.assertIn("lost frames 2 times (441 frames at frame 9000; the device's I/O overloaded at frame 12000)", str(refused.exception))

    def test_a_stop_of_the_machine_is_a_loss_too(self):
        said = b'{"event":"lost","at":30000,"frames":0,"overload":false,"stopped_ms":0}\n{"event":"lost","at":61440,"frames":0,"overload":false,"stopped_ms":278}\n'
        with self.assertRaises(LostFrames) as refused:
            self.stop(said)
        self.assertIn("lost frames 2 times (0 frames at frame 30000; the machine stopped 278 ms at frame 61440)", str(refused.exception))

    def test_a_recorder_that_didnt_end_as_told_is_no_recording(self):
        for exit in (1, -11):
            with self.assertRaises(SystemExit) as refused:
                self.stop(b"", exit)
            self.assertIn(f"stopped with exit {exit}", str(refused.exception))

    def test_a_recording_without_one_is_kept_and_what_else_it_says_is_in_the_log(self):
        echoed = self.stop(b"something the system said\n")
        self.assertIn("mac-record: something the system said", echoed)


class LoopbackRoundTrip(unittest.TestCase):
    """The known signal must come back exactly through macOS's loopback (ticket 3348):
    each way a route can change it is caught."""

    WANT = array.array("h", [v for i in range(1, 101) for v in (i * 37, -i * 53)])
    QUIET = array.array("h", [0] * 2 * 5000)

    def got(self, middle: array.array) -> array.array:
        return self.QUIET + middle + self.QUIET

    def test_the_signal_whole_between_silences_passes(self):
        self.assertIsNone(compare(self.WANT, self.got(self.WANT)))

    def test_silence_is_said(self):
        self.assertIn("gave nothing back", compare(self.WANT, self.got(array.array("h"))))

    def test_a_level_a_swap_or_a_lost_frame_is_caught(self):
        half = array.array("h", [v // 2 for v in self.WANT])
        swapped = array.array("h", [v for i in range(0, len(self.WANT), 2) for v in (self.WANT[i + 1], self.WANT[i])])
        lost = self.WANT[:100] + self.WANT[102:]
        for changed in (half, swapped, lost):
            self.assertIn("isn't there whole", compare(self.WANT, self.got(changed)))

    def test_sound_around_the_signal_is_caught(self):
        noisy = array.array("h", [0] * 9999 + [3]) + self.WANT + self.QUIET
        self.assertIn("isn't zero", compare(self.WANT, noisy))

    def test_a_recording_cut_at_the_signals_end_is_caught(self):
        self.assertIn("its end isn't seen", compare(self.WANT, self.QUIET + self.WANT))

    def test_a_round_trip_that_lost_frames_is_recorded_again(self):
        """As every recording is (2047): the device's I/O overloads now and then on a runner."""
        whole_one = self.QUIET + loopback_test.signal() + self.QUIET
        play, played = plays(LostFrames("the device's I/O overloaded"), whole_one)
        job = self.enterContext(tempfile.TemporaryDirectory())
        with mock.patch("loopback_test.played", lambda *_: play()), contextlib.redirect_stderr(io.StringIO()), contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(loopback_test.main(["loopback_test.py", "mac-record", job]), 0)
        self.assertEqual(len(played), 2)

    def test_it_needs_the_jobs_folder_for_its_ledger(self):
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(loopback_test.main(["loopback_test.py", "mac-record"]), 2)


class Streams(unittest.TestCase):
    """What the in-house feeder said of its tracks becomes a timing's metrics (ticket 3320)."""

    LINES = [
        '{"event":"step","at":0,"wall":12.5,"cue":"","secs":0}',
        '{"event":"perf","metric":"cpu_ms","value":40.0}',
        '{"event":"output","rebuilds":0,"silent_callbacks":0,"dry_callbacks":0,"raised":true,"xruns":1,"took_most_ms":0.07}',
        '{"event":"streams","raised":true,"tracks":[{"track":"music_a.ogg","stalled":0,"lowest":2816},'
        '{"track":"music_b.ogg","stalled":512,"lowest":0},{"track":"short.wav","stalled":0,"lowest":null}]}',
    ]

    def test_the_stalls_are_summed_and_the_lowest_margin_kept(self):
        metrics, steps, tracks = read_probe(self.LINES)
        self.assertEqual(steps, [{"at": 0, "wall": 12.5}])
        self.assertEqual(
            metrics,
            {
                "cpu_ms": 40.0,
                "dry_callbacks": 0.0,
                "silent_callbacks": 0.0,
                "xruns": 1.0,
                "took_most_ms": 0.07,
                "stalled_frames": 512.0,
                "lowest_margin": 0.0,
            },
        )
        self.assertEqual([track["track"] for track in tracks], ["music_a.ogg", "music_b.ogg", "short.wav"])
        self.assertEqual(stalls_said(tracks), "the feeder fell behind: music_b.ogg stalled 512 frames")

    def test_a_backend_that_doesnt_count_says_nothing_of_streams(self):
        metrics, _, tracks = read_probe(self.LINES[:3])
        self.assertIsNone(tracks)
        self.assertNotIn("stalled_frames", metrics)
        self.assertEqual(stalls_said(tracks), "")
        metrics, _, tracks = read_probe(['{"event":"streams","raised":false,"tracks":[]}'])
        self.assertEqual(metrics, {"stalled_frames": 0.0}, "no margin to say, and no stall")
        self.assertEqual(stalls_said(tracks), "")

    def test_a_failed_run_is_an_error(self):
        with self.assertRaises(ValueError):
            read_probe(['{"event":"failed","text":"no scenario"}'])


class Threads(unittest.TestCase):
    """Each thread's cycles in a timing's window, by its name (ticket 3376)."""

    def test_each_thread_found_is_named_and_the_rest_is_unattributed(self):
        T = capture.Thread
        before = {
            1: T("", 10, 5_000_000),
            2: T("sound-feed", 20, 1_000_000),
            3: T("cpal_wasapi_out", 30, 0),
            4: T("", 40, 2_000_000),
            # Ends in the window, and its id is used again by a new thread.
            9: T("", 50, 7_000_000),
        }
        after = {
            1: T("", 10, 15_000_000),
            2: T("sound-feed", 20, 4_000_000),
            3: T("cpal_wasapi_out", 30, 8_000_000),
            4: T("", 40, 3_000_000),
            5: T("sound-out", 60, 500_000),
            9: T("", 70, 1_500_000),
        }
        split = capture.thread_split(before, after, total=30.0)
        self.assertEqual(
            split,
            {
                capture.MAIN_THREAD: 10.0,
                "sound-feed": 3.0,
                "cpal_wasapi_out": 8.0,
                "sound-out": 0.5,
                capture.UNNAMED_THREADS: 2.5,
                capture.UNATTRIBUTED: 6.0,
            },
        )
        self.assertEqual(capture.thread_split(before, after, total=20.0)[capture.UNATTRIBUTED], 0.0, "never below none")

    def test_the_table_names_each_thread_and_says_why_a_side_has_none(self):
        rows = [
            {"side": "old", "pair": 0, "metrics": {"cpu_ms": 10.0}, "threads": {"main": 4.0, "mixer": 6.0}},
            {"side": "new", "pair": 0, "metrics": {"cpu_ms": 30.0}, "threads": {"main": 4.0, "sound-feed": 20.0}},
            {"side": "new", "pair": 1, "metrics": {"cpu_ms": 34.0}, "threads": {"main": 6.0, "sound-feed": 24.0}},
            {"side": "web", "pair": 0, "metrics": {"cpu_ms": 9.0}, "threads": capture.NO_THREADS},
        ]
        self.assertEqual(
            capture.thread_table(rows),
            [
                "old: cpu_ms 10.0 over 1 runs",
                "  mixer: 6.0 (60%)",
                "  main: 4.0 (40%)",
                "new: cpu_ms 32.0 over 2 runs",
                "  sound-feed: 22.0 (69%)",
                "  main: 5.0 (16%)",
                f"web: no thread's cycles: {capture.NO_THREADS}",
            ],
        )

    @unittest.skipUnless(sys.platform == "win32", "Windows' threads alone are read")
    def test_this_process_threads_are_read_with_their_cycles(self):
        threads = capture.process_threads(os.getpid())
        self.assertTrue(threads, "no thread of this process found")
        self.assertTrue(all(thread.created > 0 for thread in threads.values()))
        self.assertGreater(sum(thread.cycles for thread in threads.values()), 0)
        self.assertEqual(capture.process_threads(0), {}, "the idle process's threads aren't this one's")


def ahead(cue: str, cpu_ms: float, length_ms: int, window_ms: float) -> dict[str, object]:
    """A probe's `decoded_ahead` event (ticket 3377)."""
    return {"event": "decoded_ahead", "cue": cue, "cpu_ms": cpu_ms, "length_ms": length_ms, "window_ms": window_ms}


class ChargedDecoding(unittest.TestCase):
    """quad-snd's `old-new` `cpu_ms` charged the music it decoded before the window
    (ticket 3377)."""

    def test_a_window_that_plays_part_of_a_track_is_charged_that_share_of_its_decode(self):
        row = {
            "side": "old",
            "pair": 0,
            "metrics": {"cpu_ms": 100.0, "peak_kib": 900.0},
            "threads": {"main": 60.0, capture.UNNAMED_THREADS: 40.0},
            # Half of each 6-second track, and a looped track of 2 seconds played
            # round once and a half: a stream decodes it again each time.
            "decoded_ahead": [
                ahead("music_a", 20.0, 6000, 3000.0),
                ahead("music_b", 16.0, 6000, 3000.0),
                ahead("short", 4.0, 2000, 3000.0),
            ],
        }
        charged = capture.charge_decoding(row)
        self.assertEqual(charged["charged"], {"music_a": 10.0, "music_b": 8.0, "short": 6.0})
        self.assertEqual(charged["metrics"], {"cpu_ms": 124.0, "peak_kib": 900.0})
        self.assertEqual(charged["window_cpu_ms"], 100.0)
        self.assertEqual(charged["threads"][capture.CHARGED], 24.0, "the log's shares sum to what is held")
        self.assertEqual(sum(charged["threads"].values()), charged["metrics"]["cpu_ms"])

    def test_a_backend_that_decodes_in_the_window_is_charged_nothing(self):
        row = {"side": "new", "pair": 0, "metrics": {"cpu_ms": 100.0}, "threads": capture.NO_THREADS}
        self.assertEqual(capture.charge_decoding(json.loads(json.dumps(row))), row)

    def test_the_tracks_decoded_ahead_are_read_from_the_probes_lines(self):
        lines = [
            '{"event":"playing"}',
            '{"event":"perf","metric":"cpu_ms","value":64.250}',
            '{"event":"played"}',
            json.dumps(ahead("music_a", 20.5, 6000, 3004.1)),
            json.dumps(ahead("music_b", 19.0, 6000, 3004.1)),
        ]
        self.assertEqual(
            capture.decoded_ahead(lines),
            [ahead("music_a", 20.5, 6000, 3004.1), ahead("music_b", 19.0, 6000, 3004.1)],
        )
        self.assertEqual(capture.decoded_ahead(lines[:3]), [])

    def test_old_new_charges_each_side_what_it_decoded_ahead_and_perf_nothing(self):
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))

        def one_perf(player: object, base: Path, side: str, pair: int, burn: int) -> dict[str, object]:
            row: dict[str, object] = {"side": side, "pair": pair, "metrics": {"cpu_ms": 50.0}, "threads": capture.NO_THREADS}
            if player.decodes_ahead:
                row["decoded_ahead"] = [ahead("music_a", 12.0, 6000, 3000.0)]
            return row

        self.enterContext(mock.patch.object(capture, "one_perf", one_perf))
        self.enterContext(contextlib.redirect_stderr(io.StringIO()))
        old, new = SimpleNamespace(decodes_ahead=True), SimpleNamespace(decodes_ahead=False)
        capture.write_old_new(old, new, folder)
        rows = [json.loads(line) for line in (folder / "old-new.jsonl").read_text(encoding="utf-8").splitlines()]
        self.assertEqual(len(rows), 2 * capture.PAIRS)
        self.assertEqual({row["metrics"]["cpu_ms"] for row in rows if row["side"] == "old"}, {56.0})
        self.assertEqual({row["metrics"]["cpu_ms"] for row in rows if row["side"] == "new"}, {50.0})
        capture.write_perf(old, folder)
        rows = [json.loads(line) for line in (folder / "perf.jsonl").read_text(encoding="utf-8").splitlines()]
        self.assertEqual({row["metrics"]["cpu_ms"] for row in rows}, {50.0}, "a backend's own pairs are equal work")


class PulseLatency(unittest.TestCase):
    """What the `pulse-latency` cell reads of a play (ticket 3350)."""

    def recording(self, quiet: int, loud: int) -> Path:
        """`quiet` silent frames, then `loud` frames sounding on the right alone."""
        frames = array.array("h", [0, 0] * quiet + [0, 9000] * loud)
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        pcm = Path(folder.name) / "play.pcm"
        # A stray byte at the end, as a recorder stopped mid-sample leaves.
        pcm.write_bytes(frames.tobytes() + b"\x01")
        return pcm

    def test_a_recording_is_heard_for_its_sounding_frames(self):
        pcm = self.recording(RATE, RATE // 2)
        self.assertAlmostEqual(heard_ms(pcm), 500.0)
        self.assertEqual(heard_ms(self.recording(RATE, 0)), 0.0, "silence, and a stray byte, is never heard")

    def test_a_row_keeps_what_the_output_said_and_a_failure(self):
        said = '{"event":"output","rebuilds":2,"stalls":3,"silent_because":"the sound device stopped asking for sound: 3 streams"}'
        lines = ['{"event":"step","wall":1.0}', said, '{"event":"failed","text":"exit 1"}']
        row = pulse_latency_row(20, self.recording(10, RATE // 10), lines)
        self.assertEqual(row["latency_ms"], 20)
        self.assertAlmostEqual(row["heard_ms"], 100.0)
        self.assertEqual(row["output"]["silent_because"], "the sound device stopped asking for sound: 3 streams")
        self.assertEqual(row["failed"]["text"], "exit 1")
        self.assertNotIn("output", pulse_latency_row(30, self.recording(10, 0), []), "nothing said is nothing kept")


class MacPlayer(unittest.TestCase):
    """What the `Mac` player reads of the probe from outside it (ticket 3360): its CPU
    between its `playing` and `played` lines, and its peak memory at `played`."""

    LINES = [
        f'{PREFIX}{{"event":"ready"}}\n',
        "something the system said\n",
        f'{PREFIX}{{"event":"playing"}}\n',
        f'{PREFIX}{{"event":"played"}}\n',
    ]

    def player(
        self,
        recordings: list[object],
        usages: list[tuple[float, float]],
        said: list[list[str]] | None = None,
        copies: list[list[tuple[int, int]]] | None = None,
        empty: list[list[tuple[int, int]]] | None = None,
        cut: list[list[tuple[int, int]]] | None = None,
    ) -> tuple[Mac, list[None]]:
        """A `Mac` whose recordings stop as `recordings` say, in turn, whose probe's
        usage reads `usages` in turn, whose probe says `said`'s lines in turn, and whose
        recordings hold `copies`' cycles played late, `empty`'s whole cycles of nothing
        and `cut`'s nothing from a cycle's edge, in turn."""
        started = []
        saying = list(said or [])
        copied = list(copies or [])
        self.enterContext(mock.patch("capture.replayed", lambda _pcm: copied.pop(0) if copied else []))
        emptied = list(empty or [])
        self.enterContext(mock.patch("capture.dropped", lambda _pcm: emptied.pop(0) if emptied else []))
        cuts = list(cut or [])
        # The markers each timing's `skipped` was told the probe played (ticket 4227).
        self.markers: list[int] = []

        def cut_at(_pcm: Path, markers: int = capture.MARKERS) -> list[tuple[int, int]]:
            self.markers.append(markers)
            return cuts.pop(0) if cuts else []

        self.enterContext(mock.patch("capture.skipped", cut_at))

        class Recording:
            def __init__(self, outcome: object) -> None:
                self.outcome = outcome
                self.start = 2.0

            def flowing(self) -> None:
                pass

            def stop(self) -> None:
                if isinstance(self.outcome, BaseException):
                    raise self.outcome

        class Probe:
            def __init__(self, *_args: object, **_kwargs: object) -> None:
                started.append(None)
                self.stderr = iter(saying.pop(0) if saying else MacPlayer.LINES)
                self.returncode = 0

            def wait(self) -> int:
                return 0

            def kill(self) -> None:
                pass

        left = list(recordings)
        used = list(usages)
        self.enterContext(mock.patch("capture.subprocess.Popen", Probe))
        self.enterContext(mock.patch("capture.time.sleep", lambda _: None))
        self.enterContext(mock.patch.object(Mac, "recorder", lambda _self, _record: Recording(left.pop(0))))
        self.enterContext(mock.patch.object(Mac, "usage", lambda _self, _process: used.pop(0)))
        stage = Path(self.enterContext(tempfile.TemporaryDirectory()))
        return Mac(Path("probe"), stage, Path("mac-record")), started

    def test_cpu_is_what_ran_between_playing_and_played_and_memory_its_peak(self):
        mac, started = self.player([None], [(100.0, 9000.0), (340.5, 20480.0)])
        perf: dict[str, float] = {}
        lines = mac.play("perf 0\n", Path("perf-a.pcm"), perf)
        self.assertEqual(len(started), 1)
        self.assertEqual(lines, ['{"event":"ready"}', '{"event":"playing"}', '{"event":"played"}'])
        self.assertEqual({k: v for k, v in perf.items() if k != "_cpu"}, {"cpu_ms": 240.5, "peak_kib": 20480.0, "_start": 2.0})

    def test_a_recording_that_lost_frames_is_played_again_and_only_the_whole_one_counts(self):
        mac, started = self.player([LostFrames("the device's I/O overloaded"), None], [(1.0, 1.0), (9.0, 7.0), (100.0, 5.0), (130.0, 6.0)])
        perf: dict[str, float] = {}
        with contextlib.redirect_stderr(io.StringIO()):
            mac.play("perf 0\n", Path("perf-a.pcm"), perf)
        self.assertEqual(len(started), 2)
        self.assertEqual((perf["cpu_ms"], perf["peak_kib"]), (30.0, 6.0))

    def test_a_scenario_the_output_ran_late_in_is_recorded_again_and_a_timing_isnt(self):
        late = [*self.LINES, f'{PREFIX}{{"event":"output","xruns":1,"dry_callbacks":0}}\n']
        on_time = [*self.LINES, f'{PREFIX}{{"event":"output","xruns":0,"dry_callbacks":0}}\n']
        mac, started = self.player([None, None], [(0.0, 0.0)] * 4, [late, on_time])
        with contextlib.redirect_stderr(io.StringIO()) as warned:
            lines = mac.play("scenario ogg_48k\n", Path("ogg_48k.pcm"), {})
        self.assertEqual(len(started), 2)
        self.assertIn('"xruns":0', lines[-1])
        self.assertIn("the in-house output's device ran late 1 times: recording it again", warned.getvalue())
        mac, started = self.player([None], [(0.0, 0.0)] * 2, [late])
        mac.play("perf 0\n", Path("perf-a.pcm"), {})
        self.assertEqual(len(started), 1, "a timing counts its own gaps")

    def test_a_scenario_with_a_cycle_played_a_period_late_is_recorded_again(self):
        mac, started = self.player([None, None], [(0.0, 0.0)] * 4, copies=[[(150528, 512)], []])
        with contextlib.redirect_stderr(io.StringIO()) as warned:
            mac.play("scenario mute\n", Path("mute.pcm"), {})
        self.assertEqual(len(started), 2)
        self.assertIn("played a cycle again a period late (512 frames at frame 150528): recording it again", warned.getvalue())
        mac, started = self.player([None, None], [(0.0, 0.0)] * 4, copies=[[(9000, 512)], []])
        with contextlib.redirect_stderr(io.StringIO()):
            mac.play("perf 0\n", Path("perf-a.pcm"), {})
        self.assertEqual(len(started), 2, "a timing's copy isn't the backend's either")
        mac, started = self.player([None], [(0.0, 0.0)] * 2, copies=[[(9000, 512)]])
        mac.play("decoders 0\n", Path("decoders.pcm"))
        self.assertEqual(len(started), 1, "a recording no one judges isn't looked at")

    def test_whole_cycles_of_nothing_are_recorded_again_unless_the_output_said_it_ran_dry(self):
        mac, started = self.player([None, None], [(0.0, 0.0)] * 4, empty=[[(182272, 1536)], []])
        with contextlib.redirect_stderr(io.StringIO()) as warned:
            mac.play("scenario crossfade\n", Path("crossfade.pcm"), {})
        self.assertEqual(len(started), 2)
        self.assertIn("played nothing for whole cycles (1536 frames at frame 182272): recording it again", warned.getvalue())
        dry = [*self.LINES, f'{PREFIX}{{"event":"output","xruns":0,"dry_callbacks":3}}\n']
        mac, started = self.player([None], [(0.0, 0.0)] * 2, [dry], empty=[[(9000, 1024)]])
        mac.play("perf 0\n", Path("perf-a.pcm"), {})
        self.assertEqual(len(started), 1, "a gap the output says it left is its own, and counted")
        stalled = [*self.LINES, f'{PREFIX}{{"event":"streams","tracks":[{{"track":"music_a.ogg","stalled":512,"lowest":0}}]}}\n']
        mac, started = self.player([None], [(0.0, 0.0)] * 2, [stalled], empty=[[(9000, 1024)]])
        mac.play("perf 0\n", Path("perf-a.pcm"), {})
        self.assertEqual(len(started), 1, "a stream that stalled left it: the feeder's, and counted")

    # The output's line on the runner: 512 frames a callback, 11.61 ms at 44,100 Hz.
    ON_TIME = {"event": "output", "xruns": 1, "dry_callbacks": 0, "silent_callbacks": 0, "callbacks": 286, "frames": 146432, "took_most_ms": 0.07}

    def said(self, **output: object) -> list[str]:
        return [*self.LINES, f"{PREFIX}{json.dumps(self.ON_TIME | output)}\n"]

    def test_a_timings_nothing_from_a_cycles_edge_is_recorded_again(self):
        """Run 47208743491's shape (ticket 3363): 228 frames of zeros from a cycle's
        start, the rest of that cycle sound, then 740 from the next. The output's device
        ran late, its callbacks a hundredth of their period: the system's, and nothing
        the recorder saw."""
        steps = [f'{PREFIX}{{"event":"step","at":{n * 557.3},"wall":{n}.5}}\n' for n in range(6)]
        said = [*steps, *self.said()]
        mac, started = self.player([None, None], [(0.0, 0.0)] * 4, [said, said], cut=[[(128796, 228), (129308, 740)], []])
        with contextlib.redirect_stderr(io.StringIO()) as warned:
            mac.play("perf 0\n", Path("perf-new.pcm"), {})
        self.assertEqual(len(started), 2)
        self.assertEqual(self.markers, [6, 6], "the markers the probe said, each try")
        self.assertIn("played nothing from a cycle's edge (228 frames at frame 128796, 740 frames at frame 129308): recording it again", warned.getvalue())
        mac, started = self.player([None], [(0.0, 0.0)] * 2, [self.said(xruns=0)], cut=[[(9000, 300)]])
        mac.play("scenario loop\n", Path("loop.pcm"), {})
        self.assertEqual(len(started), 1, "a scenario's own silences start on cycles")

    def test_nothing_from_a_cycles_edge_the_output_says_it_left_is_counted(self):
        """No gap the backend says is its own is refused (ticket 3363): it reaches the
        cell, which names it."""
        owns = {
            "a dry buffer": self.said(dry_callbacks=2),
            "a callback silent for the lock": self.said(silent_callbacks=1),
            "a callback that ran its period": self.said(took_most_ms=11.7),
            "a stalled stream": [*self.LINES, f'{PREFIX}{{"event":"streams","tracks":[{{"track":"music_b.ogg","stalled":300,"lowest":0}}]}}\n'],
        }
        for why, lines in owns.items():
            mac, started = self.player([None], [(0.0, 0.0)] * 2, [lines], cut=[[(9000, 300)]])
            mac.play("perf 0\n", Path("perf-new.pcm"), {})
            self.assertEqual(len(started), 1, why)

    def test_its_usage_is_every_threads_ticks_in_milliseconds_and_the_lifetime_peak(self):
        """`proc_pid_rusage`'s times are the machine's ticks: `mach_timebase_info` makes
        them nanoseconds (125/3 on Apple silicon)."""

        class System:
            def proc_pid_rusage(self, pid, flavor, usage) -> int:
                self.asked = (pid.value, flavor.value)
                usage._obj.user_time = 24_000_000
                usage._obj.system_time = 6_000_000
                usage._obj.lifetime_max_phys_footprint = 8 * 1024 * 1024
                return 0

            def mach_timebase_info(self, timebase) -> int:
                timebase._obj.numerator = 125
                timebase._obj.denominator = 3
                return 0

        system = System()
        with mock.patch("capture.ctypes.CDLL", lambda *_args, **_kwargs: system):
            cpu_ms, peak_kib = mac_usage(4321)
        self.assertEqual(system.asked, (4321, 4), "RUSAGE_INFO_V4 of that process")
        self.assertAlmostEqual(cpu_ms, 1250.0)
        self.assertEqual(peak_kib, 8192.0)


class Backends(unittest.TestCase):
    """The loop `native`, `windows` and `macos` share (ticket 3360): quad-snd's platform
    with its decoders and mixer, then the in-house one with the two in turn."""

    def run_loop(self, only: str | None = None, perf_only: bool = False, new: bool = True, old: bool = True) -> list[tuple[str, ...]]:
        done: list[tuple[str, ...]] = []
        old_player, new_player = SimpleNamespace(name="old"), SimpleNamespace(name="new")
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        probe = folder / "probe"
        probe.write_bytes(b"1234")
        for name in ("write_run", "write_meta", "write_perf", "write_decoders", "write_mixer", "write_old_new"):
            def did(*args: object, name: str = name, reference: bool = False) -> None:
                said = [a.name if isinstance(a, SimpleNamespace) else Path(a).name if isinstance(a, Path) else str(a) for a in args[:2]]
                done.append((name, *said, "with the reference") if reference else (name, *said))
            self.enterContext(mock.patch.object(capture, name, did))
        args = SimpleNamespace(dir=folder, only=only, perf_only=perf_only, probe=probe, new_probe=probe, revision="abc", build_seconds=1.0)
        (folder / "macos" / "run-0").mkdir(parents=True)
        (folder / "macos" / "kept.txt").write_text("kept", encoding="utf-8")
        write_backends(args, old_player if old else None, new_player if new else None, ("macos", "macos-in-house"))
        self.kept = (folder / "macos" / "kept.txt").exists()
        return done

    def test_both_backends_each_record_twice_then_their_own_timings(self):
        done = self.run_loop()
        self.assertEqual(
            done,
            [
                ("write_run", "old", "run-0"), ("write_meta", "run-0", "abc"),
                ("write_run", "old", "run-1"), ("write_meta", "run-1", "abc"),
                ("write_perf", "old", "macos"), ("write_decoders", "old", "macos"), ("write_mixer", "old", "macos"),
                ("write_run", "new", "run-0"), ("write_meta", "run-0", "abc"),
                ("write_run", "new", "run-1"), ("write_meta", "run-1", "abc"),
                ("write_perf", "new", "macos-in-house", "with the reference"), ("write_old_new", "old", "new"),
            ],
        )
        self.assertFalse(self.kept, "a platform recorded anew starts from an empty folder")

    def test_only_one_platforms_timings_are_measured_again_and_its_recordings_kept(self):
        done = self.run_loop(only="macos", perf_only=True)
        self.assertEqual(done, [("write_perf", "old", "macos"), ("write_decoders", "old", "macos"), ("write_mixer", "old", "macos")])
        self.assertTrue(self.kept)
        done = self.run_loop(only="macos-in-house", perf_only=True)
        self.assertEqual(done, [("write_perf", "new", "macos-in-house", "with the reference"), ("write_old_new", "old", "new")])

    def test_without_a_new_probe_only_quad_snd_is_recorded(self):
        done = self.run_loop(new=False)
        self.assertNotIn("macos-in-house", [step[2] for step in done])
        self.assertNotIn("write_old_new", [step[0] for step in done])

    def test_without_an_old_probe_the_in_house_backend_writes_its_own_decoders_and_mixer(self):
        done = self.run_loop(old=False)
        self.assertEqual(
            done,
            [
                ("write_run", "new", "run-0"), ("write_meta", "run-0", "abc"),
                ("write_run", "new", "run-1"), ("write_meta", "run-1", "abc"),
                ("write_perf", "new", "macos-in-house", "with the reference"),
                ("write_decoders", "new", "macos-in-house"), ("write_mixer", "new", "macos-in-house"),
            ],
        )
        self.assertTrue(self.kept, "quad-snd's folder isn't touched")


def written_steps(test: unittest.TestCase) -> list[tuple[str, str]]:
    """The steps `write_backends` and `browser` take, mocked: each says its name and the
    folder it wrote into, and writes the file it would there."""
    done: list[tuple[str, str]] = []
    files = {"write_perf": "perf.jsonl", "write_decoders": "decoders.jsonl", "write_mixer": "mixer.jsonl", "write_old_new": "old-new.jsonl"}
    for name in ("write_run", "write_meta", *files):
        def did(*args: object, name: str = name, **_kwargs: object) -> None:
            base = Path(args[-1] if name == "write_old_new" else args[0] if name == "write_meta" else args[1])
            done.append((name, base.name))
            if name in files:
                (base / files[name]).write_text("", encoding="utf-8")
        test.enterContext(mock.patch.object(capture, name, did))
    return done


class InHouseAlone(unittest.TestCase):
    """The in-house backend recorded with no old probe or page beside it (ticket 3994)."""

    def folder(self) -> Path:
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.object(capture, "sink", lambda: contextlib.nullcontext(SimpleNamespace(env={}))))
        return folder

    def args(self, folder: Path, **given: object) -> SimpleNamespace:
        fields = {"dir": folder, "only": None, "perf_only": False, "probe": None, "new_probe": None, "page": None, "new_page": None,
                  "revision": "abc", "build_seconds": 1.0, "take_device": False}
        return SimpleNamespace(**{**fields, **given})

    def test_a_native_run_with_the_in_house_probe_alone_writes_its_own_files(self):
        folder = self.folder()
        probe = folder / "sound_probe"
        probe.write_bytes(b"1234")
        done = written_steps(self)
        latency = self.enterContext(mock.patch.object(capture, "write_pulse_latency"))
        capture.native(self.args(folder, new_probe=probe))
        house = folder / "linux-in-house"
        self.assertEqual(sorted(path.name for path in house.iterdir()), ["decoders.jsonl", "mixer.jsonl", "perf.jsonl"])
        self.assertFalse((folder / "linux-native").exists(), "no old row")
        self.assertNotIn("write_old_new", [step for step, _ in done])
        self.assertEqual(latency.call_args.args[0].probe, probe.resolve(), "the pulse-latency cell is the in-house probe's still")

    def test_a_browser_run_with_the_in_house_page_alone_opens_a_browser_of_its_own(self):
        folder = self.folder()
        (folder / "corpus").mkdir()
        page = folder / "built"
        page.mkdir()
        (page / "probe.wasm").write_bytes(b"\0asm")
        opened: list[object] = []
        closed: list[Path] = []
        self.enterContext(mock.patch.object(capture.Browser, "open", lambda self, beside=None: opened.append(beside)))
        self.enterContext(mock.patch.object(capture.Browser, "close", lambda self: closed.append(self.stage.name)))
        done = written_steps(self)
        capture.browser(self.args(folder, new_page=page))
        house = folder / "browser-in-house"
        self.assertEqual(sorted(path.name for path in house.iterdir()), ["decoders.jsonl", "mixer.jsonl", "perf.jsonl"])
        self.assertEqual(opened, [None], "one browser, its own, opened beside nothing")
        self.assertEqual(closed, ["page-new"])
        self.assertFalse((folder / "page").exists(), "no old page staged")
        self.assertFalse((folder / "browser-chromium").exists())
        self.assertNotIn("write_old_new", [step for step, _ in done])


class Refused(unittest.TestCase):
    """A run with neither probe, or neither page, is refused before anything starts (ticket 3994)."""

    def refused(self, *argv: str) -> str:
        with mock.patch("sys.argv", ["capture.py", *argv]), contextlib.redirect_stderr(io.StringIO()) as said, self.assertRaises(SystemExit) as stopped:
            capture.main()
        self.assertEqual(stopped.exception.code, 2)
        return said.getvalue()

    def test_neither_probe_is_refused_with_a_message(self):
        for mode in ("native", "windows", "macos"):
            self.assertIn(f"{mode} records the old probe (--probe), the in-house one (--new-probe), or both", self.refused(mode, "--revision", "abc"))

    def test_neither_page_is_refused_with_a_message(self):
        self.assertIn("browser records the old page (--page), the in-house one (--new-page), or both", self.refused("browser"))

    def test_either_one_alone_is_taken(self):
        for mode, flag in (("native", "--probe"), ("native", "--new-probe"), ("browser", "--page"), ("browser", "--new-page")):
            ran = mock.Mock(return_value=0)
            with mock.patch("sys.argv", ["capture.py", mode, flag, "x"]), mock.patch.object(capture, mode, ran):
                self.assertEqual(capture.main(), 0)
            ran.assert_called_once()


class Reference(unittest.TestCase):
    """The reference workload's runs in an in-house row's timings (ticket 3942): one in
    each pair, between its two sides, which `own:cpu_ms` is a ratio to."""

    def test_each_pair_holds_a_reference_run_between_its_sides_and_the_slowed_runs_none(self):
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        played: list[str] = []

        def one_perf(player: object, base: Path, side: str, pair: int, burn: int) -> dict[str, object]:
            played.append(side)
            return {"side": side, "pair": pair, "metrics": {"cpu_ms": 70.0}}

        def one_reference(player: object, base: Path, pair: int) -> dict[str, object]:
            played.append("reference")
            return {"side": "reference", "pair": pair, "metrics": {"cpu_ms": 60.0}}

        self.enterContext(mock.patch.object(capture, "one_perf", one_perf))
        self.enterContext(mock.patch.object(capture, "one_reference", one_reference))
        capture.write_perf(SimpleNamespace(), folder, reference=True)
        rows = [json.loads(line) for line in (folder / "perf.jsonl").read_text(encoding="utf-8").splitlines()]
        timed = [row for row in rows if row["side"] != "burn"]
        for pair in range(capture.PAIRS):
            sides = [row["side"] for row in timed if row["pair"] == pair]
            self.assertEqual(sides, ["a", "reference", "b"] if pair % 2 == 0 else ["b", "reference", "a"], pair)
        self.assertEqual(played[: capture.WARMUP + 1], ["warmup"] * capture.WARMUP + ["reference"], "warmed up too")
        self.assertEqual({row["side"] for row in rows if row not in timed}, {"burn"})
        played.clear()
        capture.write_perf(SimpleNamespace(), folder)
        self.assertNotIn("reference", played, "quad-snd's row records none")

    def test_a_native_reference_row_holds_the_cpu_the_probe_said(self):
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        said = [
            '{"event":"ready"}',
            '{"event":"playing"}',
            '{"event":"perf","metric":"cpu_ms","value":64.250}',
            '{"event":"played"}',
            '{"event":"done"}',
        ]
        orders: list[str] = []

        def play(order: str, record: Path, perf: dict[str, float] | None = None) -> list[str]:
            orders.append(order)
            perf["_start"] = 1.0
            return said

        row = capture.one_reference(SimpleNamespace(play=play), folder, 3)
        self.assertEqual(orders, ["reference\n"])
        self.assertEqual(row, {"side": "reference", "pair": 3, "metrics": {"cpu_ms": 64.25}})

    def test_a_reference_run_that_failed_stops_the_step(self):
        failed = ['{"event":"failed","text":"the reference\'s mix hashed to 0, not 1"}']
        player = SimpleNamespace(play=lambda order, record, perf=None: failed)
        with self.assertRaises(SystemExit):
            capture.one_reference(player, Path("."), 0)


class Peak(unittest.TestCase):
    """The browser's peak memory is the largest of its readings while it plays (ticket
    3942), not the one at its end."""

    def test_a_rising_and_falling_reading_gives_its_top(self):
        readings = iter([100.0, 400.0, 900.0, 300.0, 200.0])
        last = threading.Event()

        def read() -> float:
            value = next(readings, None)
            if value is None:
                last.set()
                return 150.0
            return value

        sampler = capture.PeakSampler(read, every=0.001).start()
        self.assertTrue(last.wait(5), "every reading taken")
        self.assertEqual(sampler.stop(), 900.0)
        self.assertEqual(sampler.stop(), 900.0, "stopping again changes nothing")

    def test_the_reading_at_the_stop_counts(self):
        values = [100.0, 500.0]
        sampler = capture.PeakSampler(lambda: values.pop(0) if len(values) > 1 else values[0], every=60.0).start()
        self.assertEqual(sampler.stop(), 500.0)


class HeardAfter(unittest.TestCase):
    """When sound comes back after a device's loss or move, on a recording that ran
    before it (tickets 3032, 3360): after a gap, the first sound."""

    def frames(self, *runs: tuple[int, int]) -> bytes:
        return array.array("h", [v for frames, level in runs for _ in range(frames) for v in (level, level)]).tobytes()

    def heard(self, chunks: list[bytes], pending: bytes = b"") -> dict[str, object]:
        clock = iter(range(1000))
        report: dict[str, object] = {}
        with mock.patch("capture.time.sleep", lambda _: None), mock.patch("capture.time.monotonic", lambda: next(clock) / 100):
            heard_after(chunks, 0, bytearray(pending), 0.0, report)
        return report

    def test_the_first_sound_after_a_gap_is_when_it_was_heard(self):
        # What the device held plays out first, then the gap, then the sound.
        report = self.heard([self.frames((100, 900), (GAP, 0)), self.frames((RATE // 10 - GAP, 0), (50, 700))], pending=bytes([5, 0]))
        self.assertAlmostEqual(report["heard_ms"], (100 + RATE // 10) / RATE * 1000)
        self.assertIsNotNone(report["wall_ms"])

    def test_a_moment_too_short_to_be_a_gap_isnt_one(self):
        report = self.heard([self.frames((GAP - 1, 0), (10, 900), (GAP, 0), (5, 900))])
        self.assertAlmostEqual(report["heard_ms"], (GAP - 1 + 10 + GAP) / RATE * 1000)

    def test_never_heard_again_is_none(self):
        report = self.heard([self.frames((RATE, 0))])
        self.assertIsNone(report["heard_ms"])
        self.assertNotIn("wall_ms", report)


class Replayed(unittest.TestCase):
    """A cycle the system played from its ring a period late is found (ticket 3360)."""

    @staticmethod
    def noise(samples: int) -> list[int]:
        """Sound that never repeats itself exactly."""
        random = Random(3360)
        return [random.randint(-9000, 9000) for _ in range(samples)]

    def pcm(self, samples: list[int]) -> Path:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / "play.pcm"
        path.write_bytes(array.array("h", samples).tobytes())
        return path

    def test_a_block_sounded_again_a_period_later_is_found_whole(self):
        period = 1000
        sound = self.noise(2 * 3 * period)
        late = sound[:]
        late[2 * (period + 200) : 2 * (period + 330)] = sound[2 * 200 : 2 * 330]
        self.assertEqual(replayed(self.pcm(late), period), [(period + 200, 130)])
        self.assertEqual(replayed(self.pcm(sound), period), [], "sound that doesn't repeat at a period")

    def test_silence_and_a_copy_too_short_arent_counted(self):
        period = 1000
        quiet = [0] * (2 * 3 * period)
        self.assertEqual(replayed(self.pcm(quiet), period), [])
        short = self.noise(2 * 3 * period)
        short[2 * (period + 200) : 2 * (period + 200 + 40)] = short[2 * 200 : 2 * 240]
        self.assertEqual(replayed(self.pcm(short), period), [])


class Dropped(unittest.TestCase):
    """Whole cycles the system played nothing in, amid sound, are found (ticket 3360)."""

    def pcm(self, samples: list[int]) -> Path:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / "play.pcm"
        path.write_bytes(array.array("h", samples).tobytes())
        return path

    @staticmethod
    def sound(frames: int) -> list[int]:
        random = Random(512)
        return [random.choice((-1, 1)) * random.randint(200, 9000) for _ in range(2 * frames)]

    def test_two_cycles_of_zeros_amid_sound_are_found(self):
        played = self.sound(4000)
        played[2 * 1000 : 2 * 2024] = [0] * 2048
        self.assertEqual(dropped(self.pcm(played), 512), [(1000, 1024)])

    def test_silence_that_isnt_whole_cycles_or_amid_sound_isnt(self):
        played = self.sound(9000)
        played[2 * 1000 : 2 * 1700] = [0] * 1400
        played[2 * 6000 :] = [0] * 6000
        self.assertEqual(dropped(self.pcm(played), 512), [], "700 frames, and the end's silence")
        quiet = [0] * 2048 + self.sound(2000)
        self.assertEqual(dropped(self.pcm(quiet), 512), [], "a lead of silence isn't amid sound")
        long = self.sound(20000)
        long[2 * 1000 : 2 * (1000 + 17 * 512)] = [0] * (2 * 17 * 512)
        self.assertEqual(dropped(self.pcm(long), 512), [], "past 16 cycles it is a backend's silence")


class Skipped(unittest.TestCase):
    """A timing's nothing from a cycle's edge while everything plays, cycles whole or
    not, is found (ticket 3363): past its six markers and their silences (ticket
    4227), on the cycles counted from its first sound."""

    LEAD = 1000
    ONSET = LEAD
    # The markers' onsets after the first, in frames: 47 cycles apart (0.546 s), on
    # the cycles as the in-house mixer starts a sound, or `off` past them.
    APART = 47 * 512
    # Where everything plays, in cycles from the onset: past the last marker's onset
    # (235 cycles) and 0.6 s, as `everything_plays` counts.
    PLAYING = 300

    def timing(self, frames: int = 6 * 44100, off: int = 0) -> list[int]:
        """A lead of silence, six markers of 0.3 s with exact zeros between them, the
        later ones `off` frames past the cycles, then sound to the end."""
        random = Random(3363)
        samples = [0] * (2 * frames)
        last = self.ONSET + 5 * self.APART + off
        for frame in range(self.ONSET, frames):
            marker = min(5, (frame - self.ONSET) // self.APART)
            began = self.ONSET + marker * self.APART + (off if marker else 0)
            if frame >= last or began <= frame < began + capture.MARKER_FRAMES:
                samples[2 * frame] = random.choice((-1, 1)) * random.randint(200, 9000)
                samples[2 * frame + 1] = random.choice((-1, 1)) * random.randint(200, 9000)
        return samples

    def pcm(self, samples: list[int]) -> Path:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / "perf-new.pcm"
        path.write_bytes(array.array("h", samples).tobytes())
        return path

    def zero(self, samples: list[int], first: int, frames: int) -> None:
        samples[2 * (self.ONSET + first) : 2 * (self.ONSET + first + frames)] = [0] * (2 * frames)

    def test_run_47208743491s_gap_is_found_and_dropped_doesnt_see_it(self):
        played = self.timing()
        at = self.PLAYING * 512
        self.zero(played, at, 228)
        self.zero(played, at + 512, 740)
        expected = [(self.ONSET + at, 228), (self.ONSET + at + 512, 740)]
        self.assertEqual(skipped(self.pcm(played)), expected)
        self.assertEqual(dropped(self.pcm(played)), [], "not whole cycles: what reached the cell")

    def test_a_gap_that_ends_on_a_cycle_is_found(self):
        """quad-snd's, in run 48854251082: 1,496 frames from 40 into a cycle to the next but two."""
        played = self.timing()
        self.zero(played, (self.PLAYING + 22) * 512 + 40, 1496)
        self.assertEqual(skipped(self.pcm(played)), [(self.ONSET + (self.PLAYING + 22) * 512 + 40, 1496)])

    def test_zeros_off_the_cycles_outside_the_window_or_too_long_arent(self):
        played = self.timing()
        self.zero(played, (self.PLAYING + 30) * 512 + 100, 300)
        self.assertEqual(skipped(self.pcm(played)), [], "off the cycles at both edges")
        played = self.timing()
        self.zero(played, (self.PLAYING + 40) * 512, 17 * 512)
        self.assertEqual(skipped(self.pcm(played)), [], "past 16 cycles: a stop the recorder's watchdog says")
        played = self.timing()
        self.zero(played, (self.PLAYING + 40) * 512, 40)
        self.assertEqual(skipped(self.pcm(played)), [], "shorter than a gap could be")

    def test_the_markers_and_their_silences_are_not_gaps(self):
        # Each silence between two markers ends on a cycle, the next marker's onset,
        # and is exact zeros amid sound: before everything plays, so none counts.
        played = self.timing()
        self.assertEqual(skipped(self.pcm(played)), [])
        self.assertEqual(capture.last_marker(self.pcm(played)), self.ONSET + 5 * self.APART)
        played = self.timing()
        self.zero(played, 2 * self.APART + 1024, 228)
        self.assertEqual(skipped(self.pcm(played)), [], "a gap in a marker, before everything plays")

    def test_a_probe_that_plays_one_marker_has_its_window_from_that_one(self):
        # An older probe's timing: one marker, then everything; a gap early in what plays
        # is found when `skipped` counts the markers the probe said, not six.
        random = Random(4227)
        frames = 4 * 44100
        played = [0] * (2 * self.LEAD) + [random.choice((-1, 1)) * random.randint(200, 9000) for _ in range(2 * (frames - self.LEAD))]
        self.zero(played, 85 * 512, 228)
        self.assertEqual(skipped(self.pcm(played), markers=1), [(self.ONSET + 85 * 512, 228)])
        self.assertEqual(skipped(self.pcm(played)), [], "six counted in continuous sound: the window is later")
        lines = ['{"event":"step","at":0,"wall":1.0}', '{"event":"perf","metric":"cpu_ms","value":4.0}']
        self.assertEqual(capture.markers_played(lines), 1)
        self.assertEqual(capture.markers_played(lines * 6 + ["not json"]), 6)

    def test_the_cycles_count_from_the_first_sound_wherever_later_markers_start(self):
        # Later markers off the cycles, as a backend that starts a sound mid-cycle would
        # play them: the cycles still count from the recording's first sound.
        off = 100
        played = self.timing(off=off)
        self.assertEqual(capture.last_marker(self.pcm(played)), self.ONSET + 5 * self.APART + off)
        at = self.PLAYING * 512
        self.zero(played, at, 228)
        self.assertEqual(skipped(self.pcm(played)), [(self.ONSET + at, 228)])
        played = self.timing(off=off)
        self.zero(played, at + off, 228)
        self.assertEqual(skipped(self.pcm(played)), [], "on the last marker's cycles, not the first sound's")


class OutputOwns(unittest.TestCase):
    """What the in-house backend said makes a gap its own (ticket 3363)."""

    def test_each_thing_it_counts_is_named(self):
        output = {"event": "output", "dry_callbacks": 1, "silent_callbacks": 2, "callbacks": 10, "frames": 5120, "took_most_ms": 12.0, "xruns": 3}
        streams = {"event": "streams", "tracks": [{"track": "music_a.ogg", "stalled": 64, "lowest": 0}]}
        self.assertEqual(
            output_owns([json.dumps(output), json.dumps(streams)]),
            "its buffer ran dry 1 times; 2 callbacks were silent; a callback ran 12.00 ms of its 11.61 ms period; "
            "the feeder fell behind: music_a.ogg stalled 64 frames",
        )

    def test_an_overload_alone_and_quad_snds_silence_say_nothing(self):
        on_time = {"event": "output", "dry_callbacks": 0, "silent_callbacks": 0, "callbacks": 10, "frames": 5120, "took_most_ms": 0.07, "xruns": 3}
        self.assertEqual(output_owns([json.dumps(on_time), '{"event":"streams","tracks":[]}']), "")
        self.assertEqual(output_owns(['{"event":"played"}', "not a line of the probe's"]), "")


class MacDeviceLoss(unittest.TestCase):
    """A macOS device-loss recording the recorder lost frames from is made again, and
    never counts a time (ticket 3360)."""

    def test_the_recorders_losses_are_read_from_what_it_said(self):
        said = '{"event":"recording","rate":44100}\n{"event":"lost","at":9000,"frames":0,"overload":false,"stopped_ms":21}\nnoise\n'
        self.assertEqual(recorder_losses(said), ["0 frames, stopped 21 ms, at frame 9000"])
        self.assertEqual(recorder_losses('{"event":"recording"}\n'), [])

    def run_loss(self, reports: list[dict], clock: Clock | None = None) -> tuple[dict, int]:
        """`write_mac_device_loss` over `reports`, each recording taking a burst's
        recording on `clock`'s macOS patience (a new clock's if none)."""
        clock = clock or Clock()
        left = list(reports)
        played = []

        def once(_player: object) -> dict:
            played.append(None)
            clock.now += BURST_RECORDING_S
            return dict(left.pop(0))

        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        player = SimpleNamespace(patience=clock.patience())
        with mock.patch("capture.mac_device_loss", once), contextlib.redirect_stderr(io.StringIO()):
            write_mac_device_loss(player, folder)
        return json.loads((folder / "device-loss.json").read_text(encoding="utf-8")), len(played)

    def test_a_lossy_recording_is_made_again_and_the_whole_one_is_written(self):
        report, played = self.run_loss([{"heard_ms": 120.0, "lost": "0 frames, stopped 21 ms"}, {"heard_ms": 380.0}])
        self.assertEqual(played, 2)
        self.assertEqual(report, {"heard_ms": 380.0})

    def test_a_burst_past_the_window_gives_the_runner_up_and_writes_no_time(self):
        with self.assertRaises(RunnerLosesFrames) as failed:
            self.run_loss([{"heard_ms": 120.0, "lost": "x"}] * 100, Clock())
        self.assertIn("lost frames (x), in each of", str(failed.exception))

    def test_a_burst_longer_than_the_tries_is_outlasted(self):
        clock = Clock()
        burst = int(BURST_S // BURST_RECORDING_S)
        lossy = {"heard_ms": 120.0, "lost": "0 frames, stopped 80 ms"}
        report, played = self.run_loss([lossy] * burst + [{"heard_ms": 380.0}], clock)
        self.assertEqual(played, burst + 1)
        self.assertGreater(played, capture.MAC_TRIES)
        self.assertEqual(report, {"heard_ms": 380.0})


class DeviceMove(unittest.TestCase):
    """What `write_device_move` reads of a recording (ticket 3365)."""

    def test_any_sample_is_sound_and_zeros_or_nothing_are_not(self):
        self.assertTrue(capture.sounding(array.array("h", [0, 0, 3, 0]).tobytes()))
        self.assertFalse(capture.sounding(array.array("h", [0] * 64).tobytes()))
        self.assertFalse(capture.sounding(b""))
        self.assertFalse(capture.sounding(b"\x00"), "half a sample is none")

    def test_kept_is_sound_arriving_in_the_last_half_second_of_wall_time(self):
        end = capture.MOVE_RECORD_S
        self.assertTrue(capture.kept(end - 0.01))
        self.assertTrue(capture.kept(end - capture.MOVE_KEPT_S))
        self.assertFalse(capture.kept(0.2), "heard, then nothing arrived")
        self.assertFalse(capture.kept(None), "never heard")

    def test_two_moves_there_and_back_after_the_music_starts(self):
        self.assertEqual(len(capture.MOVES_AT), 2)
        self.assertLess(capture.MOVES_AT[0] + capture.MOVE_RECORD_S * 1000, capture.MOVES_AT[1])


class Watchdog(unittest.TestCase):
    """A stuck endpoint move says what it waited for and where every thread was, and
    fails (ticket 4009)."""

    def watched(self, bound: float) -> tuple[capture.Watchdog, Path, list[int], threading.Event]:
        out = Path(self.enterContext(tempfile.TemporaryDirectory())) / "out.txt"
        stream = self.enterContext(out.open("w+", encoding="utf-8"))
        codes: list[int] = []
        ended = threading.Event()

        def end(code: int) -> None:
            codes.append(code)
            ended.set()

        return capture.Watchdog(bound, out=stream, end=end), out, codes, ended

    def test_a_wait_that_never_ends_is_named_with_each_threads_stack_and_fails(self):
        watchdog, out, codes, ended = self.watched(0.2)
        released = threading.Event()

        def stuck_in_set_default() -> None:
            released.wait(30)

        stuck = threading.Thread(target=stuck_in_set_default, daemon=True)
        stuck.start()
        with watchdog:
            watchdog.at("move 0: the system to make B the default")
            self.assertTrue(ended.wait(10), "the watchdog never fired")
        released.set()
        said = out.read_text(encoding="utf-8")
        self.assertEqual(codes, [1])
        self.assertIn("::error::stuck for 0.2 s, waiting for move 0: the system to make B the default", said)
        self.assertIn("stuck_in_set_default", said, "the stuck thread's stack")
        self.assertIn("test_a_wait_that_never_ends", said, "the main thread's stack")

    def test_a_run_that_ends_in_time_is_left_alone(self):
        watchdog, out, codes, ended = self.watched(5)
        with watchdog:
            watchdog.at("the probe to end")
        self.assertFalse(ended.wait(0.1))
        self.assertEqual(codes, [])
        self.assertEqual(out.read_text(encoding="utf-8"), "")

    def test_a_notice_says_the_wait_for_a_runner_that_dies_with_its_log(self):
        watchdog, out, _, _ = self.watched(5)
        with watchdog:
            watchdog.at("move 1: the system to make A the default", notice=True)
        said = out.read_text(encoding="utf-8")
        self.assertTrue(said.startswith("::notice::"), said)
        self.assertIn("s in: move 1: the system to make A the default", said)

    def test_the_bound_is_well_past_the_moves_own_time(self):
        self.assertGreaterEqual(capture.MOVE_BOUND_S, 4 * (capture.MOVES_AT[1] / 1000 + capture.MOVE_RECORD_S))


class ScreamMode(unittest.TestCase):
    """Scream's two endpoints never share its network work item (ticket 4009): the
    driver reads its IVSHMEM option as it loads, so the option is set before its
    install, and the script fails if the install took it away."""

    def test_the_ivshmem_option_is_set_before_the_driver_loads_and_checked_after(self):
        script = (Path(capture.TOOL) / "install-endpoint.ps1").read_text(encoding="utf-8")
        lines = [line.strip() for line in script.splitlines() if not line.strip().startswith("#")]
        code = "\n".join(lines)
        option = code.index("Set-ItemProperty $options -Name UseIVSHMEM -Value 2 -Type DWord")
        install = code.index("Start-Process -FilePath $devcon")
        check = code.index("(Get-ItemProperty $options -ErrorAction SilentlyContinue).UseIVSHMEM -ne 2")
        self.assertLess(option, install, "the option is read as the driver loads, at its install")
        self.assertLess(install, check)
        self.assertIn("$options = 'HKLM:\\SYSTEM\\CurrentControlSet\\Services\\Scream\\Options'", code)


# A timed run's markers (ticket 4227): the recording's start on the wall clock, each
# marker's step on it, and how long after its step each was heard, in seconds. The
# waits fall over a period of 13.3 ms after a path of 9.4 ms, as on Linux.
MARKERS_START = 1000.0
MARKER_STEPS = [1000.5, 1001.03, 1001.61, 1002.14, 1002.72, 1003.25]
MARKER_HEARD = [0.0094, 0.0227, 0.0161, 0.0128, 0.0194, 0.0110]


def marked_recording(path: Path, steps: list[float], heard: list[float], length_s: float = 7.5, everything: float | None = None) -> Path:
    """A recording of the timed workload: silence, then each marker's 0.3 s of noise
    `heard` after its step, then everything playing from `everything` on the wall
    clock, by default half a second past the last marker's step, as the probe starts
    it."""
    frames = int(length_s * RATE)
    samples = array.array("h", [0] * frames * 2)
    noise = Random(4227)

    def sound(first: int, last: int) -> None:
        for frame in range(first, min(last, frames)):
            samples[frame * 2] = noise.randint(-16384, 16384) or 1000
            samples[frame * 2 + 1] = noise.randint(-16384, 16384) or 1000

    for step, after in zip(steps, heard):
        onset = round((step + after - MARKERS_START) * RATE)
        sound(onset, onset + capture.MARKER_FRAMES)
    if everything is None:
        everything = steps[-1] + heard[-1] + 0.5
    sound(round((everything - MARKERS_START) * RATE), frames)
    path.write_bytes(samples.tobytes())
    return path


class Markers(unittest.TestCase):
    """A timed run's latency is its markers' mean, each at its own moment of the
    output's period (ticket 4227)."""

    def facts(self, steps: list[float], heard: list[float]) -> tuple[dict[str, float], list[float]]:
        with tempfile.TemporaryDirectory() as folder:
            return sound_facts(marked_recording(Path(folder) / "perf.pcm", steps, heard), MARKERS_START, steps)

    def test_each_marker_is_found_past_the_one_before_and_the_run_reads_their_mean(self):
        facts, latencies = self.facts(MARKER_STEPS, MARKER_HEARD)
        self.assertEqual(len(latencies), 6)
        for latency, heard in zip(latencies, MARKER_HEARD):
            self.assertAlmostEqual(latency, heard * 1000, delta=0.05)
        self.assertAlmostEqual(facts["latency_ms"], sum(MARKER_HEARD) / 6 * 1000, delta=0.05)
        self.assertEqual(facts["underruns"], 0.0, "everything after the last marker plays")

    def test_a_marker_heard_a_period_later_than_the_last_is_still_its_own(self):
        # quad-snd natively: a wait of a whole block (93 ms) after one of none, the
        # markers the least apart the probe plays them (0.45 s).
        steps = [1000.5, 1000.95]
        facts, latencies = self.facts(steps, [0.030, 0.123])
        self.assertAlmostEqual(latencies[0], 30.0, delta=0.05)
        self.assertAlmostEqual(latencies[1], 123.0, delta=0.05)
        self.assertAlmostEqual(facts["latency_ms"], 76.5, delta=0.05)

    def test_an_unheard_marker_is_an_underrun_not_a_latency(self):
        # The third marker's noise never came: the fourth's onset would be read as
        # the third's, past the fourth's own step.
        with tempfile.TemporaryDirectory() as folder:
            pcm = Path(folder) / "perf.pcm"
            marked_recording(pcm, MARKER_STEPS[:2] + MARKER_STEPS[3:], MARKER_HEARD[:2] + MARKER_HEARD[3:])
            self.assertEqual(sound_facts(pcm, MARKERS_START, MARKER_STEPS), ({"underruns": 1.0}, []))
            # The last one missing: no sound left to find it, or only what plays half a
            # second after its step.
            marked_recording(pcm, MARKER_STEPS[:5], MARKER_HEARD[:5], everything=MARKERS_START + 60)
            self.assertEqual(sound_facts(pcm, MARKERS_START, MARKER_STEPS), ({"underruns": 1.0}, []))
            marked_recording(pcm, MARKER_STEPS[:5], MARKER_HEARD[:5], everything=MARKER_STEPS[5] + 0.52)
            self.assertEqual(sound_facts(pcm, MARKERS_START, MARKER_STEPS), ({"underruns": 1.0}, []))

    def test_a_marker_heard_a_little_before_its_step_is_its_own(self):
        # quad-snd natively plays a marker taken at its block's edge at once, and the
        # recording's start is a few milliseconds off the wall clock: calibration run
        # 50445414520 read Linux's markers down to about -5 ms.
        facts, latencies = self.facts(MARKER_STEPS[:2], [-0.005, 0.040])
        self.assertAlmostEqual(latencies[0], -5.0, delta=0.05)
        self.assertAlmostEqual(facts["latency_ms"], 17.5, delta=0.05)
        # Further before it, the sound is no marker of this step's.
        facts, latencies = self.facts(MARKER_STEPS[:2], [-0.08, 0.040])
        self.assertEqual((facts, latencies), ({"underruns": 1.0}, []))

    def test_a_run_without_steps_reads_its_gaps_alone(self):
        facts, latencies = self.facts(MARKER_STEPS[:1], MARKER_HEARD[:1])
        self.assertIn("latency_ms", facts)
        with tempfile.TemporaryDirectory() as folder:
            pcm = marked_recording(Path(folder) / "perf.pcm", MARKER_STEPS[:1], MARKER_HEARD[:1])
            self.assertEqual(sound_facts(pcm, MARKERS_START, []), ({"underruns": 0.0}, []))

    def test_the_waits_are_the_markers_mean_and_each_marker_is_kept(self):
        lines = [
            f'{{"event":"step","at":{at},"wall":{wall},"cue":"","secs":0,"taken_ms":{taken}}}'
            for at, wall, taken in [(37.5, 12.5, 4.0), (571.2, 13.0, 12.5), (1123.9, 13.6, 0.5)]
        ]
        metrics, steps, _ = read_probe(lines + ['{"event":"perf","metric":"cpu_ms","value":40.0}'])
        self.assertAlmostEqual(metrics["taken_ms"], 17.0 / 3)
        self.assertEqual([step["wall"] for step in steps], [12.5, 13.0, 13.6])
        self.assertEqual(
            markers_said(steps, [14.01, 22.3333, 10.2]),
            [
                {"at": 37.5, "latency_ms": 14.01, "taken_ms": 4.0},
                {"at": 571.2, "latency_ms": 22.333, "taken_ms": 12.5},
                {"at": 1123.9, "latency_ms": 10.2, "taken_ms": 0.5},
            ],
        )
        # The path is then the mean latency less the mean wait: each marker's path, averaged.
        self.assertAlmostEqual(output_path({"latency_ms": 46.5433 / 3, "taken_ms": metrics["taken_ms"]})["path_ms"], 9.8478, places=3)

    def test_the_markers_are_the_probes(self):
        # `capture.py` finds as many markers as the probe plays, as far apart at the
        # least: each said once in each, and held equal here.
        probe = (Path(__file__).resolve().parents[2] / "crates/app/examples/sound_probe.rs").read_text(encoding="utf-8")
        said = dict(re.findall(r"^const (MARKERS|MARKER_APART): \w+ = ([0-9.]+);$", probe, re.MULTILINE))
        self.assertEqual(int(said["MARKERS"]), capture.MARKERS)
        self.assertEqual(float(said["MARKER_APART"]), capture.MARKER_APART)
        # The marker's length, which the next marker is looked for past: `corpus.rs`'s.
        corpus = (Path(__file__).resolve().parents[2] / "crates/xtask/src/sound_parity/corpus.rs").read_text(encoding="utf-8")
        self.assertIn("let (left, right) = marker(300);", corpus)
        self.assertEqual(capture.MARKER_FRAMES, 300 * RATE // 1000)

    def test_a_wait_said_by_some_markers_only_is_no_mean(self):
        # quad-snd's and the browser's probes say none; a run where one marker's wait
        # timed out would otherwise read as a mean of the rest.
        lines = ['{"event":"step","at":0,"wall":1.0,"taken_ms":3.0}', '{"event":"step","at":550,"wall":1.55}']
        metrics, _, _ = read_probe(lines)
        self.assertNotIn("taken_ms", metrics)


class OutputPath(unittest.TestCase):
    """The marker's latency less its wait for the callback (ticket 3385)."""

    def test_the_path_is_the_latency_less_the_wait_for_the_callback(self):
        # CI calibration run 50244476122: a play that waited 12.63 ms, and one that
        # waited 0.05 ms, each about 9.4 ms through the output after it.
        self.assertAlmostEqual(output_path({"latency_ms": 22.12, "taken_ms": 12.63})["path_ms"], 9.49)
        self.assertAlmostEqual(output_path({"latency_ms": 9.47, "taken_ms": 0.05})["path_ms"], 9.42)

    def test_no_path_without_both(self):
        # quad-snd's probe and the browser's say no wait, and a silent run no latency.
        self.assertEqual(output_path({"latency_ms": 33.2}), {})
        self.assertEqual(output_path({"taken_ms": 4.0, "underruns": 1.0}), {})


class KeptAttempts(unittest.TestCase):
    """A timing measured again keeps every earlier attempt's file whole beside it
    (ticket 4229): CI's retry once truncated the first `old-new.jsonl`."""

    def setUp(self):
        self.folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(contextlib.redirect_stderr(io.StringIO()))
        self.attempt = 0
        self.dies_after: int | None = None
        self.rows = 0

        def one_perf(player: object, base: Path, side: str, pair: int, burn: int) -> dict[str, object]:
            self.rows += 1
            if self.dies_after is not None and self.rows > self.dies_after:
                raise SystemExit("the runner stopped")
            return {"side": side, "pair": pair, "metrics": {"cpu_ms": float(self.attempt)}, "threads": capture.NO_THREADS}

        def one_reference(player: object, base: Path, pair: int) -> dict[str, object]:
            return {"side": "reference", "pair": pair, "metrics": {"cpu_ms": float(self.attempt)}}

        self.enterContext(mock.patch.object(capture, "one_perf", one_perf))
        self.enterContext(mock.patch.object(capture, "one_reference", one_reference))

    def player(self) -> SimpleNamespace:
        """Plays a decode and a mix whose numbers say the attempt."""
        def play(command: str, record: Path) -> list[str]:
            record.write_bytes(b"")
            return [json.dumps({"event": "decode", "attempt": self.attempt}), json.dumps({"event": "mix", "attempt": self.attempt})]
        return SimpleNamespace(play=play)

    def snapshot(self) -> dict[str, str]:
        return {
            str(path.relative_to(self.folder)): path.read_text(encoding="utf-8")
            for path in sorted(self.folder.rglob("*"))
            if path.is_file()
        }

    def perf_only(self, old: bool) -> None:
        self.attempt += 1
        probe = self.folder / "probe"
        probe.write_bytes(b"1")
        args = SimpleNamespace(dir=self.folder, only=None, perf_only=True, probe=probe, new_probe=probe, revision="abc", build_seconds=1.0)
        capture.write_backends(args, self.player() if old else None, self.player(), ("old-row", "new-row"))

    def test_each_writer_keeps_the_earlier_attempts_beside_the_last(self):
        old, new = self.player(), self.player()
        writers = {
            "perf.jsonl": lambda: capture.write_perf(new, self.folder, reference=True),
            "old-new.jsonl": lambda: capture.write_old_new(old, new, self.folder),
            "decoders.jsonl": lambda: capture.write_decoders(new, self.folder),
            "mixer.jsonl": lambda: capture.write_mixer(new, self.folder),
        }
        self.assertEqual(sorted(writers), sorted(capture.TIMINGS), "a test for every timing file")
        for name, write in writers.items():
            with self.subTest(name):
                stem = name.removesuffix(".jsonl")
                texts = []
                for self.attempt in (1, 2, 3):
                    write()
                    texts.append((self.folder / name).read_text(encoding="utf-8"))
                self.assertEqual(len(set(texts)), 3, "each attempt wrote its own rows")
                self.assertEqual((self.folder / f"{stem}-attempt-1.jsonl").read_text(encoding="utf-8"), texts[0])
                self.assertEqual((self.folder / f"{stem}-attempt-2.jsonl").read_text(encoding="utf-8"), texts[1])
                self.assertEqual((self.folder / name).read_text(encoding="utf-8"), texts[2], "the gate reads the last")
                self.assertFalse((self.folder / f"{stem}-partial.jsonl").exists())

    def test_an_attempt_that_dies_part_way_leaves_the_earlier_one_whole(self):
        old, new = self.player(), self.player()
        self.attempt = 1
        capture.write_old_new(old, new, self.folder)
        first = (self.folder / "old-new.jsonl").read_text(encoding="utf-8")
        self.attempt, self.rows, self.dies_after = 2, 0, capture.WARMUP + 3
        with self.assertRaises(SystemExit):
            capture.write_old_new(old, new, self.folder)
        self.assertEqual((self.folder / "old-new.jsonl").read_text(encoding="utf-8"), first, "never truncated")
        self.assertFalse((self.folder / "old-new-attempt-1.jsonl").exists(), "nothing moved aside for a dead attempt")
        partial = (self.folder / "old-new-partial.jsonl").read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(partial), 3, "what the dead attempt measured stays, apart")
        self.assertEqual({json.loads(line)["metrics"]["cpu_ms"] for line in partial}, {2.0})

    def test_a_perf_only_run_loses_no_file_an_earlier_one_wrote(self):
        # Every file of every attempt is still in the folder after the next, whichever
        # writer wrote it: a new timing file opened with "w" fails here.
        for old in (True, False):
            with self.subTest(old_probe=old):
                for path in self.folder.iterdir():
                    shutil.rmtree(path) if path.is_dir() else path.unlink()
                kept: list[str] = []
                for _ in range(3):
                    self.perf_only(old)
                    files = self.snapshot()
                    for text in kept:
                        self.assertIn(text, files.values(), "an earlier attempt's file was lost")
                    kept = list(files.values())
                names = set(self.snapshot())
                for row in ("old-row", "new-row") if old else ("new-row",):
                    written = {Path(name).name for name in names if Path(name).parts[0] == row}
                    for timing in written & set(capture.TIMINGS):
                        stem = timing.removesuffix(".jsonl")
                        self.assertTrue({f"{stem}-attempt-1.jsonl", f"{stem}-attempt-2.jsonl"} <= written, f"{row}/{timing}")


if __name__ == "__main__":
    unittest.main()
