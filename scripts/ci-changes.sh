# Sourced, never run: the path rules of CI's classifier, in one copy
# (`.github/workflows/changes.yml`'s `detect` and `scripts/ci-reuse.sh`,
# ticket 3991). Which jobs each output gates, and why each path is where it
# is, are in changes.yml's header.
#
# `ci_classify <base> <head>` sets `code`, `crates`, `sound`, `assets`,
# `trails_server` and `macos` to `true` or `false` for the files changed
# from <base> to <head>, and prints each path with its class (`code`, `docs`
# or `site`), unless CI_CLASSIFY_QUIET is 1. It returns 1 when git can't
# diff the two.

ci_classify() {
  local base=$1 head=$2 path files
  code=false
  crates=false
  sound=false
  assets=false
  trails_server=false
  macos=false
  files=$(git diff --name-only --no-renames "$base" "$head") || return 1
  while IFS= read -r path; do
    [ -z "$path" ] && continue
    case "$path" in
      crates/*|Cargo.toml|Cargo.lock|rust-toolchain.toml|site/data/engine-terms.toml|tools/exhaustive.ron|tools/constructors.ron) crates=true ;;
    esac
    case "$path" in
      crates/assets/*|crates/core/*|crates/script/*|crates/net/*|fuzz/*|Cargo.lock|deny.toml|.github/workflows/fuzz.yml|.github/workflows/changes.yml|.github/workflows/ci.yml) assets=true ;;
    esac
    case "$path" in
      crates/core/*|crates/net/*|crates/server/*|crates/shuyi/*|crates/assets/*|crates/embed/*|crates/embed-macros/*|crates/platform/*|crates/ui/*|examples/trails/*|Cargo.toml|Cargo.lock|rust-toolchain.toml|.github/workflows/ci.yml|.github/workflows/changes.yml) trails_server=true ;;
    esac
    # With the scripts the `test` job's macOS leg runs before its tests
    # (ticket 4243): a break in one fails that leg alone, and a pull request
    # that skipped it showed the break on `main`. A test of xtask's
    # (`the_scripts_the_macos_leg_runs_are_macos_paths`) holds the list.
    case "$path" in
      crates/app/*|crates/sound-out/*|crates/platform/*|crates/server/*|crates/net/*|crates/cli/src/export*|Cargo.lock|Cargo.toml|.cargo/*|rust-toolchain.toml|.github/workflows/ci.yml|scripts/install-rust.sh|scripts/install-tool.sh|scripts/sha256.sh) macos=true ;;
    esac
    case "$path" in
      crates/app/src/audio*|crates/app/src/backend.rs|crates/app/src/lib.rs|crates/app/examples/sound_probe.rs|crates/app/examples/sound_probe/*|crates/app/Cargo.toml|crates/platform/src/audio*|crates/assets/src/audio*|crates/ui/src/audio*|crates/cli/web/*|crates/xtask/src/sound_parity*|crates/sound/*|crates/sound-out/*|tools/sound-parity/*|tools/web-check/*|.github/workflows/ci.yml|.github/workflows/changes.yml|Cargo.toml|Cargo.lock|rust-toolchain.toml|scripts/setup-linux.sh) sound=true ;;
    esac
    # The `code` class holds what `shuyi`'s build embeds (site/content/learn/,
    # site/data/how-do-i.toml) and the other files the tests of every crate but xtask
    # read (ticket 4236; the install scripts, which shuyi-cli's sidecar test
    # holds to its text, 4062): a reused run's code jobs depend on them. xtask's
    # tests read the whole tree, so they run on every push in `xtask-tests`,
    # never reused; ci_reuse.rs's guard holds both.
    local class
    case "$path" in
      crates/*|templates/*|examples/*|skills/*|docs/contract.md|docs/modules.md|docs/modules.ron|docs/guides/*|README.md|THIRD_PARTY_ASSETS.md|.claude/settings.json|site/content/learn/*|site/data/how-do-i.toml|site/tutorial/*|site/tutorial-steps/*|site/exercises/*|site/snippets/*|site/static/tutorial-tries/*|site/static/install.sh|site/static/install.ps1|site/config.toml) class=code; code=true ;;
      *.md|docs/*|tickets/*|.claude/*) class=docs ;;
      site/*) class=site ;;
      *) class=code; code=true ;;
    esac
    [ "${CI_CLASSIFY_QUIET:-0}" = 1 ] || echo "$class: $path"
  done <<<"$files"
}

# Whether the last `ci_classify` found anything but docs and the site's own
# files: a change any code job's result could depend on.
ci_touches_code() {
  [ "$code" = true ] || [ "$crates" = true ] || [ "$sound" = true ] ||
    [ "$assets" = true ] || [ "$trails_server" = true ] || [ "$macos" = true ]
}
