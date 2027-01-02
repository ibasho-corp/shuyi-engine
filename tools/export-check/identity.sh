#!/usr/bin/env bash
# The game's identity in each desktop package (ticket 3049), as CI's
# `export` job checks it after ci.sh's checks of the example: the fixture
# game Lune Café (`lune-cafe/`, an `app` part and a 1024-pixel icon)
# exported for the target with `--release`, then read back:
#
# - windows: the program has a `.rsrc` section, its version resource and
#   its strings in UTF-16LE, and exports the two names that ask a laptop
#   for its fast graphics chip (`export.gpu: fast`, ticket 4812), linked by
#   lld and again by GNU ld; Hello, Grid's program, which says nothing,
#   exports neither (the `#[ignore]`d tests of `exported`);
# - linux: the desktop entry and the hicolor icons are in the `tar.gz`, the
#   entry asks for the fast graphics chip, and `desktop-file-validate`
#   passes on it;
# - macos: the `.app` is named after the game, its Info.plist passes
#   `plutil -lint` and has the id, `iconutil` reads its `.icns`, and the
#   signature covers both;
# - web: both icons are beside the page, which links them and takes the
#   game's name as its title (ticket 3354).
#
# Usage: bash tools/export-check/identity.sh <target>, from the repository's
# root.

set -euo pipefail

target=$1
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
game="$here/lune-cafe"
case "$target" in
  windows|linux|macos|web) ;;
  *) echo "identity: no identity to check in a $target package"; exit 0 ;;
esac

# Its own workspace: the engine's tools by the root's manifest.
export_game() {
  (cd "$game" && cargo run -q --manifest-path "$root/Cargo.toml" -p shuyi-cli -- export "$target" --release)
}
export_game
out="$game/dist/export/$target"
folder="lune-cafe-1.2.3-$target"
id=io.github.zafnok.shuyi-engine.lune-cafe

case "$target" in
  windows)
    exe="$out/$folder/lune-cafe.exe"
    if command -v cygpath > /dev/null; then exe=$(cygpath -w "$exe"); fi
    read_back() {
      SHUYI_EXPORTED_EXE="$exe" cargo test -q -p shuyi-cli --test it -- \
        --ignored --exact "$@"
    }
    read_back exported::the_exported_program_says_who_the_game_is \
      exported::the_exported_program_asks_for_the_fast_gpu
    # Again with the linker named in the environment, which leaves lld's
    # flags out of a release export: GNU ld links it.
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=C:/msys64/mingw64/bin/gcc.exe export_game
    read_back exported::the_exported_program_asks_for_the_fast_gpu
    # A game that says nothing: Hello, Grid, which ci.sh has exported.
    silent=$(find "$root/examples/hello-grid/dist/export/windows" -name hello-grid.exe 2> /dev/null | head -n 1) || silent=""
    if [ -z "$silent" ]; then
      (cd "$root/examples/hello-grid" && cargo shuyi export windows --release)
      silent=$(find "$root/examples/hello-grid/dist/export/windows" -name hello-grid.exe | head -n 1)
    fi
    if command -v cygpath > /dev/null; then silent=$(cygpath -w "$silent"); fi
    SHUYI_SILENT_EXE="$silent" cargo test -q -p shuyi-cli --test it -- \
      --ignored --exact exported::a_program_that_says_nothing_exports_neither_gpu_name
    ;;
  linux)
    listed=$(tar tzf "$out/$folder.tar.gz")
    wanted="share/applications/$id.desktop"
    for side in 16 32 48 64 128 256 512; do
      wanted="$wanted share/icons/hicolor/${side}x${side}/apps/$id.png"
    done
    for path in $wanted; do
      printf '%s\n' "$listed" | grep -qxF "$folder/$path" || {
        echo "identity: $folder.tar.gz lacks $path"; exit 1
      }
    done
    if ! command -v desktop-file-validate > /dev/null; then
      as_root=""
      if [ "$(id -u)" != 0 ]; then as_root=sudo; fi
      # Under scripts/retry.sh: the sniper image's apt (2.2) retries
      # without waiting (engine ticket 4235). An update that fails for some
      # source only warns; the install says what is missing.
      # shellcheck disable=SC2086 # $as_root is sudo or nothing
      bash "$root/scripts/retry.sh" $as_root sh -c 'apt-get -o Acquire::Retries=20 update -qq || echo "identity: apt-get update failed for some source; installing anyway" >&2; DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=20 install -y -qq --no-install-recommends desktop-file-utils'
    fi
    grep -qx 'PrefersNonDefaultGPU=true' "$out/$folder/share/applications/$id.desktop" || {
      echo "identity: the desktop entry doesn't ask for the fast graphics chip"; exit 1
    }
    desktop-file-validate "$out/$folder/share/applications/$id.desktop"
    echo "identity: the desktop entry is valid; the icons are at their hicolor paths"
    ;;
  macos)
    app="$out/$folder/Lune Café.app"
    [ -d "$app" ] || { echo "identity: no $app"; ls "$out/$folder"; exit 1; }
    plist="$app/Contents/Info.plist"
    plutil -lint "$plist"
    found=$(plutil -extract CFBundleIdentifier raw "$plist")
    [ "$found" = "$id" ] || { echo "identity: CFBundleIdentifier is $found"; exit 1; }
    iconset="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/AppIcon.iconset"
    rm -rf "$iconset"
    iconutil -c iconset -o "$iconset" "$app/Contents/Resources/AppIcon.icns"
    ls "$iconset"
    codesign --verify --strict "$app"
    echo "identity: Info.plist and AppIcon.icns read back, under the signature"
    ;;
  web)
    page="$out/$folder/index.html"
    for file in favicon.ico apple-touch-icon.png; do
      [ -s "$out/$folder/$file" ] || { echo "identity: no $file beside the page"; exit 1; }
    done
    for link in '<link rel="icon" href="favicon.ico">' \
      '<link rel="apple-touch-icon" href="apple-touch-icon.png">' \
      '<title>Lune Café</title>'; do
      grep -qF "$link" "$page" || { echo "identity: the page lacks $link"; exit 1; }
    done
    echo "identity: the page has the game's title and links its icons"
    ;;
esac
echo "identity: $target OK"
