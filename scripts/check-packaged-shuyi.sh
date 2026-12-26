#!/usr/bin/env bash
# Runs the `shuyi` that `cargo package --target-dir <folder>` compiled from
# shuyi-cli's own package, in a temporary folder with no checkout around it:
# `new`, `docs` and `modules` answer from what the package holds (ticket
# 4247, ADR-0258), and `new` makes a game on the release the package is
# (ADR-0261). First, that the packages hold the files most easily lost.
#
#   bash scripts/check-packaged-shuyi.sh <the folder given to --target-dir>
set -euo pipefail

packages=$(cd "$1/package" && pwd)
crate=$(ls "$packages"/shuyi-cli-*.crate)

held=$(tar -tzf "$crate")
for file in \
  '\.package/skills/shuyi-input'/SKILL.md \
  errors/SH0001.md \
  '.*/\.cargo/config\.toml' \
  '.*/\.github/workflows/.*' \
  '.*/\.devcontainer/devcontainer\.json' \
  '.*/scripts/setup-linux\.sh' \
  LICENSE-MIT \
  LICENSE-APACHE \
  README.md; do
  if ! grep -qE "^shuyi-cli-[^/]*/$file\$" <<< "$held"; then
    echo "::error::shuyi-cli's package holds no $file"
    exit 1
  fi
done

# The front door's copy of the module catalog, which `modules` and `add`
# read on a crates.io engine.
front=$(tar -tzf "$(ls "$packages"/shuyi-[0-9]*.crate)")
for file in docs/modules.ron crates/net/package.toml crates/net/README.md \
  skills/shuyi-net/SKILL.md; do
  if ! grep -qE "^shuyi-[^/]*/\.package/$file\$" <<< "$front"; then
    echo "::error::shuyi's package holds no .package/$file"
    exit 1
  fi
done

version=$(basename "$crate" .crate)
version=${version#shuyi-cli-}
commit=$(tar -xzOf "$crate" "shuyi-cli-$version/.cargo_vcs_info.json" \
  | sed -n 's/.*"sha1": *"\([0-9a-f]*\)".*/\1/p')

shuyi=$(find "$1" -type f \( -name shuyi -o -name shuyi.exe \) -path '*debug*' | head -n 1)
if [ -z "$shuyi" ]; then
  echo "::error::no shuyi was compiled under $1"
  exit 1
fi

checkout=$(cd "$(dirname "$0")/.." && { pwd -W 2> /dev/null || pwd; })
away=$(mktemp -d)
trap 'rm -rf "$away"' EXIT
cp "$shuyi" "$away/"
shuyi="$away/$(basename "$shuyi")"
cd "$away"

# The template, the skill pack and the catalog, all embedded: this game's
# engine is a version, which `new` doesn't read.
bash "$checkout/scripts/check-new-game.sh" "$shuyi" probe "$version" "$commit"
for file in Cargo.toml .cargo/config.toml .github/workflows .devcontainer/devcontainer.json \
  scripts/setup-linux.sh .claude/skills/shuyi-input/SKILL.md; do
  if [ ! -e "probe/$file" ]; then
    echo "::error::the new game has no $file"
    exit 1
  fi
done

# The corpus: the Learn pages, the examples and the skills.
"$shuyi" docs "play a sound" --limit 3 | tee docs.txt
grep -q . docs.txt

# `modules` reads the engine the game builds with, here the checkout.
"$shuyi" new local --template grid --no-input --engine-path "$checkout"
(cd local && "$shuyi" modules) | tee modules.txt
grep -q shuyi-net modules.txt
echo "The shuyi built from its package answers new, docs and modules."
