#!/usr/bin/env python3
"""Records what the sound backend really emits (ticket 2573, ADR-0066).

`README.md` beside it says how to run it; CI's `sound-parity` job does. On a
PulseAudio null sink of its own, in a temporary home, so nothing else is heard
and nothing is heard elsewhere, it records the sink's monitor while the probe
(`crates/app/examples/sound_probe.rs`) plays:

    capture.py native --dir D [--probe BIN] [--new-probe BIN [--take-device]] --revision SHA
    capture.py windows --dir D [--probe BIN] [--new-probe BIN] --revision SHA [--set-endpoint]
    capture.py macos --dir D [--probe BIN] [--new-probe BIN [--take-device]] --recorder BIN --revision SHA [--set-device]
    capture.py browser --dir D [--page DIR] [--new-page DIR] --revision SHA
    (either with --perf-only: the timings again, the recordings kept)
    capture.py encode --dir D       (by hand, on Linux) the Ogg fixtures

Each run needs the old probe (`--probe`, quad-snd's), the in-house one
(`--new-probe`), or both; the browser the same of `--page` and `--new-page`. The
in-house one alone (ticket 3994) is recorded alone: its runs and timings, and its
decoders and mixer into its own folder, with no `old-new.jsonl`.

Natively ALSA's default device is routed to the sink, as a player's system
would. On Windows there is no such sink to make: it records the default render
endpoint through `wasapi.py`, on a runner a virtual one (`install-endpoint.ps1`). On
macOS it records the input of a device that gives back what its output plays,
through `mac-record.m`: on a runner Shuyi Loopback, our own (`loopback/`). In
the browser, the page that `shuyi web` writes runs in Chromium with
Playwright's mute flag taken away and a real click to unlock it. Each writes
`D/<platform>/run-N/<scenario>.pcm` and `.jsonl`, `meta.json`, and the paired
timings in `D/<platform>/perf.jsonl`. `cargo xtask sound-parity gate` judges
them: this script records, and decides nothing.
"""

from __future__ import annotations

import argparse
import array
import contextlib
import contextvars
import ctypes
import faulthandler
import hashlib
import json
import os
import platform
import re
import shutil
import socket
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from collections.abc import Callable, Iterator
from dataclasses import dataclass, field
from pathlib import Path
from typing import TextIO, TypeVar

T = TypeVar("T")

TOOL = Path(__file__).resolve().parent
SINK = "shuyi_parity"
RATE = 44100
PREFIX = "shuyi-sound-probe: "
# Two recordings of every scenario: the gate compares them with each other.
RUNS = 2
# The most any one probe run may take, in seconds.
TIMEOUT = 30
# Runs thrown away first so that caches and the page's code are warm.
WARMUP = 2
PAIRS = 9
# The injected slowdown of the `burn` side, in percent of each phase.
BURN = 100
# The Ogg fixtures: their source, and the comments of the one with a region.
OGGS = {name: [] for name in ["fmt_44k_s", "fmt_22k_m", "fmt_48k_s", "music_a", "music_b", "long"]}
OGGS["intro_loop"] = ["LOOPSTART=44100", "LOOPLENGTH=44100"]
OGGENC = ["--quiet", "--quality=6", "--serial=2573"]
# Chromium's real output path: the full browser in new-headless mode (the
# headless shell has no sound), SwiftShader as in tools/web-check/check.py.
CHROMIUM_ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
# What the in-house probe plays without (ticket 3032). `PULSE_LATENCY_MSEC` is there for
# quad-snd, which would otherwise get the null sink's largest blocks; the in-house
# output asks for about 20 ms itself, and under the variable for half its latency
# (ticket 3350: blocks as long as it stalled CPAL's stream on ALSA's PulseAudio plugin,
# one callback and nothing heard, in CI run 45163539957). Its timings are a player's
# who doesn't set it, as a player's system doesn't; `write_pulse_latency` plays under it.
IN_HOUSE_WITHOUT = ("PULSE_LATENCY_MSEC",)
# The values of `PULSE_LATENCY_MSEC` the in-house probe plays `onset` under for the
# `pulse-latency` cell (ticket 3350): the sink's own, and those the advice against
# crackling under Wine and Proton gives. Through ALSA's PulseAudio plugin a stream
# whose blocks are as long as that latency stalls, and the output asks for half.
PULSE_LATENCIES = (20, 30, 60, 100)
# What it plays with: the sink's rate, which the plugin's default of 48,000 Hz isn't,
# so that PulseAudio's resampler isn't what the scenarios measure (ticket 3032).
IN_HOUSE_WITH = {"SHUYI_SOUND_PROBE_RATE": str(RATE)}
# How the sink is made, and made again after `write_native_device_loss` took it away.
NULL_SINK = ["module-null-sink", f"sink_name={SINK}", f"rate={RATE}", "channels=2", "format=s16le"]
# The silence a recording starts with before anything plays, in frames.
LEAD_FRAMES = RATE // 5
# Sound after this far under full scale counts as sound, for finding gaps.
QUIET = 8
# A run of quiet this long while everything plays is an underrun, in frames.
GAP_FRAMES = RATE // 200


# How quad-snd's ALSA output starts the line it prints when it underruns, spelt its way.
UNDERRUN = "Underrun occured"


# The device macOS plays to and records from (ticket 3348): our own loopback, whose
# input is what its output played, at the sink's rate alone (`install-loopback.sh`).
MAC_DEVICE = "Shuyi Loopback"
# The loopback's zero-time-stamp period, in frames (`loopback.c`'s `PERIOD`): the span
# of the ring the system mixes each client's output into. A client late for its cycle
# has that cycle played from a period before (ticket 3360): in CI run 47036426504
# quad-snd's `mute` sounded 512 frames of its tone again after its stop, an exact
# copy, and in 3348's scratch run the in-house output's late cycle did the same.
MAC_PERIOD = 16384
# The fewest frames of a copy that count: no corpus sound loops in a length that
# divides `MAC_PERIOD`, so its sound never repeats exactly at that distance.
REPLAY_FRAMES = 64
# The device's I/O cycle on the runner, in frames: both backends' callbacks ask for it
# (the in-house output's `ahead_ms` of 11.6). A cycle the system wrote nothing for
# reads as that many exact zeros; up to `DROPPED_CYCLES` of them in a row amid sound
# are a dropout, not the backend's silence: over the 1,444 recordings of calibration
# run 47066589433 every such run was 2 or 3 cycles, and none was the sound's own.
MAC_CYCLE = 512
DROPPED_CYCLES = 16
# Past this far from zero a sample is sound, as `sound_facts` finds an onset.
LOUD = 64
# The marker's sound, in frames (`corpus.rs` makes `marker.wav` 0.3 s of noise), and a
# little more for the output's own filters: the timed workload's next marker is looked
# for past both (ticket 4227).
MARKER_FRAMES = int(0.3 * RATE)
MARKER_TAIL = RATE // 50
# How far from its step a marker's onset may be and still be its own, in seconds. Up
# to the probe's `MARKER_APART` after it, past which the next marker has played, and
# up to a little before it: quad-snd plays a marker taken just before its block's edge
# at once, and the recording's start, read on the wall clock, is a few milliseconds
# off (calibration run 50445414520 read quad-snd's Linux markers 5 ms early). A sound
# taken for the wrong marker is at least 0.35 s off.
MARKER_APART = 0.45
MARKER_EARLY = 0.05
# How many markers a timing plays before everything else, the probe's `MARKERS`.
MARKERS = 6


# How the sink's monitor is read.
RECORD = ["parec", f"--device={SINK}.monitor", "--format=s16le", f"--rate={RATE}", "--channels=2", "--latency-msec=10"]
# The silent frames in a row after a device loss that are its gap, not a quiet
# moment of what plays (the scenario's noise has none): 5 ms.
GAP = RATE // 200


@dataclass
class Sink:
    """The null sink and the environment that plays into it."""

    env: dict[str, str]


@contextlib.contextmanager
def sink() -> Iterator[Sink]:
    """Runs PulseAudio with only a null sink, in a home of its own."""
    with tempfile.TemporaryDirectory(prefix="sound-parity-") as home:
        env = {
            **os.environ,
            "HOME": home,
            "XDG_RUNTIME_DIR": home,
            "PULSE_RUNTIME_PATH": f"{home}/pulse",
            "PULSE_SERVER": f"unix:{home}/pulse/native",
            "PULSE_SINK": SINK,
            # What every stream asks of the sink. Left to itself a native stream
            # gets the sink's largest blocks, about 2 seconds, and the end of a
            # recording is cut off with the process that held them.
            "PULSE_LATENCY_MSEC": "20",
        }
        Path(home, ".asoundrc").write_text('pcm.!default { type pulse }\nctl.!default { type pulse }\n', encoding="utf-8")
        server = subprocess.Popen(
            [
                "pulseaudio", "--daemonize=no", "--exit-idle-time=-1", "--disallow-exit",
                "--use-pid-file=no", "--disable-shm=yes", "-n",
                "--load=module-native-protocol-unix",
                f"--load={' '.join(NULL_SINK)}",
            ],
            env=env,
        )
        try:
            for _ in range(100):
                ran = subprocess.run(["pactl", "info"], env=env, capture_output=True, check=False)
                if ran.returncode == 0:
                    break
                time.sleep(0.1)
            else:
                raise SystemExit("PulseAudio didn't start")
            subprocess.run(["pactl", "set-default-sink", SINK], env=env, check=True)
            subprocess.run(["pactl", "set-sink-volume", SINK, "100%"], env=env, check=True)
            # A monitor stream held open for the whole session: an idle sink
            # takes its largest blocks, about 2 seconds, and a stream that arrives
            # then stalls, so that commands land together. A sink flipping between
            # the two made every other run differ.
            keeper = subprocess.Popen(RECORD, env=env, stdout=subprocess.DEVNULL)
            try:
                yield Sink(env)
            finally:
                keeper.terminate()
                keeper.wait(10)
        finally:
            server.terminate()
            server.wait(10)


class Recorder:
    """The sink's monitor, written to a file, with the wall clock of its start."""

    def __init__(self, target: Sink, path: Path) -> None:
        self.path = path
        self.frames = 0
        # When frame 0 was heard: the earliest arrival, less the frames before.
        self.start = float("inf")
        self.process = subprocess.Popen(RECORD, env=target.env, stdout=subprocess.PIPE)
        self.thread = threading.Thread(target=self.pump, daemon=True)
        self.thread.start()

    def flowing(self) -> None:
        """Waits for the first frames, then a moment of them: nothing plays until they do."""
        deadline = time.monotonic() + TIMEOUT
        while self.frames < LEAD_FRAMES:
            if time.monotonic() > deadline or self.process.poll() is not None:
                raise SystemExit("the sink's monitor gives no frames")
            time.sleep(0.01)

    def pump(self) -> None:
        with self.path.open("wb") as out:
            while chunk := self.process.stdout.read1(16384):
                out.write(chunk)
                self.frames += len(chunk) // 4
                self.start = min(self.start, time.time() - self.frames / RATE)

    def stop(self) -> None:
        self.process.terminate()
        self.thread.join(10)
        self.process.wait(10)


def spans(packets: list[tuple[int, int]]) -> list[tuple[int, int]]:
    """Packets as (first frame, frames), those that follow each other joined."""
    joined: list[tuple[int, int]] = []
    for at, frames in packets:
        if joined and sum(joined[-1]) == at:
            joined[-1] = (joined[-1][0], joined[-1][1] + frames)
        else:
            joined.append((at, frames))
    return joined


class LoopbackRecorder:
    """The same on Windows: the default render endpoint, through WASAPI loopback."""

    def __init__(self, path: Path) -> None:
        import wasapi

        self.loopback = wasapi.Loopback(path)
        form = self.loopback.form
        if form.rate != RATE or form.channels != 2:
            self.loopback.stop()
            raise SystemExit(f"the endpoint runs at {form.rate} Hz with {form.channels} channels, not {RATE} and 2: nothing recorded here could be sample-exact")

    @property
    def start(self) -> float:
        return self.loopback.start

    def flowing(self) -> None:
        """As the sink's monitor: nothing plays until frames come."""
        deadline = time.monotonic() + TIMEOUT
        while self.loopback.frames < LEAD_FRAMES:
            if time.monotonic() > deadline:
                raise SystemExit("the endpoint's loopback gives no frames")
            time.sleep(0.01)

    def stop(self) -> None:
        self.loopback.stop()
        silences = spans(self.loopback.silences)
        if silences:
            where = ", ".join(f"{frames} frames at {at}" for at, frames in silences)
            print(f"{self.loopback.path.name}: the loopback flagged silent {where}", file=sys.stderr, flush=True)
        # The system dropped frames while this was reading: not a recording of it all.
        if losses := self.loopback.losses:
            where = "; ".join(str(loss) for loss in losses)
            raise LostFrames(
                f"the loopback lost frames {len(losses)} times ({where}; "
                f"the reader's longest wait {self.loopback.longest_ms:.0f} ms)"
            )


