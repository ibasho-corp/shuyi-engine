#!/usr/bin/env bash
# A device on a hosted macOS runner that gives back what it plays (ticket 3348): Shuyi
# Loopback, the Audio Server plug-in in `loopback/`, built, signed ad hoc and installed
# where the system's sound server loads plug-ins, which is then started again. It
# waits for the device to be there. It runs in CI only, as `install-endpoint.ps1`
# does on Windows, and nothing of it ships: on a person's Mac it would add a device
# to every program's list, so it refuses outside GitHub Actions.
#
#   bash tools/sound-parity/install-loopback.sh MAC_RECORD

set -euo pipefail

if [ "${GITHUB_ACTIONS:-}" != true ]; then
  echo "install-loopback: this installs a sound device for every program on this Mac: CI's alone"
  exit 1
fi
recorder=$1
here=$(cd "$(dirname "$0")" && pwd)
bundle="${RUNNER_TEMP:?}/ShuyiLoopback.driver"
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS"
cp "$here/loopback/Info.plist" "$bundle/Contents/Info.plist"
xcrun clang -bundle -O2 -Wall -Wextra -Wno-unused-parameter -Werror -framework CoreAudio -framework CoreFoundation \
  -o "$bundle/Contents/MacOS/ShuyiLoopback" "$here/loopback/loopback.c"
codesign --force --sign - "$bundle"
sudo rm -rf /Library/Audio/Plug-Ins/HAL/ShuyiLoopback.driver
sudo cp -R "$bundle" /Library/Audio/Plug-Ins/HAL/
# launchd starts the sound server again at once, and it loads every plug-in anew.
sudo killall coreaudiod
for _ in $(seq 60); do
  # The whole list read: `grep -q` would stop at the device, and the recorder's next
  # line would end it with SIGPIPE, which `pipefail` reads as not found.
  if "$recorder" devices 2> /dev/null | grep '"name":"Shuyi Loopback"' > /dev/null; then
    echo "install-loopback: Shuyi Loopback is there"
    exit 0
  fi
  sleep 0.5
done
echo "install-loopback: the sound server didn't load Shuyi Loopback in 30 seconds"
log show --last 2m --style compact --predicate 'process == "coreaudiod" OR process CONTAINS "Core-Audio-Driver"' 2> /dev/null | tail -40 || true
exit 1
