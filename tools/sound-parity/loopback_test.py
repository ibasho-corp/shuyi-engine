#!/usr/bin/env python3
"""A known signal through macOS's loopback, compared sample for sample (ticket 3348).
CI's `sound-parity-macos` job runs it once the loopback is installed, before it records
anything, in the job's folder, whose ledger every later step shares (ticket 4228).

    loopback_test.py MAC_RECORD DIR

`afplay`, the system's own player, plays two seconds of noise that differs by channel,
16-bit stereo at the sink's rate, on the default output, Shuyi Loopback, while
`mac-record` records its input. Every frame must come back exactly, between silences
that are exactly zero: a route that resampled, mixed the channels, changed a level, or
lost or added a frame fails. A player apart from both backends, so neither grades the
route. A recording the recorder says lost frames (the device's I/O overloaded, as a
runner's sometimes does) is made again, as `capture.py` makes every macOS recording
again, a burst of the machine's stops waited out (`whole` with `mac_patience(DIR)`,
tickets 2047, 4045 and 4228); one that came back changed fails at once.
"""

from __future__ import annotations

import array
import subprocess
import sys
import tempfile
import time
import wave
from pathlib import Path

from capture import RATE, DeviceRecorder, LostFrames, mac_patience, replayed, whole

FRAMES = 2 * RATE


def noise(seed: int) -> list[int]:
    """Nonperiodic noise, never zero, so that no frame of it reads as silence."""
    out = []
    state = seed
    for _ in range(FRAMES):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        out.append((state >> 15) % 32000 - 16000 or 1)
    return out


def signal() -> array.array:
    left, right = noise(1), noise(2)
    return array.array("h", [sample for frame in zip(left, right) for sample in frame])


def compare(want: array.array, got: array.array) -> str | None:
    """What is wrong with `got` as a recording of `want`, or nothing."""
    frames = len(got) // 2
    start = next((i for i in range(frames) if got[2 * i : 2 * i + 2] == want[:2]), None)
    if start is None or got[2 * start : 2 * start + len(want)] != want:
        loud = next((i for i in range(frames) if got[2 * i] or got[2 * i + 1]), None)
        if loud is None:
            return f"{frames} frames of silence: the loopback gave nothing back"
        return f"the signal isn't there whole: the first sound is at frame {loud}, {list(got[2 * loud : 2 * loud + 8])}, against {list(want[:8])}"
    before, after = got[: 2 * start], got[2 * start + len(want) :]
    if any(before) or any(after):
        return f"the silence around the signal isn't zero: peaks {max(map(abs, before), default=0)} before, {max(map(abs, after), default=0)} after"
    if len(after) < 2 * RATE // 10:
        return f"the recording ends {len(after) // 2} frames after the signal: its end isn't seen"
    return None


def played(tool: Path, wav: Path) -> array.array:
    """What the loopback gave back while `afplay` played `wav`: a `LostFrames` if the
    recorder lost any of it, or the system played a cycle of it again a period late, as
    `Mac.play_once` refuses in every other recording (ticket 4222)."""
    recording = wav.with_suffix(".pcm")
    recorder = DeviceRecorder(tool, recording)
    recorder.flowing()
    subprocess.run(["afplay", str(wav)], check=True)
    time.sleep(0.5)
    recorder.stop()
    if copies := replayed(recording):
        raise LostFrames(f"the system played a cycle again a period late ({copies[0][1]} frames at frame {copies[0][0]})")
    raw = recording.read_bytes()
    return array.array("h", raw[: len(raw) // 4 * 4])


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print("usage: loopback_test.py MAC_RECORD DIR", file=sys.stderr)
        return 2
    want = signal()
    with tempfile.TemporaryDirectory(prefix="loopback-") as folder:
        wav = Path(folder, "signal.wav")
        with wave.open(str(wav), "wb") as out:
            out.setnchannels(2)
            out.setsampwidth(2)
            out.setframerate(RATE)
            out.writeframes(want.tobytes())
        got = whole(lambda: played(Path(argv[1]), wav), mac_patience(Path(argv[2])))
    if sys.byteorder == "big":
        got.byteswap()
    wrong = compare(want, got)
    if wrong is not None:
        print(f"loopback_test: {wrong}", file=sys.stderr)
        return 1
    print(f"loopback_test: {FRAMES} frames came back exactly, in {len(got) // 2} recorded")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