class DeviceRecorder(Recorder):
    """The same on macOS: the loopback device's input (`mac-record record`), which
    `mac-record` writes as `parec` does. Its first line on stderr says the device's
    rate, and each later one a loss: a jump in the input's time, the device's I/O
    overloaded, its ring full, or the machine stopped, when what was due to be played
    wasn't (ticket 3360)."""

    def __init__(self, tool: Path, path: Path) -> None:
        waits_bursts_out("a recording of the loopback")
        self.path = path
        self.frames = 0
        self.start = float("inf")
        self.losses: list[str] = []
        # Resolved: `./mac-record` would print as `mac-record`, which a search of PATH finds.
        self.process = subprocess.Popen([str(tool.resolve()), "record", MAC_DEVICE], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        first = self.process.stderr.readline().decode(errors="replace")
        try:
            said = json.loads(first)
        except ValueError:
            self.process.kill()
            self.process.wait(10)
            rest = self.process.stderr.read().decode(errors="replace")
            raise SystemExit(f"the recorder didn't start: {(first + rest).strip()[-300:]}") from None
        if said.get("rate") != RATE or said.get("channels") != 2:
            self.process.kill()
            self.process.wait(10)
            raise SystemExit(f"{said.get('device')} runs at {said.get('rate')} Hz with {said.get('channels')} channels, not {RATE} and 2: nothing recorded here could be sample-exact")
        self.thread = threading.Thread(target=self.pump, daemon=True)
        self.thread.start()
        self.listener = threading.Thread(target=self.listen, daemon=True)
        self.listener.start()

    def listen(self) -> None:
        for raw in self.process.stderr:
            line = raw.decode(errors="replace").strip()
            with contextlib.suppress(ValueError):
                event = json.loads(line)
                if event.get("event") == "lost":
                    what = "the device's I/O overloaded" if event.get("overload") else f"{event.get('frames')} frames"
                    if event.get("stopped_ms"):
                        what = f"the machine stopped {event['stopped_ms']} ms"
                    self.losses.append(f"{what} at frame {event.get('at')}")
                    continue
            print(f"mac-record: {line}", file=sys.stderr, flush=True)

    def stop(self) -> None:
        super().stop()
        self.listener.join(10)
        # `mac-record` ends a recording with exit 0 on the SIGTERM that stops it, and says
        # its last loss before: anything else is a recording no one can vouch for.
        if self.process.returncode != 0 or self.listener.is_alive():
            raise SystemExit(f"the recorder stopped with exit {self.process.returncode}, its log {'still open' if self.listener.is_alive() else 'read'}: no recording")
        if self.losses:
            raise LostFrames(f"the recorder lost frames {len(self.losses)} times ({'; '.join(self.losses[:5])})")


class LostFrames(Exception):
    """A recording the system, or the backend's own output, dropped frames from: no
    evidence of what played."""


def replayed(pcm: Path, period: int = MAC_PERIOD) -> list[tuple[int, int]]:
    """Where a recording sounds again exactly what it sounded `period` frames before, as
    (first frame, frames), each found whole: a cycle the system played from its ring a
    period late. It looks at blocks of `REPLAY_FRAMES`, so a copy of twice that is
    always found, and one shorter than a block never is. Silence repeats anywhere and
    isn't counted."""
    samples = array.array("h")
    samples.frombytes(pcm.read_bytes()[: pcm.stat().st_size // 4 * 4])
    frames = len(samples) // 2

    def same(frame: int) -> bool:
        return samples[2 * frame : 2 * frame + 2] == samples[2 * (frame - period) : 2 * (frame - period) + 2]

    found = []
    at = period
    while at + REPLAY_FRAMES <= frames:
        block = samples[2 * at : 2 * (at + REPLAY_FRAMES)]
        if any(block) and block == samples[2 * (at - period) : 2 * (at - period + REPLAY_FRAMES)]:
            start = at
            while start > max(period, found[-1][0] + found[-1][1] if found else 0) and same(start - 1):
                start -= 1
            end = at + REPLAY_FRAMES
            while end < frames and same(end):
                end += 1
            found.append((start, end - start))
            at = end
        else:
            at += REPLAY_FRAMES
    return found


def zeros_amid_sound(pcm: Path) -> tuple[list[tuple[int, int]], int]:
    """A recording's runs of exact zeros amid sound, as (first frame, frames), each with
    sound past `LOUD` within `REPLAY_FRAMES` frames before and after, and its onset: its
    first frame past `LOUD`, as `sound_facts` finds it (0 in a silent recording, which
    has no such run)."""
    samples = array.array("h")
    samples.frombytes(pcm.read_bytes()[: pcm.stat().st_size // 4 * 4])
    frames = len(samples) // 2
    edge = REPLAY_FRAMES
    onset = next((i // 2 for i, v in enumerate(samples) if abs(v) > LOUD), 0)

    def loud(first: int, last: int) -> bool:
        return max((abs(v) for v in samples[2 * first : 2 * last]), default=0) > LOUD

    found = []
    at = 0
    while at < frames:
        if samples[2 * at] or samples[2 * at + 1]:
            at += 1
            continue
        start = at
        while at < frames and not samples[2 * at] and not samples[2 * at + 1]:
            at += 1
        if start >= edge and at + edge <= frames and loud(start - edge, start) and loud(at, at + edge):
            found.append((start, at - start))
    return found, onset


def dropped(pcm: Path, cycle: int = MAC_CYCLE) -> list[tuple[int, int]]:
    """Where a recording has whole cycles of exact zeros amid sound, as (first frame,
    frames), up to `DROPPED_CYCLES` cycles. A backend's silence is longer, and its
    stops don't fall on the device's cycles."""
    runs, _ = zeros_amid_sound(pcm)
    return [(start, length) for start, length in runs if length % cycle == 0 and cycle <= length <= DROPPED_CYCLES * cycle]


def everything_plays(onset: int) -> range:
    """The frames of a timing's recording whose gaps it counts: from after its last
    marker, whose onset is `onset`, and its gap, while everything plays."""
    begin = onset + int(0.6 * RATE)
    return range(begin, begin + int(2.5 * RATE))


def last_marker(pcm: Path, markers: int = MARKERS) -> int:
    """Where a timing's last marker starts, from its recording (ticket 4227): the
    `markers`th sound, each the first past the one before and its sound, as
    `marker_onsets` finds them; the last one found if fewer are there, 0 in a silent
    recording."""
    samples = array.array("h")
    samples.frombytes(pcm.read_bytes()[: pcm.stat().st_size // 4 * 4])
    last, frame = 0, 0
    for _ in range(max(markers, 1)):
        onset = first_loud(samples, frame)
        if onset is None:
            break
        last, frame = onset, onset + MARKER_FRAMES + MARKER_TAIL
    return last


def markers_played(lines: list[str]) -> int:
    """How many markers a timing's probe played: its steps (ticket 4227), six from this
    revision's, one from an older one's."""
    played = 0
    for line in lines:
        with contextlib.suppress(ValueError):
            played += json.loads(line).get("event") == "step"
    return played


def skipped(pcm: Path, cycle: int = MAC_CYCLE, markers: int = MARKERS) -> list[tuple[int, int]]:
    """Where a timing's recording has exact zeros while everything plays, past its last
    of `markers` markers (`last_marker`: their silences between them are their own), that
    begin or end on the playing process's cycle, counted from its onset (its first
    callback's sound, the first marker's: a later marker's onset falls on a cycle only
    if its backend starts each sound on one, which nothing checks for quad-snd), as
    (first frame, frames): `REPLAY_FRAMES` to `DROPPED_CYCLES` cycles of
    them, whole cycles or not. Core Audio ran that process's I/O late and wrote nothing
    from the cycle it missed to where it took the process up again, mid-cycle, with no
    loss the recorder saw: the in-house backend's timings in run 47208743491 and
    calibration 49738004272, and quad-snd's in run 48854251082 (ticket 3363). What a
    timing plays never sounds exact zeros on both channels that long."""
    runs, onset = zeros_amid_sound(pcm)
    window = everything_plays(last_marker(pcm, markers))
    found = []
    for start, length in runs:
        end = start + length
        on_cycle = (start - onset) % cycle == 0 or (end - onset) % cycle == 0
        if on_cycle and start < window.stop and end > window.start and REPLAY_FRAMES <= length <= DROPPED_CYCLES * cycle:
            found.append((start, length))
    return found


def output_owns(lines: list[str]) -> str:
    """Why zeros in what the in-house backend played are its own, as it said them, or
    nothing: its buffer ran dry (`dry_callbacks`, ticket 3089), a callback was silent
    for the mix's lock (`silent_callbacks`), one ran its whole period (`took_most_ms`:
    it, not the system, made the device late), or a stream stalled (ticket 3320). Such
    a gap is counted and named, never recorded again (ticket 3363). quad-snd says
    none of them."""
    said = []
    for line in lines:
        with contextlib.suppress(ValueError):
            event = json.loads(line)
            if event.get("event") == "output":
                if dry := event.get("dry_callbacks"):
                    said.append(f"its buffer ran dry {dry} times")
                if silent := event.get("silent_callbacks"):
                    said.append(f"{silent} callbacks were silent")
                if calls := event.get("callbacks"):
                    period = event.get("frames", 0) / calls / RATE * 1000
                    if (took := event.get("took_most_ms") or 0.0) >= period:
                        said.append(f"a callback ran {took:.2f} ms of its {period:.2f} ms period")
            if event.get("event") == "streams" and (stalled := stalls_said(event.get("tracks"))):
                said.append(stalled)
    return "; ".join(said)


def output_xruns(lines: list[str]) -> int:
    """How many times the in-house output said the system ran its device's I/O late (its
    `output` line's `xruns`; on macOS a Core Audio overload of the probe's own cycle,
    which leaves a block of zeros and a block out of place in what was played). quad-snd
    says nothing of the kind, and says its underruns on stdout instead."""
    for line in lines:
        with contextlib.suppress(ValueError):
            event = json.loads(line)
            if event.get("event") == "output":
                return int(event.get("xruns") or 0)
    return 0


def refuse_xruns(lines: list[str]) -> None:
    """A scenario the in-house output said its device ran late in is no evidence of the
    sound, as one quad-snd underran in isn't (ticket 2048): it is recorded again
    (ticket 3360). A timing counts its own gaps instead."""
    if xruns := output_xruns(lines):
        raise LostFrames(f"the in-house output's device ran late {xruns} times")


# The most recordings of one play that may lose frames before the step fails.
TRIES = 3
# The same on macOS's runner, whose virtual machine stops now and then and whose I/O
# overloads with it, in bursts: three plays in a row lost frames in CI run 47042748318
# (ticket 3360).
MAC_TRIES = 6
# Past those, a macOS play is recorded again while under this many seconds from its
# first lossy recording (ticket 4045). Calibration run 49724715213 failed twice on a
# burst six tries didn't outlast: run 16's lasted 97 s or more (12 of its last 14
# recordings lost frames) and run 11's 27 s or more, neither ended when the job
# failed. Three times the longest.
MAC_WINDOW_S = 300.0
# The pause before each of those later tries: about two recordings, in which the
# stops of a burst came every few seconds.
MAC_PAUSE_S = 15.0
# A runner that keeps losing frames is given up, for the job to run again on a fresh
# one (ticket 4228): calibration run 50227763334's run 11 lost frames in 125
# recordings, needed the window on six plays, and failed 53 minutes in on a burst past
# it, in a `--perf-only` re-run whose patience began afresh. Of the 59 other macOS jobs
# of that run, 4045's last (50160650942) and 4228's own (50456622300), none had more
# than one play that lost all its quick tries, nor more than 52 lossy recordings. So
# the job's second such play gives it up at once (run 11's came 31 minutes in), and so
# does its 104th lossy recording, twice the most seen (run 11's came 47 minutes in).
MAC_BURSTS = 1
MAC_LOSSY = 104
# Where every process of a macOS job that records keeps what the job has spent, in
# its `--dir`, beside the uploaded platform folders, not in them.
MAC_LEDGER = "mac-patience.json"


@dataclass
class Patience:
    """How long a play's recordings may keep losing frames before the step fails
    (ticket 4045). The first `tries` follow each other at once. After them a play is
    recorded again, `pause` seconds apart, while the next try would start under
    `window` seconds from its first recording: a burst of the machine's stops is
    waited out. A runner that keeps losing frames is given up (ticket 4228): a play
    past its window, the job's play past `bursts` to lose all its quick tries, or its
    `lossy`th recording to lose frames, counted in the job's `ledger` across every
    process that records, or in this object alone without one."""

    tries: int
    window: float = 0.0
    pause: float = 0.0
    bursts: int | None = None
    lossy: int | None = None
    ledger: Path | None = None
    clock: Callable[[], float] = time.monotonic
    sleep: Callable[[float], None] = time.sleep
    # What the job has spent: its lossy recordings, and what each play that lost all
    # its quick tries lost first.
    spent: dict[str, object] = field(default_factory=lambda: {"lossy": 0, "bursts": []})

    def pause_after(self, made: int, began: float) -> float | None:
        """The pause before the next recording of a play whose `made` recordings,
        the first begun at `began`, each lost frames: `None` when there is none."""
        if made < self.tries:
            return 0.0
        if self.clock() + self.pause - began >= self.window:
            return None
        return self.pause

    def charge(self, lost: str, burst: bool) -> str | None:
        """Counts a lossy recording, the last quick try of its play if `burst`, in
        the job's ledger: why the runner is given up, or `None`."""
        if self.ledger is not None and self.ledger.exists():
            self.spent = json.loads(self.ledger.read_text(encoding="utf-8"))
        self.spent["lossy"] += 1
        if burst:
            self.spent["bursts"].append(lost)
        if self.ledger is not None:
            self.ledger.write_text(json.dumps(self.spent) + "\n", encoding="utf-8", newline="\n")
        bursts = self.spent["bursts"]
        if burst and self.bursts is not None and len(bursts) > self.bursts:
            nth = {2: "second", 3: "third"}.get(len(bursts), f"number {len(bursts)}")
            return f"it is the job's {nth} play to lose all {self.tries} quick tries (the first: {bursts[0]})"
        if self.lossy is not None and self.spent["lossy"] >= self.lossy:
            return f"{self.spent['lossy']} of the job's recordings lost frames"
        return None


def mac_patience(job: Path) -> Patience:
    """macOS's, on the ledger of the job whose `--dir` is `job`."""
    return Patience(MAC_TRIES, MAC_WINDOW_S, MAC_PAUSE_S, MAC_BURSTS, MAC_LOSSY, job / MAC_LEDGER)


class StillLost(Exception):
    """Each recording of a play lost frames, until its `Patience` ran out."""


# The title of the annotation a job prints to give its runner up, which its message
# starts with too, as GitHub's log keeps the message alone (ticket 4234): `cargo xtask
# flaky rerun` re-runs a job that printed it, and named no failed test, on a fresh
# runner, with no entry in `tools/flaky.ron`.
GIVEN_UP = "runner given up"


def give_up(why: str) -> str:
    """The line that gives the job's runner up, saying `why` (ticket 4234)."""
    return f"::error title={GIVEN_UP}::{GIVEN_UP}: {why}"


class RunnerLosesFrames(SystemExit):
    """A runner given up as one that keeps losing frames (ticket 4228): the job fails
    at once, printing `give_up`'s line, to be run again on a fresh runner (4234)."""


# The patience the recording being made is retried under: `outlasted` sets it.
RETRYING: contextvars.ContextVar[Patience | None] = contextvars.ContextVar("retrying", default=None)


def waits_bursts_out(what: str) -> None:
    """Refuses a macOS recording made outside a retry that waits a burst of the
    runner's stops out: one recorded with fewer tries failed calibration run
    50133805957 on a burst six tries outlast (ticket 4045)."""
    patience = RETRYING.get()
    if patience is None or not patience.window or patience.ledger is None:
        raise SystemExit(f"{what} is made outside a retry that waits a burst of the machine's stops out on the job's ledger (`whole` with `mac_patience(dir)`, tickets 4045 and 4228)")


def outlasted(play: Callable[[], T], patience: Patience) -> T:
    """`play`'s answer, played again while its recording lost frames, as `patience`
    says (tickets 2047 and 4045): `StillLost` when it ran out."""
    began = patience.clock()
    made = 0
    while True:
        token = RETRYING.set(patience)
        try:
            return play()
        except LostFrames as lost:
            made += 1
            why = patience.charge(str(lost), made == patience.tries and patience.window > 0)
            pause = patience.pause_after(made, began) if why is None else None
            if pause is None and not patience.window:
                raise StillLost(f"{lost}, in each of {made} recordings") from lost
            if pause is None:
                why = why or f"its window of {patience.window:.0f} s ran out"
                said = f"this runner keeps losing frames: {lost}, in each of {made} recordings over {patience.clock() - began:.0f} s, and {why} (ticket 4228): run the job again on a fresh runner"
                raise RunnerLosesFrames(give_up(said)) from lost
            print(f"::warning::{lost}: recording it again{f' in {pause:.0f} s' if pause else ''}", file=sys.stderr, flush=True)
            if pause:
                patience.sleep(pause)
        finally:
            RETRYING.reset(token)


def whole(play: Callable[[], T], tries: int | Patience = TRIES) -> T:
    """`play`'s answer, played again while its recording lost frames (ticket 2047).

    A recording with a hole in it is never judged: it is made again, `tries` times at
    once and then as a `Patience` says, and if each loses frames the step fails."""
    try:
        return outlasted(play, tries if isinstance(tries, Patience) else Patience(tries))
    except StillLost as failed:
        raise SystemExit(str(failed)) from failed


def write_meta(run: Path, revision: str, backend: str, extra: dict[str, object]) -> None:
    """What the gate reads to refuse stale evidence, and how it was made."""
    tools = {}
    for tool in [["pulseaudio", "--version"], ["oggdec", "--version"]]:
        with contextlib.suppress(OSError):
            ran = subprocess.run(tool, capture_output=True, text=True, check=False)
            tools[tool[0]] = (ran.stdout + ran.stderr).strip()
    meta = {
        "revision": revision,
        "backend": backend,
        "corpus_sha256": digest(TOOL / "corpus.ron"),
        "scenarios_sha256": digest(TOOL / "scenarios.ron"),
        "rate": RATE,
        "format": "s16le stereo, the sink's own",
        "environment": {
            **tools,
            **extra,
            "machine": platform.platform(),
            "processors": os.cpu_count(),
            "runner": os.environ.get("ImageOS", "") + " " + os.environ.get("ImageVersion", ""),
        },
    }
    (run / "meta.json").write_text(json.dumps(meta, indent=1) + "\n", encoding="utf-8", newline="\n")


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def scenario_names(backend: str) -> list[str]:
    """The scenarios this backend's probe plays: those with steps that hold on it, or
    that name no backends."""
    text = (TOOL / "scenarios.ron").read_text(encoding="utf-8")
    chosen = []
    for part in re.split(r'(?=name: "\w+")', text)[1:]:
        name = re.match(r'name: "(\w+)"', part).group(1)
        named = re.search(r"backends: Some\(\[(.*?)\]\)", part)
        if named is not None and f'"{backend}"' not in named.group(1):
            continue
        if "steps: []" not in part:
            chosen.append(name)
    return chosen


@dataclass
class Native:
    """Plays with the native probe."""

    probe: Path
    stage: Path
    target: Sink
    # The sink's settings this probe runs without, and what it adds (ticket 3032).
    without: tuple[str, ...] = ()
    added: dict[str, str] = field(default_factory=dict)

    @property
    def env(self) -> dict[str, str]:
        kept = {k: v for k, v in self.target.env.items() if k not in self.without}
        return {**kept, **self.added}

    def play(self, order: str, record: Path, perf: dict[str, float] | None = None) -> list[str]:
        # A scenario's recording is judged as the sound itself, so one the backend
        # underran in is made again (ticket 2048). A timing's gaps are what it counts.
        if order.startswith("scenario "):
            return whole(lambda: self.play_once(order, record, perf, refuse=True))
        return self.play_once(order, record, perf, refuse=False)

    def play_once(self, order: str, record: Path, perf: dict[str, float] | None, refuse: bool) -> list[str]:
        # Nothing of a refused recording's run is kept.
        if perf is not None:
            perf.clear()
        (self.stage / "probe.txt").write_text(order, encoding="utf-8", newline="\n")
        recorder = Recorder(self.target, record)
        recorder.flowing()
        process = subprocess.run(
            [str(self.probe)],
            cwd=self.stage,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=TIMEOUT,
            check=False,
        )
        time.sleep(0.3)
        recorder.stop()
        # quad-snd says on its stdout when ALSA ran dry: the sink got a hole, not the sound.
        underruns = [line for line in process.stdout.splitlines() if line.startswith(UNDERRUN)]
        if refuse and underruns:
            raise LostFrames(f"quad-snd underran {len(underruns)} times ({'; '.join(underruns)})")
        if refuse:
            refuse_xruns([line[len(PREFIX):] for line in process.stderr.splitlines() if line.startswith(PREFIX)])
        sys.stdout.write(process.stdout)
        # What the system's libraries said, ALSA's among them: the log's, not evidence.
        for line in process.stderr.splitlines():
            if line.strip() and not line.startswith(PREFIX):
                print(f"{self.probe.name}: {line}", file=sys.stderr)
        lines = [line[len(PREFIX):] for line in process.stderr.splitlines() if line.startswith(PREFIX)]
        if process.returncode != 0:
            lines.append(json.dumps({"event": "failed", "text": f"exit {process.returncode}: {process.stderr[-300:]}"}))
        if perf is not None:
            perf["_start"] = recorder.start
        return lines


def process_cycles(handle: int) -> int:
    """What a Windows process's threads have run for, in cycles: process CPU time is
    charged at clock ticks and misreads a process that sleeps between its work."""
    cycles = ctypes.c_uint64()
    ctypes.windll.kernel32.QueryProcessCycleTime(ctypes.c_void_p(handle), ctypes.byref(cycles))
    return cycles.value


# What `CreateToolhelp32Snapshot` is asked for, and the right `OpenThread` asks for:
# enough for `QueryThreadCycleTime`, `GetThreadTimes` and `GetThreadDescription`.
TH32CS_SNAPTHREAD = 0x4
THREAD_QUERY_LIMITED_INFORMATION = 0x0800


@dataclass(frozen=True)
class Thread:
    """One of a process's threads as Windows says it: its description, which Rust's
    `thread::Builder::name` sets (`sound-feed`, `sound-out`, CPAL's `cpal_wasapi_out`),
    or none; when it started, in 100 ns since 1601; and its cycles so far."""

    name: str
    created: int
    cycles: int


def process_threads(pid: int) -> dict[int, Thread]:
    """Each thread of process `pid` now, by its id (ticket 3376). A thread that ends
    while it is read is left out."""
    from ctypes import wintypes

    # A kernel32 of its own, so that the types set here change no other caller's.
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel.OpenThread.restype = wintypes.HANDLE
    kernel.OpenThread.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.QueryThreadCycleTime.argtypes = [wintypes.HANDLE, ctypes.POINTER(ctypes.c_uint64)]
    kernel.GetThreadTimes.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(ctypes.c_uint64)] * 4
    kernel.GetThreadDescription.restype = ctypes.c_long
    kernel.GetThreadDescription.argtypes = [wintypes.HANDLE, ctypes.POINTER(ctypes.c_void_p)]
    kernel.LocalFree.argtypes = [ctypes.c_void_p]

    class ThreadEntry(ctypes.Structure):
        _fields_ = [
            ("size", wintypes.DWORD),
            ("usage", wintypes.DWORD),
            ("thread", wintypes.DWORD),
            ("owner", wintypes.DWORD),
            ("base_priority", wintypes.LONG),
            ("delta_priority", wintypes.LONG),
            ("flags", wintypes.DWORD),
        ]

    snapshot = kernel.CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)
    if not snapshot or snapshot == ctypes.c_void_p(-1).value:
        raise OSError(ctypes.get_last_error(), "CreateToolhelp32Snapshot")
    ids = []
    try:
        entry = ThreadEntry()
        entry.size = ctypes.sizeof(ThreadEntry)
        more = kernel.Thread32First(snapshot, ctypes.byref(entry))
        while more:
            if entry.owner == pid:
                ids.append(entry.thread)
            more = kernel.Thread32Next(snapshot, ctypes.byref(entry))
    finally:
        kernel.CloseHandle(snapshot)
    threads = {}
    for tid in ids:
        handle = kernel.OpenThread(THREAD_QUERY_LIMITED_INFORMATION, False, tid)
        if not handle:
            continue
        try:
            cycles = ctypes.c_uint64()
            if not kernel.QueryThreadCycleTime(handle, ctypes.byref(cycles)):
                continue
            created, ended, kernel_time, user_time = (ctypes.c_uint64() for _ in range(4))
            kernel.GetThreadTimes(handle, *(ctypes.byref(t) for t in (created, ended, kernel_time, user_time)))
            text = ctypes.c_void_p()
            name = ""
            if kernel.GetThreadDescription(handle, ctypes.byref(text)) >= 0 and text.value:
                name = ctypes.wstring_at(text.value)
                kernel.LocalFree(text)
            threads[tid] = Thread(name, created.value, cycles.value)
        finally:
            kernel.CloseHandle(handle)
    return threads


# What a timing's row says where its system's threads aren't read: Windows' alone are
# (`process_threads`), where `cpu_ms` is the process's cycles too.
NO_THREADS = "each thread's cycles are read on Windows alone"
# The thread the probe runs on, which Rust names nowhere: the first to start of those
# without a name. The others without one are the system's (COM's, the audio engine's
# client side) and quad-snd's, summed.
MAIN_THREAD = "main"
UNNAMED_THREADS = "unnamed"
# The cycles no thread read at the window's end accounts for: the process's less every
# such thread's. Those of threads that ended inside the window, and what ran between
# the reads of the process and of its threads.
UNATTRIBUTED = "unattributed"


def thread_split(before: dict[int, Thread], after: dict[int, Thread], total: float) -> dict[str, float]:
    """Each thread's millions of cycles between two reads of `process_threads`, by its
    name, threads of one name summed, and what none of them accounts for as
    [`UNATTRIBUTED`]: `total`, the process's, less the rest (ticket 3376)."""
    main = min((tid for tid, thread in after.items() if not thread.name), key=lambda tid: after[tid].created, default=None)
    split: dict[str, float] = {}
    for tid, thread in after.items():
        was = before.get(tid)
        # A thread id used again after its first thread ended is another thread.
        ran = thread.cycles - (was.cycles if was is not None and was.created == thread.created else 0)
        name = thread.name or (MAIN_THREAD if tid == main else UNNAMED_THREADS)
        split[name] = split.get(name, 0.0) + ran / 1e6
    split[UNATTRIBUTED] = max(0.0, total - sum(split.values()))
    return split


def thread_table(rows: list[dict[str, object]]) -> list[str]:
    """For each side of a timing's rows, each thread's median millions of cycles and
    its share of the side's median `cpu_ms`, most first (ticket 3376), or why the
    side's rows have none: never a zero for a thread nobody counted."""
    lines = []
    for side in dict.fromkeys(str(row["side"]) for row in rows):
        mine = [row for row in rows if row["side"] == side]
        split = [row["threads"] for row in mine if isinstance(row.get("threads"), dict)]
        if not split:
            said = next((row["threads"] for row in mine if isinstance(row.get("threads"), str)), "nothing said")
            lines.append(f"{side}: no thread's cycles: {said}")
            continue
        total = statistics.median([float(row["metrics"].get("cpu_ms", 0.0)) for row in mine])
        names = sorted({name for one in split for name in one})
        each = {name: statistics.median([one.get(name, 0.0) for one in split]) for name in names}
        lines.append(f"{side}: cpu_ms {total:.1f} over {len(split)} runs")
        for name, cycles in sorted(each.items(), key=lambda item: -item[1]):
            share = cycles / total * 100 if total else 0.0
            lines.append(f"  {name}: {cycles:.1f} ({share:.0f}%)")
    return lines


def process_peak_kib(handle: int) -> float:
    """A Windows process's peak working set, in KiB."""

    class Counters(ctypes.Structure):
        _fields_ = [("cb", ctypes.c_uint32), ("faults", ctypes.c_uint32), ("peak", ctypes.c_size_t), ("rest", ctypes.c_size_t * 7)]

    counters = Counters()
    counters.cb = ctypes.sizeof(Counters)
    ctypes.windll.kernel32.K32GetProcessMemoryInfo(ctypes.c_void_p(handle), ctypes.byref(counters), counters.cb)
    return counters.peak / 1024


@dataclass
class Metered:
    """Plays with the native probe where the probe reads neither its CPU nor its
    memory (Windows, macOS): they are read from here at its `playing` and `played`
    lines, as the browser's are. Each system says how it records and how it reads a
    process's use."""

    probe: Path
    stage: Path
    # How long one play's recordings may keep losing frames.
    patience: Patience = field(default_factory=lambda: Patience(TRIES), kw_only=True)

    def recorder(self, record: Path) -> Recorder | LoopbackRecorder:
        raise NotImplementedError

    def usage(self, process: subprocess.Popen) -> tuple[float, float]:
        """What the process has run for, in this system's measure, and its peak memory in KiB."""
        raise NotImplementedError

    def threads(self, process: subprocess.Popen) -> dict[int, Thread] | None:
        """Each of the process's threads and its cycles, where this system's are read
        (ticket 3376): `None` where they aren't, and `NO_THREADS` says why."""
        return None

    def play(self, order: str, record: Path, perf: dict[str, float] | None = None) -> list[str]:
        # Every recording the loopback lost frames from is made again, and a scenario the
        # output ran late in too, as natively.
        return whole(lambda: self.play_once(order, record, perf, refuse=order.startswith("scenario ")), self.patience)

    def play_once(self, order: str, record: Path, perf: dict[str, float] | None, refuse: bool = False) -> list[str]:
        # Nothing of a refused recording's run is kept.
        if perf is not None:
            perf.clear()
        (self.stage / "probe.txt").write_text(order, encoding="utf-8", newline="\n")
        recorder = self.recorder(record)
        recorder.flowing()
        process = subprocess.Popen([str(self.probe)], cwd=self.stage, stderr=subprocess.PIPE, text=True)
        timer = threading.Timer(TIMEOUT, process.kill)
        timer.start()
        lines = []
        tail = ""
        for raw in process.stderr:
            tail = (tail + raw)[-300:]
            if not raw.startswith(PREFIX):
                continue
            lines.append(raw[len(PREFIX):].rstrip())
            if perf is not None and '"playing"' in raw:
                perf["_cpu"] = self.usage(process)[0]
                if (threads := self.threads(process)) is not None:
                    perf["_threads_at"] = threads
            if perf is not None and '"played"' in raw:
                cpu, peak = self.usage(process)
                perf["cpu_ms"] = cpu - perf["_cpu"]
                perf["peak_kib"] = peak
                before, after = perf.get("_threads_at"), self.threads(process)
                if before is not None and after is not None:
                    perf["_threads"] = thread_split(before, after, perf["cpu_ms"])
        process.wait()
        timer.cancel()
        time.sleep(0.3)
        recorder.stop()
        if refuse:
            refuse_xruns(lines)
        if process.returncode != 0:
            lines.append(json.dumps({"event": "failed", "text": f"exit {process.returncode}: {tail}"}))
        if perf is not None:
            perf["_start"] = recorder.start
        return lines


class Windows(Metered):
    """On Windows: the recorder is the loopback, and `cpu_ms` counts millions of
    cycles: only its ratios are held, and a runner's clock isn't a fixed number."""

    def recorder(self, record: Path) -> LoopbackRecorder:
        return LoopbackRecorder(record)

    def usage(self, process: subprocess.Popen) -> tuple[float, float]:
        handle = int(process._handle)
        return process_cycles(handle) / 1e6, process_peak_kib(handle)

    def threads(self, process: subprocess.Popen) -> dict[int, Thread]:
        return process_threads(process.pid)


# `struct rusage_info_v4`'s numbers after its UUID (`<sys/resource.h>`), in order.
RUSAGE_V4 = (
    "user_time system_time pkg_idle_wkups interrupt_wkups pageins wired_size resident_size phys_footprint "
    "proc_start_abstime proc_exit_abstime child_user_time child_system_time child_pkg_idle_wkups "
    "child_interrupt_wkups child_pageins child_elapsed_abstime diskio_bytesread diskio_byteswritten "
    "cpu_time_qos_default cpu_time_qos_maintenance cpu_time_qos_background cpu_time_qos_utility "
    "cpu_time_qos_legacy cpu_time_qos_user_initiated cpu_time_qos_user_interactive billed_system_time "
    "serviced_system_time logical_writes lifetime_max_phys_footprint instructions cycles billed_energy "
    "serviced_energy interval_max_phys_footprint runnable_time"
).split()


def mac_usage(pid: int) -> tuple[float, float]:
    """A macOS process's CPU time over all its threads, in milliseconds, and its peak
    footprint in KiB: `proc_pid_rusage` (`<libproc.h>`). Its times are the machine's
    ticks, which `mach_timebase_info` makes nanoseconds: not the same thing on Apple
    silicon."""

    class Usage(ctypes.Structure):
        _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(name, ctypes.c_uint64) for name in RUSAGE_V4]

    class Timebase(ctypes.Structure):
        _fields_ = [("numerator", ctypes.c_uint32), ("denominator", ctypes.c_uint32)]

    system = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)
    usage = Usage()
    if system.proc_pid_rusage(ctypes.c_int(pid), ctypes.c_int(4), ctypes.byref(usage)) != 0:
        raise OSError(ctypes.get_errno(), f"proc_pid_rusage of {pid}")
    timebase = Timebase()
    system.mach_timebase_info(ctypes.byref(timebase))
    ticks = usage.user_time + usage.system_time
    return ticks * timebase.numerator / timebase.denominator / 1e6, usage.lifetime_max_phys_footprint / 1024


@dataclass
class Mac(Metered):
    """On macOS: the recorder is the loopback device's input (`mac-record.m`), and
    `cpu_ms` is milliseconds of every thread's time. A scenario's or a timing's recording
    with a cycle the system played a period late in it is recorded again (`replayed`),
    and so is one with whole cycles it played nothing in (`dropped`)."""

    tool: Path = Path("mac-record")
    # Bursts of the machine's stops are waited out (ticket 4045), on the ledger of the
    # job whose folder it plays in (ticket 4228).
    patience: Patience = field(default=None, kw_only=True)  # type: ignore[assignment]

    def __post_init__(self) -> None:
        if self.patience is None:
            self.patience = mac_patience(self.stage)

    def recorder(self, record: Path) -> DeviceRecorder:
        return DeviceRecorder(self.tool, record)

    def play_once(self, order: str, record: Path, perf: dict[str, float] | None, refuse: bool = False) -> list[str]:
        lines = super().play_once(order, record, perf, refuse)
        # A timing's too: a copy is never the backend's sound, and a gap beside it isn't
        # its own. A backend late in every recording still fails, in each of them.
        if order.startswith(("scenario ", "perf ")) and (copies := replayed(record)):
            where = ", ".join(f"{frames} frames at frame {at}" for at, frames in copies[:5])
            raise LostFrames(f"the system played a cycle again a period late ({where})")
        # Whole cycles of nothing amid sound that the output didn't say were its own:
        # the system's, as the in-house output showed in calibration run 47066589433,
        # and quad-snd can say none.
        owned = output_owns(lines)
        if order.startswith(("scenario ", "perf ")) and not owned and (gaps := dropped(record)):
            where = ", ".join(f"{frames} frames at frame {at}" for at, frames in gaps[:5])
            raise LostFrames(f"the system played nothing for whole cycles ({where})")
        # A timing's nothing from a cycle's edge, which its continuous sound never has:
        # the system ran the playing process's I/O late (ticket 3363).
        if order.startswith("perf ") and not owned and (gaps := skipped(record, markers=markers_played(lines))):
            where = ", ".join(f"{frames} frames at frame {at}" for at, frames in gaps[:5])
            raise LostFrames(f"the system played nothing from a cycle's edge ({where})")
        return lines

    def usage(self, process: subprocess.Popen) -> tuple[float, float]:
        return mac_usage(process.pid)


def chrome_processes() -> list[int]:
    """The browser's processes, by their name and being below this one."""
    parents: dict[int, int] = {}
    names: dict[int, str] = {}
    for stat in Path("/proc").glob("[0-9]*/stat"):
        with contextlib.suppress(OSError, IndexError):
            text = stat.read_text(encoding="utf-8", errors="replace")
            pid = int(stat.parent.name)
            names[pid] = text[text.index("(") + 1 : text.rindex(")")]
            parents[pid] = int(text[text.rindex(")") + 2 :].split()[1])

    def below(pid: int) -> bool:
        while pid in parents:
            if pid == os.getpid():
                return True
            pid = parents[pid]
        return False

    return [pid for pid, name in names.items() if "chrome" in name and below(pid)]


def chrome_cpu_ms() -> float:
    """What the browser's processes have run for: every thread of each."""
    total = 0
    for pid in chrome_processes():
        with contextlib.suppress(OSError, IndexError, ValueError):
            text = Path(f"/proc/{pid}/stat").read_text(encoding="utf-8", errors="replace")
            fields = text[text.rindex(")") + 2 :].split()
            total += int(fields[11]) + int(fields[12])
    return total * 1000 / os.sysconf("SC_CLK_TCK")


class PeakSampler:
    """The largest of `read()`, taken every `every` seconds on a thread of its own from
    `start` to `stop` (ticket 3942): the browser's memory is one reading of its
    processes, not a peak the system keeps, and a spike freed before the end of
    playback would be missed by one reading at its end."""

    def __init__(self, read: Callable[[], float], every: float = 0.02) -> None:
        self.read = read
        self.every = every
        self.peak = 0.0
        self.stopped = threading.Event()
        self.thread = threading.Thread(target=self.sample, daemon=True)

    def start(self) -> PeakSampler:
        self.peak = self.read()
        self.thread.start()
        return self

    def sample(self) -> None:
        while not self.stopped.wait(self.every):
            self.peak = max(self.peak, self.read())

    def stop(self) -> float:
        """The largest reading, the one at the stop among them."""
        if not self.stopped.is_set():
            self.stopped.set()
            self.thread.join(10)
            self.peak = max(self.peak, self.read())
        return self.peak


def chrome_kib() -> float:
    """The browser's processes' resident memory now, summed, in KiB."""
    total = 0.0
    for pid in chrome_processes():
        with contextlib.suppress(OSError, IndexError, ValueError, StopIteration):
            status = Path(f"/proc/{pid}/status").read_text(encoding="utf-8")
            total += float(next(l for l in status.splitlines() if l.startswith("VmRSS:")).split()[1])
    return total


@dataclass
class Browser:
    """Plays with the web build in a real Chromium on the real loader."""

    stage: Path
    target: Sink
    browser: object = None
    server: object = None
    playwright: object = None
    version: str = field(default="")

    def open(self, beside: Browser | None = None) -> None:
        """Serves its page, in a browser of its own, or in `beside`'s: Playwright's
        API starts once in a thread."""
        sys.path.insert(0, str(TOOL.parent / "web-check"))
        from check import serve
        from playwright.sync_api import sync_playwright

        self.server = serve(self.stage)
        if beside is not None:
            self.browser = beside.browser
            self.version = beside.version
            return
        self.playwright = sync_playwright().start()
        self.browser = self.playwright.chromium.launch(
            channel="chromium",
            args=CHROMIUM_ARGS,
            # Playwright mutes it; without this nothing reaches the sink.
            ignore_default_args=["--mute-audio"],
            env=self.target.env,
        )
        self.version = self.browser.version

    def close(self) -> None:
        if self.server is not None:
            self.server.shutdown()
        if self.playwright is not None:
            self.browser.close()
            self.playwright.stop()

    def play(self, order: str, record: Path, perf: dict[str, float] | None = None) -> list[str]:
        (self.stage / "probe.txt").write_text(order, encoding="utf-8", newline="\n")
        lines: list[str] = []
        recorder = Recorder(self.target, record)
        recorder.flowing()
        page = self.browser.new_page(viewport={"width": 320, "height": 240})
        # The memory is sampled while the workload plays, and its largest is the peak.
        sampler: list[PeakSampler] = []

        def on_console(message: object) -> None:
            if PREFIX not in message.text:
                return
            line = message.text[message.text.index(PREFIX) + len(PREFIX) :]
            lines.append(line)
            if perf is not None and '"playing"' in line:
                perf["_cpu"] = chrome_cpu_ms()
                sampler.append(PeakSampler(chrome_kib).start())
            if perf is not None and '"played"' in line and sampler:
                perf["cpu_ms"] = chrome_cpu_ms() - perf["_cpu"]
                perf["peak_kib"] = sampler[-1].stop()

        page.on("console", on_console)
        page.on("pageerror", lambda error: lines.append(json.dumps({"event": "failed", "text": str(error)[:200]})))
        host, port = self.server.server_address[:2]
        page.goto(f"http://{host}:{port}/index.html", wait_until="load")
        clicked = False
        deadline = time.monotonic() + TIMEOUT
        while time.monotonic() < deadline:
            if not clicked and any('"ready"' in line for line in lines):
                # The gesture the browser asks for, held across a frame.
                page.mouse.move(100, 100)
                page.mouse.down()
                page.wait_for_timeout(100)
                page.mouse.up()
                clicked = True
            if any('"done"' in line for line in lines):
                break
            page.wait_for_timeout(10)
        page.wait_for_timeout(300)
        page.close()
        recorder.stop()
        # A workload that never said `played` leaves no thread sampling.
        for each in sampler:
            each.stop()
        if not any('"done"' in line for line in lines):
            lines.append(json.dumps({"event": "failed", "text": f"no done in {TIMEOUT} seconds"}))
        if perf is not None:
            perf["_start"] = recorder.start
        return lines


def write_run(player: Native | Metered | Browser, run: Path, backend: str) -> None:
    """Every scenario once, after one thrown away: a cold process isn't what is measured."""
    run.mkdir(parents=True, exist_ok=True)
    player.play("scenario onset\n", run / "warmup.pcm")
    (run / "warmup.pcm").unlink()
    for name in scenario_names(backend):
        perf: dict[str, float] = {}
        lines = player.play(f"scenario {name}\n", run / f"{name}.pcm", perf)
        # When the recording's first frame was heard: the wall clock of its steps'.
        lines.append(json.dumps({"event": "recording", "start": perf["_start"]}))
        (run / f"{name}.jsonl").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8", newline="\n")
        # A scenario that failed is the gate's to say; one that stalled is said here too.
        with contextlib.suppress(ValueError):
            stalled = stalls_said(read_probe(lines)[2])
            if stalled:
                print(f"{run.name} {name}: {stalled}", file=sys.stderr, flush=True)


def first_loud(samples: array.array, frame: int) -> int | None:
    """The first frame from `frame` on that holds a sample past `LOUD`, in either channel."""
    return next((i // 2 for i in range(frame * 2, len(samples)) if abs(samples[i]) > LOUD), None)


def marker_onsets(samples: array.array, start: float, walls: list[float]) -> list[int] | None:
    """Where each of the timed workload's markers starts in the recording, in frames
    (ticket 4227). It plays them one after another, each from the step at its `wall`,
    and each sounds out before the next begins: an onset is the first sound past the
    marker before and its sound. `None` when a marker went unheard: one missing, or a
    sound further from its step than `MARKER_EARLY` before it or `MARKER_APART` after,
    which a heard marker never is. The recording started at `start`, on the steps'
    clock."""
    onsets: list[int] = []
    frame = 0
    for wall in walls:
        onset = first_loud(samples, frame)
        if onset is None or not -MARKER_EARLY <= start + onset / RATE - wall < MARKER_APART:
            return None
        onsets.append(onset)
        frame = onset + MARKER_FRAMES + MARKER_TAIL
    return onsets


def sound_facts(pcm: Path, start: float, walls: list[float]) -> tuple[dict[str, float], list[float]]:
    """The latency and the gaps a run's recording shows, and each marker's latency in
    milliseconds. `walls` are the steps that played the probe's markers: a run's
    `latency_ms` is the mean of their latencies, whose moments fall all over the
    output's period, so it is what a game hears on average rather than one moment's
    wait (ticket 4227). A recording with no sound, or a marker unheard, is an underrun."""
    samples = array.array("h")
    samples.frombytes(pcm.read_bytes()[: pcm.stat().st_size // 2 * 2])
    if sys.byteorder == "big":
        samples.byteswap()
    onsets = marker_onsets(samples, start, walls) if walls else [first_loud(samples, 0)]
    if onsets is None or onsets[-1] is None:
        return {"underruns": 1.0}, []
    latencies = [(start + onset / RATE - wall) * 1000 for onset, wall in zip(onsets, walls)]
    facts: dict[str, float] = {}
    if latencies:
        facts["latency_ms"] = statistics.fmean(latencies)
    # From after the last marker and its gap: everything plays until the end.
    window = everything_plays(onsets[-1])
    gaps = 0
    quiet = 0
    for frame in range(window.start, min(window.stop, len(samples) // 2)):
        if abs(samples[frame * 2]) <= QUIET and abs(samples[frame * 2 + 1]) <= QUIET:
            quiet += 1
            gaps += quiet == GAP_FRAMES
        else:
            quiet = 0
    facts["underruns"] = float(gaps)
    return facts, latencies


def output_path(metrics: dict[str, float]) -> dict[str, float]:
    """The markers' way through the output, `path_ms`: their latency less the time
    their plays waited for the callbacks that took them (`taken_ms`, said by the
    in-house probe natively), both the markers' mean. That wait is anywhere in the
    output's period, as a play's moment falls (ticket 3385); the path is the output's
    buffer and the system's own, which a change to the sound's timing moves and a
    play's moment never does."""
    if "latency_ms" in metrics and "taken_ms" in metrics:
        return {"path_ms": metrics["latency_ms"] - metrics["taken_ms"]}
    return {}


def one_perf(player: Native | Metered | Browser, base: Path, side: str, pair: int, burn: int) -> dict[str, object]:
    perf: dict[str, float] = {}
    # The last of each side stays, to look at.
    record = base / f"perf-{side}.pcm"
    lines = player.play(f"perf {burn}\n", record, perf)
    try:
        metrics, steps, tracks = read_probe(lines)
    except ValueError as failed:
        raise SystemExit(f"the perf run failed: {failed}") from None
    metrics.update({k: v for k, v in perf.items() if not k.startswith("_")})
    facts, latencies = sound_facts(record, perf["_start"], [step["wall"] for step in steps])
    metrics.update(facts)
    metrics.update(output_path(metrics))
    stalled = stalls_said(tracks)
    if metrics["underruns"] or stalled:
        dry = metrics.get("dry_callbacks")
        whose = "" if dry is None else f"; the output's buffer ran dry {dry:.0f} times"
        # What else it said, to tell the system's lateness from its own (ticket 3363).
        whose += f"; {metrics['silent_callbacks']:.0f} callbacks silent" if metrics.get("silent_callbacks") else ""
        whose += f"; its device ran late {metrics['xruns']:.0f} times" if metrics.get("xruns") else ""
        whose += f"; its slowest callback ran {metrics['took_most_ms']:.2f} ms" if "took_most_ms" in metrics else ""
        whose += f"; {stalled}" if stalled else ""
        print(f"{record.name} (pair {pair}): {metrics['underruns']:.0f} gaps{whose}", file=sys.stderr, flush=True)
    # One with a gap stays too, to find whose it is (ticket 3360).
    if metrics["underruns"]:
        shutil.copy(record, base / f"perf-{side}-{pair}-gap.pcm")
    row: dict[str, object] = {"side": side, "pair": pair, "metrics": metrics}
    # Each marker's moment, latency and wait, which the run's are the mean of (ticket 4227).
    if latencies:
        row["markers"] = markers_said(steps, latencies)
    # Each thread's share of `cpu_ms`, or why there is none (ticket 3376).
    split = perf.get("_threads")
    row["threads"] = split if isinstance(split, dict) else NO_THREADS
    if tracks is not None:
        row["streams"] = tracks
    # The music its backend decoded before the window, which `old-new` charges it.
    if ahead := decoded_ahead(lines):
        row["decoded_ahead"] = ahead
    return row


# The name `cpu_ms`'s charge for music decoded before the window has among a row's
# threads, so that the log's shares sum to what is held (ticket 3377).
CHARGED = "music-load, before the window"


def decoded_ahead(lines: list[str]) -> list[dict[str, object]]:
    """The tracks a run's backend decoded whole before the window, as the probe timed
    one more decode of each after it (ticket 3377): quad-snd natively, which loads
    each track whole on a `music-load` thread. Each says what the decode ran for on
    its own thread, in `cpu_ms`'s unit, the track's length and the window's, both in
    milliseconds. None from a backend that decodes as it plays."""
    events = (json.loads(line) for line in lines)
    return [event for event in events if event["event"] == "decoded_ahead"]


def charge_decoding(row: dict[str, object]) -> dict[str, object]:
    """`row` with its `cpu_ms` charged the music its backend decoded before the window
    (ticket 3377): of each track's whole decode, the share the window played, its
    length over the track's. A stream decodes a looped track again each time round,
    so a window longer than a track is charged more than one decode. What the window
    itself ran stays as `window_cpu_ms`, each track's charge as `charged`, and the
    charge joins the row's threads as [`CHARGED`]. A row that decoded nothing ahead,
    the in-house backend's, which decodes inside the window, is left as it is."""
    ahead = row.get("decoded_ahead")
    if not ahead:
        return row
    charged = {
        str(track["cue"]): float(track["cpu_ms"]) * float(track["window_ms"]) / float(track["length_ms"])
        for track in ahead
    }
    charge = sum(charged.values())
    metrics = row["metrics"]
    row["window_cpu_ms"] = metrics["cpu_ms"]
    metrics["cpu_ms"] = metrics["cpu_ms"] + charge
    row["charged"] = charged
    if isinstance(row.get("threads"), dict):
        row["threads"][CHARGED] = charge
    return row


def markers_said(steps: list[dict[str, float]], latencies: list[float]) -> list[dict[str, float]]:
    """Each marker of a timed run, for its row (ticket 4227): its moment after the first
    could play (`at`, in milliseconds), its latency, and how long its play waited for
    the callback where the probe says (`taken_ms`), so that a calibration sees the
    waits fall all over the output's period."""
    said = []
    for step, latency in zip(steps, latencies):
        marker = {"at": float(step.get("at", 0.0)), "latency_ms": round(latency, 3)}
        if "taken_ms" in step:
            marker["taken_ms"] = float(step["taken_ms"])
        said.append(marker)
    return said


def read_probe(lines: list[str]) -> tuple[dict[str, float], list[dict[str, float]], list[dict[str, object]] | None]:
    """A run's metrics from the probe's lines, its steps (each its `wall` clock, its
    moment `at` and, where the probe says it, its play's wait for the callback,
    `taken_ms`), and the tracks the in-house feeder fed (`None` where nothing counts
    them). The timed workload's steps are its markers (ticket 4227): where each says
    its wait, `taken_ms` is their mean, as the run's latency is. Beside a gap,
    the output's dry callbacks (ticket 3089) and the tracks' stalled frames (ticket
    3320) say whose it is: `stalled_frames` is their sum, and `lowest_margin` the
    fewest frames any ring held when the worker came round. So do the output's
    callbacks silent for the lock, its device's overloads and its slowest callback
    (`silent_callbacks`, `xruns`, `took_most_ms`, ticket 3363). A failed run is a
    `ValueError`."""
    metrics: dict[str, float] = {}
    steps: list[dict[str, float]] = []
    tracks = None
    for line in lines:
        event = json.loads(line)
        if event["event"] == "perf":
            metrics[event["metric"]] = event["value"]
        if event["event"] == "step":
            steps.append({key: event[key] for key in ("at", "wall", "taken_ms") if key in event})
        if event["event"] == "output":
            for said in ("dry_callbacks", "silent_callbacks", "xruns", "took_most_ms"):
                if said in event:
                    metrics[said] = float(event[said])
        if event["event"] == "streams":
            tracks = event["tracks"]
            metrics["stalled_frames"] = float(sum(track["stalled"] for track in tracks))
            margins = [track["lowest"] for track in tracks if track["lowest"] is not None]
            if margins:
                metrics["lowest_margin"] = float(min(margins))
        if event["event"] == "failed":
            raise ValueError(line)
    taken = [step["taken_ms"] for step in steps if "taken_ms" in step]
    if steps and len(taken) == len(steps):
        metrics["taken_ms"] = statistics.fmean(taken)
    return metrics, steps, tracks


def stalls_said(tracks: list[dict[str, object]] | None) -> str:
    """The tracks that stalled and by how many frames, or nothing."""
    stalled = [f"{track['track']} stalled {track['stalled']} frames" for track in tracks or [] if track["stalled"]]
    return "the feeder fell behind: " + ", ".join(stalled) if stalled else ""


def one_reference(player: Native | Metered | Browser, base: Path, pair: int) -> dict[str, object]:
    """One run of the reference workload (`reference` in the probe, ticket 3942): the
    CPU of a fixed mix no sound ticket changes, read as `one_perf` reads the timed
    workload's, which `own:cpu_ms` is a ratio to. It plays nothing, so it has no
    latency and no gaps."""
    perf: dict[str, float] = {}
    lines = player.play("reference\n", base / "perf-reference.pcm", perf)
    try:
        metrics, _, _ = read_probe(lines)
    except ValueError as failed:
        raise SystemExit(f"the reference run failed: {failed}") from None
    metrics.update({k: v for k, v in perf.items() if not k.startswith("_")})
    return {"side": "reference", "pair": pair, "metrics": metrics}


# The files `--perf-only` writes again, each through `timings` (ticket 4229).
TIMINGS = ("perf.jsonl", "old-new.jsonl", "decoders.jsonl", "mixer.jsonl")


@contextlib.contextmanager
def timings(base: Path, name: str) -> Iterator[TextIO]:
    """`base/name` for writing, kept whole and beside every earlier attempt (ticket
    4229). The rows go to `<stem>-partial.jsonl` first, line by line, so a run that
    dies leaves what it measured; once whole, the earlier file, if any, moves aside as
    `<stem>-attempt-N.jsonl`, N the first number free, and the new one takes its
    name. The gate reads only `name`, never an attempt's or a partial file."""
    if name not in TIMINGS:
        raise ValueError(f"{name} is not one of the timing files {TIMINGS}")
    final = base / name
    partial = final.with_name(f"{final.stem}-partial{final.suffix}")
    with partial.open("w", encoding="utf-8", newline="\n") as out:
        yield out
    if final.exists():
        number = 1
        while (aside := final.with_name(f"{final.stem}-attempt-{number}{final.suffix}")).exists():
            number += 1
        final.rename(aside)
    partial.replace(final)


def write_perf(player: Native | Metered | Browser, base: Path, reference: bool = False) -> None:
    """Warm up, then pairs in turn, a, b, b, a: drift falls on neither, and neither
    side lines up with every other run. The slowed runs come after, so they can't.
    With `reference` (the in-house rows, ticket 3942), one run of the reference
    workload between each pair's two sides, its side `reference`, so that it and both
    sides share the same moment of the runner."""
    for _ in range(WARMUP):
        one_perf(player, base, "warmup", -1, 0)
    if reference:
        one_reference(player, base, -1)
    with timings(base, "perf.jsonl") as out:
        for pair in range(PAIRS):
            first, second = ("a", "b") if pair % 2 == 0 else ("b", "a")
            out.write(json.dumps(one_perf(player, base, first, pair, 0)) + "\n")
            if reference:
                out.write(json.dumps(one_reference(player, base, pair)) + "\n")
            out.write(json.dumps(one_perf(player, base, second, pair, 0)) + "\n")
            out.flush()
        for pair in range(PAIRS):
            out.write(json.dumps(one_perf(player, base, "burn", pair, BURN)) + "\n")
            out.flush()


def write_old_new(old: Native | Metered | Browser, new: Native | Metered | Browser, base: Path) -> None:
    """The old backend against the new, the same workload in turn, a, b, b, a, each
    side's `cpu_ms` charged the music it decoded before the window (ticket 3377):
    quad-snd's natively, as the in-house backend decodes its own inside it."""
    for _ in range(WARMUP):
        one_perf(new, base, "warmup", -1, 0)
    rows: list[dict[str, object]] = []
    with timings(base, "old-new.jsonl") as out:
        for pair in range(PAIRS):
            sides = (("old", old), ("new", new))
            for side, player in sides if pair % 2 == 0 else reversed(sides):
                row = charge_decoding(one_perf(player, base, side, pair, 0))
                rows.append(row)
                out.write(json.dumps(row) + "\n")
                out.flush()
    # Where each side's cycles go, for the log (ticket 3376).
    for line in thread_table(rows):
        print(f"{base.name} old-new threads: {line}", file=sys.stderr, flush=True)


def write_decoders(player: Native | Metered | Browser, base: Path) -> None:
    """The old path's whole decodes against `shuyi-sound`'s, a process per pair, each
    swapping which side goes first. The recording says nothing here."""
    record = base / "decoders.pcm"
    for pair in range(WARMUP):
        player.play(f"decoders {pair}\n", record)
    with timings(base, "decoders.jsonl") as out:
        for pair in range(PAIRS):
            for line in player.play(f"decoders {pair}\n", record):
                event = json.loads(line)
                if event["event"] == "failed":
                    raise SystemExit(f"the decoder run failed: {line}")
                if event["event"] == "decode":
                    out.write(line + "\n")
                    out.flush()
    record.unlink()


def write_mixer(player: Native | Metered | Browser, base: Path) -> None:
    """The mixer's offline render, a process per pair: nothing old to compare with,
    so the gate reads its share of the sound's length. The recording says nothing."""
    record = base / "mixer.pcm"
    for pair in range(WARMUP):
        player.play(f"mixer {pair}\n", record)
    with timings(base, "mixer.jsonl") as out:
        for pair in range(PAIRS):
            for line in player.play(f"mixer {pair}\n", record):
                event = json.loads(line)
                if event["event"] == "failed":
                    raise SystemExit(f"the mixer run failed: {line}")
                if event["event"] == "mix":
                    out.write(line + "\n")
                    out.flush()
    record.unlink()


def recorded(args: argparse.Namespace, platform: str) -> Path:
    """A platform's folder: emptied first, unless only its timings are measured again."""
    base = args.dir / platform
    if not args.perf_only:
        shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True, exist_ok=True)
    return base


def write_backends(args: argparse.Namespace, old: Native | Metered | None, new: Native | Metered | None, platforms: tuple[str, str]) -> None:
    """quad-snd's recordings, timings, decodes and mixes on one system, then with
    `--new-probe` the in-house backend's recordings and timings and the two in turn
    (tickets 3031, 3032), as `--only` and `--perf-only` say. With no old probe (ticket
    3994) the in-house backend's decodes and mixes are its own folder's, and there is
    nothing to take turns with."""
    for player, platform, backend, probe in ((old, platforms[0], "quad-snd", args.probe), (new, platforms[1], "in-house", args.new_probe)):
        if player is None or args.only not in (None, platform):
            continue
        base = recorded(args, platform)
        for number in range(0 if args.perf_only else RUNS):
            run = base / f"run-{number}"
            write_run(player, run, backend)
            write_meta(run, args.revision, backend, {"probe_bytes": probe.stat().st_size, "build_seconds": args.build_seconds})
        write_perf(player, base, reference=player is new)
        if player is new and old is not None:
            write_old_new(old, new, base)
        else:
            write_decoders(player, base)
            write_mixer(player, base)


def native(args: argparse.Namespace) -> int:
    """quad-snd on the null sink, and with `--new-probe` the in-house backend beside it
    (ticket 3032): the same scenarios, its own timings, and the two in turn. Either may
    be recorded alone (ticket 3994)."""
    shutil.copy(TOOL / "scenarios.ron", args.dir / "scenarios.ron")
    with sink() as target:
        old = Native(args.probe.resolve(), args.dir.resolve(), target) if args.probe else None
        new = Native(args.new_probe.resolve(), args.dir.resolve(), target, IN_HOUSE_WITHOUT, IN_HOUSE_WITH) if args.new_probe else None
        write_backends(args, old, new, ("linux-native", "linux-in-house"))
        if new is not None and args.only is None and not args.perf_only:
            write_pulse_latency(new, target, args.dir / "linux-in-house")
        if new is not None and args.only is None and args.take_device:
            write_native_device_loss(new, target, args.dir / "linux-in-house")
    return 0


def heard_ms(pcm: Path) -> float:
    """How long a recording sounds, in milliseconds: its frames above `QUIET` on
    either channel."""
    samples = array.array("h")
    samples.frombytes(pcm.read_bytes()[: pcm.stat().st_size // 4 * 4])
    if sys.byteorder == "big":
        samples.byteswap()
    loud = sum(1 for i in range(0, len(samples), 2) if abs(samples[i]) > QUIET or abs(samples[i + 1]) > QUIET)
    return loud / RATE * 1000


def pulse_latency_row(latency_ms: int, pcm: Path, lines: list[str]) -> dict[str, object]:
    """What the `pulse-latency` cell reads of one play: how long it was heard, and what
    the output said it went through, its reason for silence among it."""
    row: dict[str, object] = {"latency_ms": latency_ms, "heard_ms": heard_ms(pcm)}
    for line in lines:
        event = json.loads(line)
        if event["event"] in ("output", "failed"):
            row[event["event"]] = event
    return row


def write_pulse_latency(new: Native, target: Sink, base: Path) -> None:
    """The in-house probe under each of `PULSE_LATENCIES`, which a player sets by hand
    (ticket 3350): `onset` recorded on the sink, how long it was heard and what the
    output said, in `pulse-latency.jsonl`. The gate holds each to being heard, or to
    the output saying why it isn't: never silent with nothing said."""
    with (base / "pulse-latency.jsonl").open("w", encoding="utf-8", newline="\n") as out:
        for latency in PULSE_LATENCIES:
            player = Native(new.probe, new.stage, target, (), {**new.added, "PULSE_LATENCY_MSEC": str(latency)})
            record = base / f"pulse-latency-{latency}.pcm"
            lines = player.play_once("scenario onset\n", record, None, refuse=False)
            row = pulse_latency_row(latency, record, lines)
            print(f"PULSE_LATENCY_MSEC={latency}: {row}", file=sys.stderr, flush=True)
            out.write(json.dumps(row) + "\n")
            out.flush()


def write_native_device_loss(player: Native, target: Sink, base: Path) -> None:
    """`write_device_loss` on Linux: the server ends the probe's stream while it plays
    (its `kill-sink-input`, through its command-line protocol on a socket of this
    scenario's: `pactl` has no such command), as it does a stream whose card is gone, and the backend
    must see the loss and build its stream again; the time is from the loss to the
    sound heard again, on a recording of the sink that has run since before it.

    Not a sink taken away: PulseAudio moves a stream to another sink itself when its
    own goes, so the backend never sees a loss, and with no other sink there a sink
    made anew renders its first block, about 2 seconds, before its monitor gives
    anything, so a recording started then can't see what the backend took. The gate
    refuses a report whose recording didn't run before the loss (`lead_ms`) or whose
    backend never built its stream again (`output.rebuilds`). What goes wrong is in
    the report, which the gate fails: evidence missing is never a pass."""

    def pactl(*words: str) -> str:
        ran = subprocess.run(["pactl", *words], env=target.env, capture_output=True, text=True, check=False)
        if ran.returncode != 0:
            raise RuntimeError(f"pactl {' '.join(words)}: {ran.stderr.strip()[-300:]}")
        return ran.stdout

    cli = Path(target.env["PULSE_RUNTIME_PATH"]) / "device-loss-cli"

    def server(command: str) -> str:
        """One command of the server's own command line, and what it said."""
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as line:
            line.settimeout(5)
            line.connect(str(cli))
            # The end of what is sent ends the session: the command line's own
            # `exit` would stop the server.
            line.sendall(f"{command}\n".encode())
            line.shutdown(socket.SHUT_WR)
            said = b""
            while block := line.recv(4096):
                said += block
        return said.decode(errors="replace")

    (player.stage / "probe.txt").write_text("scenario device_loss\n", encoding="utf-8", newline="\n")
    report: dict[str, object] = {"clock": "recording"}
    chunks: list[bytes] = []
    recording = process = cli_module = None
    try:
        cli_module = pactl("load-module", "module-cli-protocol-unix", f"socket={cli}").strip()
        recording = subprocess.Popen(RECORD, env=target.env, stdout=subprocess.PIPE)
        out = recording.stdout
        assert out is not None

        # A thread of its own reads the recording, so that nothing here waits on a
        # read past its deadline; it ends when the recorder does, in `finally`.
        def read() -> None:
            while block := os.read(out.fileno(), 4096):
                chunks.append(block)

        threading.Thread(target=read, daemon=True).start()
        process = subprocess.Popen([str(player.probe)], cwd=player.stage, env=player.env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        time.sleep(2.5)
        # Only the probe plays: the recorders are the sink's monitor's.
        inputs = [line.split("\t")[0] for line in pactl("list", "short", "sink-inputs").splitlines() if line.strip()]
        if not inputs:
            raise RuntimeError("no stream of the probe's to end")
        for index in inputs:
            said = server(f"kill-sink-input {index}")
        lost = time.monotonic()
        # The frames the sink had rendered by the loss, less the recorder's latency,
        # taken at once: counting from a little early only makes the time longer,
        # and anything done before this would make it shorter.
        taken = len(chunks)
        before = b"".join(chunks[:taken])
        at = len(before) // 4
        report["lead_ms"] = at / RATE * 1000
        pending = bytearray(before[at * 4 :])
        left = [line.split("\t")[0] for line in pactl("list", "short", "sink-inputs").splitlines() if line.strip()]
        if any(index in left for index in inputs):
            raise RuntimeError(f"the server didn't end the probe's stream: {said.strip()[-300:]}")
        heard_after(chunks, taken, pending, lost, report)
        report["still_running"] = process.poll() is None
    except (OSError, RuntimeError) as error:
        report["error"] = str(error)
    finally:
        if recording is not None:
            recording.terminate()
            recording.wait(10)
        # The scenario plays on to its end, and the output says what it went through.
        if process is not None:
            try:
                _, said = process.communicate(timeout=TIMEOUT)
            except subprocess.TimeoutExpired:
                process.kill()
                _, said = process.communicate()
            for line in said.splitlines():
                if line.startswith(PREFIX) and '"output"' in line:
                    report["output"] = json.loads(line[len(PREFIX):])
        if cli_module:
            with contextlib.suppress(RuntimeError):
                pactl("unload-module", cli_module)
    (base / "device-loss.json").write_text(json.dumps(report) + "\n", encoding="utf-8", newline="\n")


def heard_after(chunks: list[bytes], taken: int, pending: bytearray, moment: float, report: dict[str, object]) -> None:
    """When a recording that ran before `moment` (the monotonic clock's) is heard again
    after it, into `report`: the first run of `GAP` silent frames after it (what the
    device held of the stream before plays out first), then the first sound. Read as
    it arrives, frame by frame from `moment`: `chunks` from `taken` on, `pending` the
    bytes of them already past it. `heard_ms` is on the recording's clock, `wall_ms`
    the wall clock's when it was seen; never heard in 8 seconds is `None`."""
    heard = None
    frame = 0
    run = 0
    gap = False
    while heard is None and time.monotonic() < moment + 8:
        time.sleep(0.01)
        new = chunks[taken:]
        taken += len(new)
        pending += b"".join(new)
        whole = len(pending) // 4 * 4
        samples = array.array("h")
        samples.frombytes(bytes(pending[:whole]))
        del pending[:whole]
        for i in range(0, len(samples), 2):
            loud = samples[i] != 0 or samples[i + 1] != 0
            if not gap:
                run = 0 if loud else run + 1
                gap = run >= GAP
            elif loud:
                heard = frame / RATE
                report["wall_ms"] = (time.monotonic() - moment) * 1000
                break
            frame += 1
    report["heard_ms"] = None if heard is None else heard * 1000


def write_device_loss(player: Windows, base: Path) -> None:
    """Takes the render endpoint away while the probe plays, gives it back, and writes
    how long the sound takes to be heard from when an endpoint is there again: what a
    player has of unplugging headphones, on a machine with one device. Recording stops
    with the endpoint, so it starts again. Whatever goes wrong is in the report, which
    the gate fails: evidence missing is never a pass."""
    import wasapi

    def powershell(command: str) -> str:
        ran = subprocess.run(["pwsh", "-NoProfile", "-Command", command], capture_output=True, text=True, check=False)
        if ran.returncode != 0:
            raise RuntimeError(f"{command}: {ran.stderr.strip()[-300:]}")
        return ran.stdout.strip()

    (player.stage / "probe.txt").write_text("scenario device_loss\n", encoding="utf-8", newline="\n")
    report: dict[str, object] = {"clock": "wall"}
    process = subprocess.Popen([str(player.probe)], cwd=player.stage, stderr=subprocess.DEVNULL)
    try:
        endpoint = powershell("(Get-PnpDevice -Class AudioEndpoint -Status OK | Select-Object -First 1).InstanceId")
        report["endpoint"] = endpoint
        time.sleep(2.5)
        powershell(f"Disable-PnpDevice -InstanceId '{endpoint}' -Confirm:$false")
        time.sleep(1.5)
        report["still_running"] = process.poll() is None
        powershell(f"Enable-PnpDevice -InstanceId '{endpoint}' -Confirm:$false")
        deadline = time.monotonic() + 20
        while True:
            with contextlib.suppress(OSError):
                wasapi.default_endpoint()
                break
            if time.monotonic() > deadline:
                raise RuntimeError("no render endpoint came back")
            time.sleep(0.02)
        back = time.monotonic()
        recording = wasapi.Loopback(base / "device-loss.pcm")
        heard = None
        while heard is None and time.monotonic() < back + 5:
            time.sleep(0.01)
            if any(any(chunk) for chunk in list(recording.chunks)):
                heard = time.monotonic() - back
        recording.stop()
        report["heard_ms"] = None if heard is None else heard * 1000
    except (OSError, RuntimeError, SystemExit) as error:
        report["error"] = str(error)
    finally:
        process.kill()
        process.wait()
    (base / "device-loss.json").write_text(json.dumps(report) + "\n", encoding="utf-8", newline="\n")


# How long the endpoint move may take before it is called stuck, in seconds (ticket
# 4009): its step takes 16 in CI, and the step's own `timeout-minutes` is past this.
MOVE_BOUND_S = 120


def free_mib() -> float | None:
    """The physical memory free now, in MiB, where Windows says it, or None."""
    if sys.platform != "win32":
        return None

    class Status(ctypes.Structure):
        _fields_ = [("length", ctypes.c_uint32), ("load", ctypes.c_uint32), ("total", ctypes.c_uint64), ("free", ctypes.c_uint64), ("rest", ctypes.c_uint64 * 5)]

    status = Status()
    status.length = ctypes.sizeof(Status)
    if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
        return None
    return status.free / (1024 * 1024)


class Watchdog:
    """Fails a run stuck in a wait (ticket 4009). `at` names what the run waits for
    next; past `bound` seconds from the start it prints that wait and every thread's
    stack, then ends the process with 1, as a call stuck in COM or the kernel can't be
    interrupted. `at(..., notice=True)` also writes a `::notice::`, which the runner
    sends to GitHub as the step runs: of all it prints, only that outlives a runner
    that dies mid-step, which the log, uploaded at the step's end, doesn't."""

    def __init__(self, bound: float, out: object = None, end: Callable[[int], object] = os._exit) -> None:
        self.bound = bound
        self.out = out
        self.end = end
        self.waiting = "the start"
        self.started = time.monotonic()
        self.done = threading.Event()
        self.thread = threading.Thread(target=self.watch, daemon=True)

    def __enter__(self) -> Watchdog:
        self.thread.start()
        return self

    def __exit__(self, *_: object) -> None:
        self.done.set()
        self.thread.join(5)

    def stream(self) -> object:
        return self.out if self.out is not None else sys.stderr

    def at(self, what: str, notice: bool = False) -> None:
        self.waiting = what
        if notice:
            free = free_mib()
            memory = "" if free is None else f", {free:.0f} MiB free"
            elapsed = time.monotonic() - self.started
            print(f"::notice::{elapsed:.1f} s in: {what}{memory}", file=self.stream(), flush=True)

    def watch(self) -> None:
        if self.done.wait(self.bound):
            return
        out = self.stream()
        print(f"::error::stuck for {self.bound:g} s, waiting for {self.waiting}: every thread's stack follows", file=out, flush=True)
        faulthandler.dump_traceback(file=out, all_threads=True)
        out.flush()
        self.end(1)


# Where `device_move` moves the default endpoint, by the scenario's clock in ms: once
# the music has played a while, and back once it has played on the second a while.
MOVES_AT = (2500, 8000)
# How long each endpoint is recorded after the default moves to it, and the stretch at
# the end of that which must still sound: heard, then silent, is what ticket 3365 was.
MOVE_RECORD_S = 3.0
MOVE_KEPT_S = 0.5


def sounding(s16: bytes) -> bool:
    """Whether 16-bit samples hold any sound."""
    samples = array.array("h")
    samples.frombytes(s16[: len(s16) // 2 * 2])
    return any(samples)


def move_and_listen(wasapi: object, to: str, base: Path, n: int, watchdog: Watchdog) -> dict[str, object]:
    """Moves the default render endpoint to `to` and records it: when the probe's sound
    is first there, on the wall clock from the system naming `to` the default, and
    whether it still sounds in the last `MOVE_KEPT_S` of `MOVE_RECORD_S`, on the wall
    clock too. A loopback gets no packet while nothing renders, so the bytes recorded
    can't say when sound stopped: the time sound last arrived does."""
    result: dict[str, object] = {"to": to}
    watchdog.at(f"move {n}: the system to make {to} the default", notice=True)
    wasapi.set_default(to)
    deadline = time.monotonic() + 5
    while wasapi.default_id() != to:
        if time.monotonic() > deadline:
            raise RuntimeError(f"the default didn't move to {to}")
        time.sleep(0.01)
    moved = time.monotonic()
    watchdog.at(f"move {n}: a loopback recording of {to} to start")
    recording = wasapi.Loopback(base / f"device-move-{n}.pcm")
    watchdog.at(f"move {n}: {MOVE_RECORD_S:.0f} s of recording")
    heard = None
    last_sound = None
    seen = 0
    while time.monotonic() < moved + MOVE_RECORD_S:
        time.sleep(0.01)
        # Each chunk with the time the recorder read it, not this look's: a late look
        # doesn't move old sound into the last half second.
        stamped = list(zip(recording.chunks, recording.arrivals))
        for chunk, arrived in stamped[seen:]:
            if recording.form and sounding(wasapi.to_s16(chunk, recording.form)):
                last_sound = arrived - moved
                if heard is None:
                    heard = last_sound
        seen = len(stamped)
    watchdog.at(f"move {n}: the recording to stop")
    recording.stop()
    # A recorder that failed partway heard nothing after it: no evidence, not silence.
    if recording.failure is not None:
        result["error"] = f"the recording failed: {recording.failure}"
    result["heard_ms"] = None if heard is None else heard * 1000
    result["kept"] = kept(last_sound)
    return result


def kept(last_sound: float | None) -> bool:
    """Whether sound last arrived, in seconds from the move, within the last
    `MOVE_KEPT_S` of `MOVE_RECORD_S`: heard, then silent, isn't kept."""
    return last_sound is not None and last_sound >= MOVE_RECORD_S - MOVE_KEPT_S


def write_device_move(player: Windows, base: Path, watchdog: Watchdog) -> None:
    """Moves the default render endpoint to a second one while the probe streams music,
    and back, and writes whether the music is heard on each in time and keeps sounding
    (ticket 3365): what a player has of headphones going in and out of a jack, where
    the system has speakers too. Whatever goes wrong is in the report, which the gate
    fails: evidence missing is never a pass."""
    import wasapi

    base.mkdir(parents=True, exist_ok=True)
    (player.stage / "probe.txt").write_text("scenario device_move\n", encoding="utf-8", newline="\n")
    report: dict[str, object] = {"clock": "wall", "moves": []}
    process = subprocess.Popen([str(player.probe)], cwd=player.stage, stderr=subprocess.PIPE, text=True)
    said: list[str] = []
    reached = threading.Event()
    at = [0]

    def read() -> None:
        for raw in process.stderr:
            if raw.startswith(PREFIX):
                line = raw[len(PREFIX):].rstrip()
                said.append(line)
                event = json.loads(line)
                if event.get("event") == "step":
                    at[0] = event["at"]
                    reached.set()

    reader = threading.Thread(target=read, daemon=True)
    reader.start()
    try:
        watchdog.at("the list of render endpoints")
        endpoints = wasapi.render_endpoints()
        report["endpoints"] = endpoints
        if len(endpoints) < 2:
            raise RuntimeError(f"{len(endpoints)} render endpoints: a move needs two")
        first = wasapi.default_id()
        other = next(endpoint for endpoint in endpoints if endpoint != first)
        for n, (when, to) in enumerate(zip(MOVES_AT, (other, first))):
            deadline = time.monotonic() + TIMEOUT
            watchdog.at(f"the probe to reach {when} ms")
            while at[0] < when:
                if process.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError(f"the probe never reached {when} ms")
                reached.wait(0.05)
            try:
                report["moves"].append(move_and_listen(wasapi, to, base, n, watchdog))
            except (OSError, RuntimeError) as error:
                report["moves"].append({"to": to, "error": str(error)})
        report["still_running"] = process.poll() is None
    except (OSError, RuntimeError, SystemExit) as error:
        report["error"] = str(error)
    finally:
        watchdog.at("the probe to end", notice=True)
        try:
            process.wait(TIMEOUT)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            report.setdefault("error", f"the probe didn't end in {TIMEOUT} s")
        if process.returncode != 0:
            report.setdefault("error", f"the probe exited with {process.returncode}")
        reader.join(5)
        # The probe's own account: each step's state, and what its output went through.
        report["states"] = [json.loads(line) for line in said if '"state"' in line]
        for line in said:
            if '"output"' in line:
                report["output"] = json.loads(line)
    (base / "device-move.json").write_text(json.dumps(report) + "\n", encoding="utf-8", newline="\n")


def write_mac_device_loss(player: Mac, base: Path) -> None:
    """`write_device_loss` on macOS (ticket 3360). Shuyi Loopback can't be taken away
    without starting the sound server again, which ends the recorder's stream too, and
    the runner's other devices give nothing back. So the default output moves instead,
    as it does when headphones come out: the in-house probe starts on another device,
    and the default moves to the loopback while it plays. The backend must see the
    default move and build its stream again there (`output.rebuilds`), and the time is
    from the move to the sound, on a recording of the loopback that ran before it
    (`clock: "recording"`, `lead_ms`), as on Linux. A recording the recorder lost
    frames from would count a time too short, so it is made again, as every macOS
    recording is, as its `patience` says, and a runner that keeps losing frames is given
    up (ticket 4228). Whatever else goes wrong is in the report, which the gate fails:
    evidence missing is never a pass."""
    last: dict[str, object] = {}

    def play() -> dict[str, object]:
        last.clear()
        last.update(mac_device_loss(player))
        if "lost" in last:
            raise LostFrames(f"the device-loss recording lost frames ({last['lost']})")
        return last

    report = outlasted(play, player.patience)
    (base / "device-loss.json").write_text(json.dumps(report) + "\n", encoding="utf-8", newline="\n")


def recorder_losses(said: str) -> list[str]:
    """What `mac-record` said it lost, from its stderr: a jump, an overload or a stop."""
    lost = []
    for line in said.splitlines():
        with contextlib.suppress(ValueError):
            event = json.loads(line)
            if event.get("event") == "lost":
                lost.append(f"{event.get('frames')} frames, stopped {event.get('stopped_ms', 0)} ms, at frame {event.get('at')}")
    return lost


def mac_device_loss(player: Mac) -> dict[str, object]:
    """One device-loss play of `write_mac_device_loss`, and its report: with `lost`
    when the recorder said it lost frames, or didn't end as told."""
    waits_bursts_out("the device-loss recording")
    tool = str(player.tool)

    def use(name: str) -> None:
        ran = subprocess.run([tool, "use", name], capture_output=True, text=True, check=False)
        if ran.returncode != 0:
            raise RuntimeError(f"mac-record use {name}: {ran.stderr.strip()[-300:]}")

    (player.stage / "probe.txt").write_text("scenario device_loss\n", encoding="utf-8", newline="\n")
    report: dict[str, object] = {"clock": "recording"}
    chunks: list[bytes] = []
    recording = process = None
    try:
        listed = subprocess.run([tool, "devices"], capture_output=True, text=True, check=True).stdout
        devices = [json.loads(line) for line in listed.splitlines() if line.strip()]
        other = next((d["name"] for d in devices if d["name"] != MAC_DEVICE and d["outputs"] > 0), None)
        if other is None:
            raise RuntimeError(f"no output device but {MAC_DEVICE}: {listed.strip()[-300:]}")
        report["from"] = other
        use(other)
        recording = subprocess.Popen([tool, "record", MAC_DEVICE], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        out = recording.stdout
        assert out is not None

        def read() -> None:
            while block := os.read(out.fileno(), 4096):
                chunks.append(block)

        threading.Thread(target=read, daemon=True).start()
        process = subprocess.Popen([str(player.probe)], cwd=player.stage, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        time.sleep(2.5)
        use(MAC_DEVICE)
        moved = time.monotonic()
        # The frames recorded by the move, taken at once, as on Linux.
        taken = len(chunks)
        before = b"".join(chunks[:taken])
        at = len(before) // 4
        report["lead_ms"] = at / RATE * 1000
        heard_after(chunks, taken, bytearray(before[at * 4 :]), moved, report)
        report["still_running"] = process.poll() is None
    except (OSError, RuntimeError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        report["error"] = str(error)
    finally:
        if recording is not None:
            recording.terminate()
            ended = recording.wait(10)
            assert recording.stderr is not None
            lost = recorder_losses(recording.stderr.read().decode(errors="replace"))
            if ended != 0:
                lost.append(f"the recorder stopped with exit {ended}")
            if lost:
                report["lost"] = "; ".join(lost[:5])
        if process is not None:
            try:
                _, said = process.communicate(timeout=TIMEOUT)
            except subprocess.TimeoutExpired:
                process.kill()
                _, said = process.communicate()
            for line in said.splitlines():
                if line.startswith(PREFIX) and '"output"' in line:
                    report["output"] = json.loads(line[len(PREFIX):])
        # The loopback stays the default, whatever happened, for what plays next: a
        # report that can't put it back counts no time.
        try:
            use(MAC_DEVICE)
        except (RuntimeError, OSError) as error:
            report["error"] = f"the loopback isn't the default again: {error}"
            report["heard_ms"] = None
    return report


def windows(args: argparse.Namespace) -> int:
    """The same as `native`, on Windows' default render endpoint. It may set that
    endpoint's format (`--set-endpoint`, on a runner's virtual device), and otherwise
    refuses one that isn't the sink's: nothing else on a person's machine is touched."""
    sys.path.insert(0, str(TOOL))
    import wasapi

    shutil.copy(TOOL / "scenarios.ron", args.dir / "scenarios.ron")
    wasapi.coinit()
    if args.move_device:
        # Its own run, once a second endpoint is there: nothing else is recorded.
        with Watchdog(MOVE_BOUND_S) as watchdog:
            for endpoint in wasapi.render_endpoints():
                watchdog.at(f"{endpoint} to take the sink's rate")
                wasapi.set_endpoint_rate(RATE, endpoint)
            write_device_move(Windows(args.new_probe.resolve(), args.dir.resolve()), args.dir / "windows-in-house", watchdog)
            watchdog.at("the report to be written", notice=True)
        return 0
    if args.set_endpoint:
        wasapi.set_endpoint_rate(RATE)
    keeper = wasapi.Endpoint()
    try:
        old = Windows(args.probe.resolve(), args.dir.resolve()) if args.probe else None
        new = Windows(args.new_probe.resolve(), args.dir.resolve()) if args.new_probe else None
        write_backends(args, old, new, ("windows", "windows-in-house"))
    finally:
        keeper.close()
    if new is not None and args.only is None and args.take_device:
        write_device_loss(new, args.dir / "windows-in-house")
    return 0


def macos(args: argparse.Namespace) -> int:
    """The same as `windows`, on macOS: played to the loopback device and recorded from
    its input (`mac-record.m`, ticket 3348). On a runner it makes that device the default
    output (`--set-device`); otherwise the recorder refuses a device at another rate,
    and nothing else on a person's machine is touched."""
    shutil.copy(TOOL / "scenarios.ron", args.dir / "scenarios.ron")
    tool = args.recorder.resolve()
    if args.set_device:
        subprocess.run([str(tool), "use", MAC_DEVICE], check=True)
    # Both on the job's ledger in `--dir`, which every step that records shares.
    old = Mac(args.probe.resolve(), args.dir.resolve(), tool) if args.probe else None
    new = Mac(args.new_probe.resolve(), args.dir.resolve(), tool) if args.new_probe else None
    write_backends(args, old, new, ("macos", "macos-in-house"))
    if new is not None and args.only is None and args.take_device:
        write_mac_device_loss(new, args.dir / "macos-in-house")
    return 0


def browser(args: argparse.Namespace) -> int:
    def staged(page: Path, name: str) -> Path:
        stage = args.dir / name
        shutil.rmtree(stage, ignore_errors=True)
        shutil.copytree(page, stage)
        shutil.copytree(args.dir / "corpus", stage / "corpus")
        shutil.copy(TOOL / "scenarios.ron", stage / "scenarios.ron")
        return stage

    with sink() as target:
        old = new = None
        try:
            # quad-snd's page only with `--page`: the in-house one may be recorded alone,
            # in a browser of its own (ticket 3994).
            if args.page:
                old = Browser(staged(args.page, "page"), target)
                old.open()
                wasm = next(old.stage.glob("*.wasm"))
            if old is not None and args.only in (None, "browser-chromium"):
                base = recorded(args, "browser-chromium")
                for number in range(0 if args.perf_only else RUNS):
                    run = base / f"run-{number}"
                    write_run(old, run, "quad-snd-web")
                    write_meta(run, args.revision, "quad-snd-web", {"probe_bytes": wasm.stat().st_size, "build_seconds": args.build_seconds, "chromium": old.version})
                write_perf(old, base)
                write_decoders(old, base)
                write_mixer(old, base)
            if args.new_page and args.only in (None, "browser-in-house"):
                new = Browser(staged(args.new_page, "page-new"), target)
                new.open(old)
                new_wasm = next(new.stage.glob("*.wasm"))
                base = recorded(args, "browser-in-house")
                for number in range(0 if args.perf_only else RUNS):
                    run = base / f"run-{number}"
                    write_run(new, run, "in-house-web")
                    write_meta(run, args.revision, "in-house-web", {"probe_bytes": new_wasm.stat().st_size, "build_seconds": args.build_seconds, "chromium": new.version})
                write_perf(new, base, reference=True)
                if old is not None:
                    write_old_new(old, new, base)
                else:
                    write_decoders(new, base)
                    write_mixer(new, base)
        finally:
            if new is not None:
                new.close()
            if old is not None:
                old.close()
    return 0


def encode(args: argparse.Namespace) -> int:
    """Makes the Ogg fixtures from the WAVs and writes `corpus.ron`: by hand, never in CI."""
    corpus = args.dir / "corpus"
    out = TOOL / "corpus"
    out.mkdir(exist_ok=True)
    def version(tool: str) -> str:
        ran = subprocess.run([tool, "--version"], capture_output=True, text=True, check=True)
        return (ran.stdout + ran.stderr).strip()

    wavs = sorted(corpus.glob("*.wav"))
    lines = ["// What pins the sound gates' corpus (ticket 2573): written by `capture.py encode`.", "("]
    lines += ["    wav: {"] + [f'        "{wav.name}": "{digest(wav)}",' for wav in wavs] + ["    },", "    ogg: {"]
    for name, comments in OGGS.items():
        ogg = out / f"{name}.ogg"
        tags = [arg for comment in comments for arg in ("--comment", comment)]
        subprocess.run(["oggenc", *OGGENC, *tags, "--output", str(ogg), str(corpus / f"{name}.wav")], check=True)
        decoded = subprocess.run(["oggdec", "--quiet", "--raw", "--bits=16", "--endianness=0", "--sign=1", "--output", "-", str(ogg)], capture_output=True, check=True).stdout
        lines.append(f'        "{ogg.name}": (sha256: "{digest(ogg)}", decoded_sha256: "{hashlib.sha256(decoded).hexdigest()}"),')
    lines += ["    },", "    // The source against the lossy file: not decoded equality, which the", "    // hashes above pin."]
    lines += ["    lossy_min_snr_db: 15.0,", f'    encoder: "{version("oggenc")} {" ".join(OGGENC)}",', f'    decoder: "{version("oggdec")}",', ")"]
    (TOOL / "corpus.ron").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    return 0


def refuse_without_a_backend(parser: argparse.ArgumentParser, args: argparse.Namespace) -> None:
    """A run with nothing to record is refused before anything starts (ticket 3994):
    the old probe or page, the in-house one, or both."""
    if args.mode in ("native", "windows", "macos") and not args.probe and not args.new_probe:
        parser.error(f"{args.mode} records the old probe (--probe), the in-house one (--new-probe), or both: neither was given")
    if args.mode == "browser" and not args.page and not args.new_page:
        parser.error("browser records the old page (--page), the in-house one (--new-page), or both: neither was given")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=["native", "windows", "macos", "browser", "encode"])
    parser.add_argument("--dir", type=Path, default=Path("target/sound-parity"))
    parser.add_argument("--probe", type=Path, help="native, windows, macos: the old (quad-snd) probe")
    parser.add_argument("--page", type=Path, help="browser: the old (quad-snd) web page's folder, with the probe's wasm")
    parser.add_argument("--revision", default="")
    parser.add_argument("--build-seconds", type=float, default=0.0)
    parser.add_argument("--perf-only", action="store_true", help="only the timings, again")
    parser.add_argument("--set-endpoint", action="store_true", help="on a runner: set the virtual endpoint's format first")
    parser.add_argument("--set-device", action="store_true", help="macos, on a runner: make the loopback device the default output first")
    parser.add_argument("--recorder", type=Path, help="macos: mac-record.m, built")
    parser.add_argument("--new-probe", type=Path, help="native, windows, macos: the probe of the in-house backend, beside the old one or alone")
    parser.add_argument("--new-page", type=Path, help="browser: the page of the in-house backend, beside the old one or alone")
    parser.add_argument("--take-device", action="store_true", help="native, windows, macos, on a runner: take the new backend's device away while it plays (macOS: move the default output to the loopback)")
    parser.add_argument("--only", help="the one platform of this mode to record, when it is measured again")
    parser.add_argument("--move-device", action="store_true", help="windows, on a runner with two render endpoints: only move the default between them while the new backend streams music")
    args = parser.parse_args()
    refuse_without_a_backend(parser, args)
    return {"native": native, "windows": windows, "macos": macos, "browser": browser, "encode": encode}[args.mode](args)


if __name__ == "__main__":
    sys.exit(main())
