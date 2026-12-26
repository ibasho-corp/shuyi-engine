#!/usr/bin/env bash
# The Linux package's launcher, started as players start it (ticket 3361,
# ADR-0193), on the package CI's `export-linux` job made, as the `bench` job runs
# it on its Ubuntu runner:
#
# - in Debian 12's slim image, which lacks `libasound.so.2`, with no
#   display: it exits 127, the loader never refuses the program (its own
#   message is absent), and standard error names the library and the
#   packages that bring it (`libasound2t64`, `libasound2`, `alsa-lib`);
# - there again with `DISPLAY` set and a stub `zenity` on `PATH` that writes
#   its arguments: the dialog shows the same words, titled with the game's
#   name;
# - on the runner, which has the library, under Xvfb and `strace`: the packed
#   release started through it is still running after 10 seconds, and the
#   trace says the launcher ran `<bin>.bin`, which read its pack and found
#   a music folder beside itself.
#
# Usage: bash tools/export-check/launcher.sh <folder of the package's
# tar.gz and export-report.json>

set -euo pipefail

dir=$(cd "$1" && pwd)
# Debian 12's slim image, pinned by the digest the registry gave on
# 2026-12-03 for `bookworm-20261123-slim`: no ALSA library in it.
debian="debian:bookworm-20261123-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e"
report="$dir/export-report.json"
field() { sed -n "s/^  \"$1\": \"\(.*\)\",\{0,1\}\r\{0,1\}$/\1/p" "$report" | head -n 1; }
folder=$(field folder)
package=$(field package)
program=$(sed -n 's/^      "file": "\(.*\)",\{0,1\}\r\{0,1\}$/\1/p' "$report" | sed -n 2p)
bin=$(basename "$program" .bin)
game=$(cd "$(dirname "$0")/../.." && sed -n 's/^ *name: "\(.*\)",$/\1/p' examples/hello-grid/shuyi.ron | head -n 1)

tmp="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/shuyi-launcher"
rm -rf "$tmp" && mkdir -p "$tmp/out" "$tmp/stub"
tar xzf "$dir/$package" -C "$tmp"
echo "launcher: $folder/$bin, the game $game"

# Without the library, no display.
code=0
docker run --rm -v "$tmp/$folder:/game:ro" "$debian" "/game/$bin" > "$tmp/stdout.txt" 2> "$tmp/stderr.txt" || code=$?
cat "$tmp/stderr.txt"
[ "$code" = 127 ] || { echo "launcher: exited $code without libasound.so.2, not 127"; exit 1; }
if grep -q 'error while loading shared libraries' "$tmp/stderr.txt"; then
  echo "launcher: the loader refused the program: the launcher started it"; exit 1
fi
for line in \
  "$game can't start: this system lacks" \
  "libasound.so.2, in the package:" \
  "  Debian 13, Ubuntu 24.04 and later: libasound2t64" \
  "  Debian 12, Ubuntu 23.10 and earlier: libasound2" \
  "  Fedora: alsa-lib" \
  "  Arch: alsa-lib"; do
  grep -qF -- "$line" "$tmp/stderr.txt" || { echo "launcher: its message lacks \"$line\""; exit 1; }
done
echo "launcher: without libasound.so.2 it exits 127 and names it and its packages"

# The same, with a desktop: the dialog's words are standard error's.
printf '#!/bin/sh\nprintf "%%s\\n" "$@" > /out/zenity.txt\n' > "$tmp/stub/zenity"
chmod 755 "$tmp/stub/zenity"
code=0
docker run --rm -e DISPLAY=:99 -e PATH=/stub:/usr/local/bin:/usr/bin:/bin \
  -v "$tmp/$folder:/game:ro" -v "$tmp/stub:/stub:ro" -v "$tmp/out:/out" \
  "$debian" "/game/$bin" > /dev/null 2> "$tmp/stderr-desktop.txt" || code=$?
[ "$code" = 127 ] || { echo "launcher: exited $code with a desktop, not 127"; exit 1; }
cat "$tmp/out/zenity.txt"
grep -qxF -- "--title=$game" "$tmp/out/zenity.txt" || { echo "launcher: the dialog isn't titled $game"; exit 1; }
[ "$(cat "$tmp/out/zenity.txt")" = "$(printf -- '--error\n--no-markup\n--title=%s\n--text=%s' "$game" "$(cat "$tmp/stderr-desktop.txt")")" ] || {
  echo "launcher: the dialog's words aren't standard error's"; exit 1
}
echo "launcher: with a desktop, zenity shows the same words"

# With the library: the packed release, started through the launcher, runs
# and reads what ships beside its program. Hello, Grid ships no music, so a
# folder of its name is put beside the program, which the engine looks for
# at start (`platform_folder`).
mkdir -p "$tmp/$folder/music"
export DISPLAY=:97 LIBGL_ALWAYS_SOFTWARE=1 XDG_DATA_HOME="$tmp/data"
Xvfb "$DISPLAY" -screen 0 1280x1024x24 > /dev/null 2>&1 &
xvfb=$!
sleep 2
strace -f -qq -e trace=execve,%file -o "$tmp/trace.txt" "$tmp/$folder/$bin" > /dev/null 2> "$tmp/stderr-run.txt" &
tracer=$!
sleep 10
if ! kill -0 "$tracer" 2> /dev/null; then
  code=0
  wait "$tracer" || code=$?
  cat "$tmp/stderr-run.txt"
  echo "launcher: the game stopped within 10 seconds (exit $code)"; kill "$xvfb"; exit 1
fi
pkill -KILL -f -- "$tmp/$folder/$bin.bin" || true
wait "$tracer" || true
kill "$xvfb" || true
here="$tmp/$folder"
grep -E "execve\(\"$here/$bin.bin\", .* = 0$" "$tmp/trace.txt" || {
  echo "launcher: the trace has no start of $bin.bin"; exit 1
}
grep -E "open(at)?\(.*\"$here/$bin.pack\", O_RDONLY.* = [0-9]+$" "$tmp/trace.txt" || {
  echo "launcher: the program didn't read its pack beside it"; exit 1
}
grep -E "\"$here/music\".* = 0$" "$tmp/trace.txt" || {
  echo "launcher: the program didn't find its music folder beside it"; exit 1
}
echo "launcher: with the library, the game runs through it, reads its pack and finds its music folder"
