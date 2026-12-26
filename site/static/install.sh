#!/bin/sh
# Installs Shuyi Engine's tools, the program `shuyi`, from the prebuilt
# archives of a GitHub Release (ticket 3562), on Linux and macOS:
#
#   curl -fsSL <the site>/install.sh | sh
#   curl -fsSL <the site>/install.sh | sh -s -- --version 0.1.0
#
# where <the site> is the engine's website, which serves this file: the
# book's quick start gives the line in full.
#
# It finds the OS and the CPU, downloads the latest release's archive (or
# that of --version), checks it against the release's SHA256SUMS and
# refuses it on a mismatch, then puts `shuyi` in ~/.cargo/bin if that
# folder exists, else in ~/.local/bin. No sudo. Then it says what to run
# next: `shuyi setup`, which installs what a game builds with, and the
# sidecar install the engine recommends.
#
# SHUYI_INSTALL_FROM, a folder or a URL holding the archives and
# SHA256SUMS, replaces the release's address: the engine's CI tests this
# script with it.

set -eu

REPO="ibasho-corp/shuyi-engine"
FROM_SOURCE="cargo install --locked shuyi-cli"
FROM_REPOSITORY="cargo install --locked --git https://github.com/$REPO shuyi-cli"

say() { printf 'shuyi-install: %s\n' "$*"; }
die() {
  printf 'shuyi-install: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat << 'EOF'
usage: install.sh [--version X.Y.Z]

Installs the prebuilt `shuyi` of the latest release of Shuyi Engine, or of
the release X.Y.Z, into ~/.cargo/bin (or ~/.local/bin).
EOF
}

version=""
while [ $# -gt 0 ]; do
  case "$1" in
    --version)
      [ $# -ge 2 ] || die "--version needs a value, as --version 0.1.0"
      version="$2"
      shift 2
      ;;
    --version=*)
      version="${1#--version=}"
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *) die "unknown argument: $1 (install.sh --help)" ;;
  esac
done
version="${version#v}"

# Downloads $1 to the file $2, over HTTPS only, redirects included: curl's
# --proto limits the redirects too, and --proto-redir says so again; wget
# has no such switch (its --https-only is for recursive downloads), so only
# curl, which the one-liner runs this with anyway.
# scripts/install-redirect-test.sh holds it (CI's binaries.yml).
fetch() {
  curl --proto '=https' --proto-redir '=https' --tlsv1.2 -fsSL "$1" -o "$2"
}
command -v curl > /dev/null || die "downloading needs curl: install it, or build from source: $FROM_SOURCE"

# The SHA-256 of the file $1.
sha256() {
  if command -v sha256sum > /dev/null; then
    sha256sum "$1" | cut -d ' ' -f 1
  elif command -v shasum > /dev/null; then
    shasum -a 256 "$1" | cut -d ' ' -f 1
  else
    die "neither sha256sum nor shasum is installed, so the archive can't be checked"
  fi
}

case "$(uname -s)" in
  Linux) os="unknown-linux-gnu" ;;
  Darwin) os="apple-darwin" ;;
  *) die "no prebuilt shuyi for $(uname -s): on Windows run install.ps1, else build from source: $FROM_SOURCE" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) cpu="x86_64" ;;
  aarch64 | arm64) cpu="aarch64" ;;
  *) die "no prebuilt shuyi for the CPU $(uname -m): build from source: $FROM_SOURCE" ;;
esac
# Shuyi supports Macs with Apple silicon alone, from macOS 14.2 (ticket 3359). A
# shell run under Rosetta says x86_64 on Apple silicon, which then runs the arm64
# program natively.
if [ "$os" = apple-darwin ] && [ "$cpu" = x86_64 ]; then
  if [ "$(sysctl -n sysctl.proc_translated 2> /dev/null || echo 0)" = 1 ]; then
    cpu="aarch64"
  else
    die "Shuyi runs on Macs with Apple silicon (the M1 and later) alone, and this Mac has an Intel CPU"
  fi
fi
target="$cpu-$os"

