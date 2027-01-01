#!/usr/bin/env python3
"""Gives a game 40 made sound files, six of them 40 s long (ticket 4634).

    many_sounds.py <files>    the game's folder of files, whose `audio.ron`
                              gains a cue for each WAV written in its `sfx/`

CI's `web-render` job runs it on Snake, then `check.py boot --max-frame`: about
23 MB of sound to load while the game runs.
"""

from __future__ import annotations

import array
import sys
import wave
from pathlib import Path

RATE = 44_100
# How many files there are of each length, in seconds.
LENGTHS = [(6, 40.0), (34, 0.5)]


def tone(seconds: float, period: int) -> bytes:
    """A mono sawtooth of `period` samples a wave."""
    count = int(RATE * seconds)
    samples = array.array("h", (at % period * 8_000 // period - 4_000 for at in range(count)))
    if sys.byteorder == "big":
        samples.byteswap()
    return samples.tobytes()


def main() -> None:
    files = Path(sys.argv[1])
    lengths = [seconds for count, seconds in LENGTHS for _ in range(count)]
    cues = []
    for number, seconds in enumerate(lengths):
        name = f"sfx/made_{number:02}.wav"
        with wave.open(str(files / name), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(2)
            made.setframerate(RATE)
            made.writeframes(tone(seconds, 60 + 5 * number))
        cues.append(f'        (id: "made_{number:02}", files: ["{name}"], volume: 80, credit: Own),\n')
    manifest = files / "audio.ron"
    text = manifest.read_text(encoding="utf-8")
    head = "    sounds: [\n"
    if text.count(head) != 1:
        sys.exit(f"{manifest}: no one line `sounds: [`")
    manifest.write_text(text.replace(head, head + "".join(cues)), encoding="utf-8", newline="\n")
    print(f"{len(lengths)} sound files in {files / 'sfx'}")


if __name__ == "__main__":
    main()
