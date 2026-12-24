# Sourced, never run: the path rules of CI's classifier, in one copy
# (`.github/workflows/changes.yml`'s `detect` and `scripts/ci-reuse.sh`,
# ticket 3991). Which jobs each output gates, and why each path is where it
# is, are in changes.yml's header.
#
# `ci_classify <base> <head>` sets `code`, `crates`, `sound`, `assets`,
# `trails_server` and `macos` to `true` or `false` for the files changed
# from <base> to <head>, and prints each path with its class (`code`, `docs`
# or `site`), unless CI_CLASSIFY_QUIET is 1. It returns 1 when git can't
# diff the two, or when it can't tell whether a shared file's change is one
# to the sound (it says why).
#
# Most of what sets `sound` is a path. The files most pull requests share are
# read instead (ticket 3908): an arm that sets `sound_by` names the function
# that reads the file's change. When in doubt, a change counts as sound
# (D-2026-12-22.2: every change that can affect sound runs the gate).

# What names sound in a line, lower case: the words, the engine's own backend,
# the systems' interfaces, and the libraries that decode and play.
CI_SOUND_WORDS='audio|sound|voice|music|mixer|in_house|inhouse|cpal|claxon|lewton|hound|nanomp3|vorbis|flac|mp3|alsa|pulse|wasapi|pipewire'

# `ci_lines_change_sound <base> <head> <path>`: 0 when the file's change can
# change the sound, 1 when it can't, 2 when git can't say. It can when
#   - a changed line that is no comment names sound (a job's one-line `needs:`
#     only when a name of sound joins or leaves it: every new job edits
#     ci.yml's last);
#   - in Rust, one of the three lines around a changed one names it, comments
#     included, as an attribute put above `mod audio;` names nothing itself.
#     In lib.rs that is any changed line; in backend.rs, whose struct holds
#     the sound beside the window, an attribute;
#   - in a manifest, a changed line names the window's crates, whose features
#     and versions the gate's probe is built with, or a build profile or the
#     feature resolver differs;
#   - in ci.yml, the `sound-parity` job differs in more than its comments, and
#     in this file, what decides `sound` does: other rules name sound's paths.
ci_lines_change_sound() {
  local base=$1 head=$2 path=$3 diff words=$CI_SOUND_WORDS comment='^[ \t]*#' near= part= before after
  # Unquoted: gates.rs reads each `case "$path"` as path rules.
  case $path in
    */lib.rs) comment='^[ \t]*//' near='.' ;;
    *.rs) comment='^[ \t]*//' near='^[ \t]*#!?\\[' ;;
    *Cargo.toml) words="$words|macroquad|miniquad" part='^\\[+profile|^resolver' ;;
    .github/workflows/ci.yml) part='^  sound-parity:' ;;
    scripts/ci-changes.sh) words='sound=|sound_by|ci_sound_words' part='^ci_(lines_change_sound|part|lock_changes_sound)\\(' ;;
  esac
  diff=$(git diff --no-color --no-ext-diff --no-textconv --no-renames -U3 "$base" "$head" -- "$path") || return 2
  if awk -v words="$words" -v comment="$comment" -v near="$near" '
    function close_hunk() { if (beside && named) found = 1; beside = named = 0 }
    /^@@/ { close_hunk(); inside = 1; next }
    !inside || /^\\/ { next }
    {
      mark = substr($0, 1, 1)
      text = substr($0, 2)
      if (mark == " ") { if (tolower(text) ~ words) named = 1; next }
      if (text ~ /^[ \t\r]*$/ || text ~ comment) next
      if (near != "" && text ~ near) beside = 1
      if (tolower(text) !~ words) next
      if (text ~ /^ *needs: \[/) needs += mark == "+" ? 1 : -1
      else found = 1
    }
    END { close_hunk(); exit !(found || needs) }' <<<"$diff"; then
    return 0
  fi
  [ -n "$part" ] || return 1
  before=$(ci_part "$base" "$path" "$part") && after=$(ci_part "$head" "$path" "$part") || return 2
  [ "$before" != "$after" ]
}

# `ci_part <commit> <path> <start>`: the parts of the file that start at a line
# matching <start>, each up to the next line indented no deeper, without
# comments and blank lines. Nothing when the commit has no such file.
ci_part() {
  local text
  [ -n "$(git ls-tree --name-only "$1" -- "$2")" ] || return 0
  text=$(git show "$1:$2") || return 1
  awk -v start="$3" '
    /^[ \t\r]*(#|$)/ { next }
    $0 ~ start { inside = 1; match($0, /^ */); depth = RLENGTH; toml = /^\[/; print; next }
    { match($0, /^ */) }
    (toml && /^\[/) || (!toml && RLENGTH <= depth) { inside = 0 }
    inside' <<<"$text"
}

# `ci_lock_changes_sound <base> <head> <path>`: as above, for `Cargo.lock`: 0
# when a package the sound's crates depend on changed.
ci_lock_changes_sound() {
  local answer
  answer=$(python3 "$(dirname "${BASH_SOURCE[0]}")/../tools/sound-parity/lock_closure.py" "$1" "$2") || return 2
  [ "$answer" = true ]
}

ci_classify() {
  local base=$1 head=$2 path files sound_by status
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
    sound_by=
    case "$path" in
      .github/workflows/ci.yml|.github/workflows/changes.yml|scripts/ci-changes.sh|scripts/setup-linux.sh|Cargo.toml|crates/app/Cargo.toml|crates/assets/Cargo.toml|crates/platform/Cargo.toml|crates/ui/Cargo.toml|crates/app/src/lib.rs|crates/app/src/backend.rs) sound_by=ci_lines_change_sound ;;
      Cargo.lock) sound_by=ci_lock_changes_sound ;;
      crates/cli/web/*.md) ;;
      crates/app/src/audio*|crates/app/build.rs|crates/app/examples/sound_probe.rs|crates/app/examples/sound_probe/*|crates/platform/src/audio*|crates/assets/src/audio*|crates/assets/src/sfx*|crates/assets/src/voice*|crates/ui/src/audio*|crates/cli/web/*|crates/xtask/src/sound_parity*|crates/sound/*|crates/sound-out/*|tools/sound-parity/*|tools/web-check/*|.github/workflows/sound-parity.yml|.cargo/config.toml|rust-toolchain.toml) sound=true ;;
    esac
    if [ -n "$sound_by" ] && [ "$sound" = false ]; then
      status=0
      "$sound_by" "$base" "$head" "$path" </dev/null || status=$?
      case $status in
        0) sound=true ;;
        1) ;;
        *)
          echo "::error::ci-changes.sh: can't tell whether $path's change is one to the sound" >&2
          return 1
          ;;
      esac
    fi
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