from="${SHUYI_INSTALL_FROM:-}"
if [ -z "$version" ]; then
  [ -z "$from" ] || die "SHUYI_INSTALL_FROM needs --version"
  # GitHub sends .../releases/latest on to the latest release's tag page.
  # Any other answer, or none, names no release.
  latest=$(curl --proto '=https' --proto-redir '=https' --tlsv1.2 -fsSL -o /dev/null -w '%{url_effective}' \
    "https://github.com/$REPO/releases/latest" 2> /dev/null || true)
  case "$latest" in
    */releases/tag/v*) version="${latest##*/releases/tag/v}" ;;
    *)
      say "GitHub didn't name Shuyi Engine's latest release, so nothing was installed."
      say "Try again, or build shuyi from its repository (it takes some minutes, and needs Rust and a C linker):"
      say "  $FROM_REPOSITORY"
      exit 1
      ;;
  esac
fi
[ -n "$from" ] || from="https://github.com/$REPO/releases/download/v$version"

name="shuyi-$version-$target"
archive="$name.tar.gz"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# A folder is read where it is; an address is downloaded, over HTTPS only.
case "$from" in
  http://*) die "$from is plain HTTP: give an https:// address or a folder" ;;
esac
get() {
  case "$from" in
    https://*) fetch "$from/$1" "$work/$1" ;;
    *) cp "$from/$1" "$work/$1" 2> /dev/null || die "no $1 in $from" ;;
  esac
}

say "downloading $archive (shuyi $version for $target)"
get SHA256SUMS || die "no SHA256SUMS for $version: is $version a release of Shuyi Engine?"
get "$archive" || die "no $archive in the release $version"
expected=$(awk -v file="$archive" '$2 == file || $2 == "*" file { print $1 }' "$work/SHA256SUMS")
[ -n "$expected" ] || die "SHA256SUMS lists no $archive"
actual=$(sha256 "$work/$archive")
if [ "$actual" != "$expected" ]; then
  die "the SHA-256 of $archive is $actual, but SHA256SUMS says $expected: refusing it, nothing was installed"
fi

tar -xzf "$work/$archive" -C "$work"
if [ -d "$HOME/.cargo/bin" ]; then
  dir="$HOME/.cargo/bin"
else
  dir="$HOME/.local/bin"
  mkdir -p "$dir"
fi
# Moved in as one step, so a running shuyi is replaced, never half written.
cp "$work/$name/shuyi" "$dir/.shuyi.new"
chmod +x "$dir/.shuyi.new"
mv -f "$dir/.shuyi.new" "$dir/shuyi"
say "installed shuyi $version in $dir"

case ":$PATH:" in
  *":$dir:"*) ;;
  *)
    # The files a new terminal of the user's shell reads: zsh's (macOS's
    # default); for bash, .bashrc (a terminal that isn't a login shell)
    # and the login shell's file, the first of .bash_profile, .bash_login
    # and .profile that is there, as bash reads them (making a new one
    # would hide .profile); else .profile. scripts/install-path-test.sh
    # holds it.
    case "${SHELL:-}" in
      */zsh) files="~/.zshrc" ;;
      */bash)
        login="~/.profile"
        for candidate in .bash_profile .bash_login; do
          if [ -r "$HOME/$candidate" ]; then
            login="~/$candidate"
            break
          fi
        done
        files="~/.bashrc $login"
        ;;
      *) files="~/.profile" ;;
    esac
    # The line itself, as written: $PATH is expanded when it runs.
    # shellcheck disable=SC2016
    line="export PATH=\"$dir:\$PATH\""
    add="export PATH=\"$dir:\$PATH\""
    for file in $files; do
      # shellcheck disable=SC2016
      add="$add; echo '$line' >> $file"
    done
    say "$dir is not on your PATH. Add it, for this terminal and the next ones:"
    say "  $add"
    ;;
esac
say "next, install what a game builds with (Rust, a C linker, the system's libraries):"
say "  shuyi setup --yes"
say "then make a game:"
say "  shuyi new my-game --template blank"
# What the engine recommends beside it, never needs: a copy of
# RECOMMENDATION in crates/cli/src/contract/doctor/sidecar.rs, whose test
# holds it equal.
say "For best results, use Shuyi Crew and Shuyi Studio beside the engine."
say "Shuyi Crew runs many coding agents on one game at once, and Shuyi Studio"
say "makes Claude Code one pane for that work. Each is its own install, and"
say "no game needs them:"
say "  cargo install shuyi-crew --locked"
say "  claude plugin install shuyi-studio --marketplace ibasho-corp/shuyi-crew"
