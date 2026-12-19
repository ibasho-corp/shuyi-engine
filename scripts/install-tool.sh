#!/usr/bin/env bash
# Installs CI's pinned tools from their GitHub releases, each checked against
# its SHA-256, into cargo's own bin folder (already on the runner's PATH):
#
#   bash scripts/install-tool.sh cargo-nextest@0.9.152 [<tool>@<version>...]
#
# Not taiki-e/install-action (ticket 4233): at v2.90.14 it tries a download
# 11 times, 1 to 10 seconds apart, with `curl --retry 10` and no
# `--retry-all-errors`, so a connection that fails at once gives up after
# about 55 seconds. Here each download retries for 400 seconds after any
# error, and the engine's `cargo xtask check-workflows` (rule 9) reads this
# script's `curl` as it reads a workflow's, and fails a `uses:` of
# taiki-e/install-action.
#
# Each tool is named with its version, which must be the one below: moving a
# version is moving its row here, with the SHA-256s of its release's
# archives (the release's own checksums, or taiki-e/install-action's
# `manifests/<tool>.json` at the version's tag). A tool is on Linux x86_64
# only unless its row says otherwise.

set -euo pipefail

case "$(uname -s)" in
  Linux) platform=linux ;;
  Darwin) platform=macos ;;
  MINGW* | MSYS* | CYGWIN*) platform=windows ;;
  *)
    echo "::error::install-tool.sh: no tools for $(uname -s)" >&2
    exit 1
    ;;
esac
if [ "$platform" != macos ] && [ "$(uname -m)" != x86_64 ]; then
  echo "::error::install-tool.sh: no tools for $(uname -m)" >&2
  exit 1
fi

# The release's archive and its SHA-256, for one tool on this platform.
row() {
  local nextest=https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.152
  case "$1 $platform" in
    "cargo-nextest@0.9.152 linux")
      echo "$nextest/cargo-nextest-0.9.152-x86_64-unknown-linux-gnu.tar.gz d039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a" ;;
    "cargo-nextest@0.9.152 windows")
      echo "$nextest/cargo-nextest-0.9.152-x86_64-pc-windows-msvc.tar.gz 0384fc89a5a547d4fd5e183fcc101d31dba2837feafd8e64d5ea003a0ddb1941" ;;
    "cargo-nextest@0.9.152 macos")
      echo "$nextest/cargo-nextest-0.9.152-universal-apple-darwin.tar.gz 2fadf57df4243e691f088ee3bff4f4ab9af16da0c95a1db84b5cb1685e098a76" ;;
    "cargo-machete@0.10.1 linux")
      echo "https://github.com/bnjbvr/cargo-machete/releases/download/v0.10.1/cargo-machete-v0.10.1-x86_64-unknown-linux-musl.tar.gz 785d381985140ffa172246d82089adeb7f2eb9c774d961c48f77a4494023afb5" ;;
    "wasmtime@49.0.3 linux")
      echo "https://github.com/bytecodealliance/wasmtime/releases/download/v49.0.3/wasmtime-v49.0.3-x86_64-linux.tar.xz 4001225413f208345b980525f31c4080e1873808b38d0ddc7918497340667fbb" ;;
    "cargo-semver-checks@0.51.0 linux")
      echo "https://github.com/obi1kenobi/cargo-semver-checks/releases/download/v0.51.0/cargo-semver-checks-x86_64-unknown-linux-musl.tar.gz 396c8508d973c83de52660943a057e971b586f7511c3ba695762373452b43d5b" ;;
    "cargo-llvm-cov@0.9.3 linux")
      echo "https://github.com/taiki-e/cargo-llvm-cov/releases/download/v0.9.3/cargo-llvm-cov-x86_64-unknown-linux-musl.tar.gz e330b8010a981bb5114dc9b00321bf214c24f9c5e46f0668e417b00474e8e63d" ;;
    "typos@1.53.0 linux")
      echo "https://github.com/crate-ci/typos/releases/download/v1.53.0/typos-v1.53.0-x86_64-unknown-linux-musl.tar.gz e9f7ad767336661a22b4977e929bdb8fef3d3d1ddb630e0cace651058e762681" ;;
    "cargo-mutants@27.1.0 linux")
      echo "https://github.com/sourcefrog/cargo-mutants/releases/download/v27.1.0/cargo-mutants-x86_64-unknown-linux-gnu.tar.gz dfe6dc37d0342c891d2829b5a695aa57c2d0edecef7e7d0399a30cc6e206411e" ;;
    "cargo-binstall@1.29.0 linux")
      echo "https://github.com/cargo-bins/cargo-binstall/releases/download/v1.29.0/cargo-binstall-x86_64-unknown-linux-musl.tgz c8e8f2b51819b8b58603d38419898a610b9e571182a3344afe5e728004c62609" ;;
    *) return 1 ;;
  esac
}

if [ "$#" -eq 0 ]; then
  echo "::error::install-tool.sh: name a tool and its version, e.g. cargo-nextest@0.9.152" >&2
  exit 1
fi

home=${CARGO_HOME:-$HOME/.cargo}
exe=""
if [ "$platform" = windows ]; then
  home=$(cygpath -u "$home")
  exe=.exe
fi
bin="$home/bin"
mkdir -p "$bin"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

for tool in "$@"; do
  if ! found=$(row "$tool"); then
    echo "::error::install-tool.sh: no row for $tool on $platform: add its release's archive and SHA-256" >&2
    exit 1
  fi
  url=${found% *}
  sha256=${found##* }
  name=${tool%@*}
  archive="$work/${url##*/}"
  echo "install-tool.sh: $tool from $url"
  curl --proto '=https' --tlsv1.2 -fsSL --retry 40 --retry-delay 10 --retry-all-errors \
    -o "$archive" "$url"
  if command -v sha256sum > /dev/null; then
    echo "$sha256  $archive" | sha256sum --check --strict
  else
    echo "$sha256  $archive" | shasum -a 256 --check
  fi
  mkdir -p "$work/$name"
  tar -xf "$archive" -C "$work/$name"
  program=$(find "$work/$name" -type f -name "$name$exe" | head -n 1)
  if [ -z "$program" ]; then
    echo "::error::install-tool.sh: $tool's archive holds no $name$exe" >&2
    exit 1
  fi
  install -m 0755 "$program" "$bin/$name$exe"
  echo "install-tool.sh: $tool is $bin/$name$exe"
done
