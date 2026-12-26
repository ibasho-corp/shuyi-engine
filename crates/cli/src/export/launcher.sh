#!/bin/sh
# The launcher of a Linux package that Shuyi Engine's `shuyi export linux`
# wrote (the engine's ADR-0193). It asks the system's loader which of the
# libraries the program beside it needs it can't find, without running the
# program. None missing, it starts the program in its place; else it says
# which, and the package that brings each, on standard error and in a
# dialog, and exits 127 as the loader would.

game=@GAME@
program=@PROGRAM@
loader=@LOADER@

self=$(readlink -f -- "$0" 2>/dev/null) || self=
[ -n "$self" ] || self=$0
program="$(dirname -- "$self")/$program"

# The packages that bring the library $1, where they are known.
packages() {
  case $1 in
    libasound.so.2)
      echo "  Debian 13, Ubuntu 24.04 and later: libasound2t64"
      echo "  Debian 12, Ubuntu 23.10 and earlier: libasound2"
      echo "  Fedora: alsa-lib"
      echo "  Arch: alsa-lib"
      ;;
    libudev.so.1)
      echo "  Debian, Ubuntu: libudev1"
      echo "  Fedora: systemd-libs"
      echo "  Arch: systemd-libs"
      ;;
  esac
}

# Says $1 on standard error, and with a desktop in the first dialog tool
# found: zenity, kdialog, xmessage.
tell() {
  printf '%s\n' "$1" >&2
  [ -n "${DISPLAY-}${WAYLAND_DISPLAY-}" ] || return 0
  if command -v zenity > /dev/null 2>&1; then
    zenity --error --no-markup --title="$game" --text="$1" > /dev/null 2>&1
  elif command -v kdialog > /dev/null 2>&1; then
    kdialog --title "$game" --error "$1" > /dev/null 2>&1
  elif command -v xmessage > /dev/null 2>&1; then
    printf '%s\n' "$1" | xmessage -center -title "$game" -file - > /dev/null 2>&1
  fi
  return 0
}

if [ -n "$loader" ]; then
  if [ ! -e "$loader" ]; then
    tell "$game can't start: this system lacks $loader, the loader of the GNU C library (glibc), which it needs."
    exit 127
  fi
  # Each line `<name> => not found` of the loader's trace is a library it
  # can't find; the trace runs nothing of the program. Trace mode, as glibc's
  # `ldd` asks for it: `--list` stops at the first library missing instead.
  missing=$(LD_TRACE_LOADED_OBJECTS=1 LD_WARN= LD_BIND_NOW= LD_VERBOSE= \
    "$loader" "$program" 2> /dev/null | while read -r name arrow rest; do
    if [ "$arrow $rest" = "=> not found" ]; then
      printf '%s\n' "$name"
    fi
  done)
  if [ -n "$missing" ]; then
    set -f
    count=0
    list=
    for name in $missing; do
      count=$((count + 1))
      how=$(packages "$name")
      if [ -n "$how" ]; then
        list="$list
$name, in the package:
$how"
      else
        list="$list
$name"
      fi
    done
    if [ "$count" = 1 ]; then
      what="a library it needs. Install it"
    else
      what="$count libraries it needs. Install them"
    fi
    tell "$game can't start: this system lacks $what with the system's package manager, then start the game again.
$list"
    exit 127
  fi
fi

exec "$program" "$@"
