# Sourced, never run: the one way a script CI runs checks a download against
# its SHA-256 (ticket 4243):
#
#   source "$(dirname "${BASH_SOURCE[0]}")/sha256.sh"
#   check_sha256 <file> <sha256>
#
# It reads the file's digest with `sha256sum`, or `shasum -a 256` where there
# is none, and compares the text itself. No tool's check mode: GNU's
# `sha256sum --check --strict` is refused by the `sha256sum` of a macOS
# runner, which takes no long option (`usage: sha256sum [-bctwz] [files
# ...]`), and that failed every `test (macos-latest)` job before its tests.
# The engine's `cargo xtask check-workflows` (rule 10) fails a long option
# given to `sha256sum` or one of its kin in a workflow, or in a script one
# runs.

# Fails, saying both digests, unless <file>'s SHA-256 is <sha256> (64
# lowercase hex digits).
check_sha256() {
  local file=$1 want=$2 line
  if command -v sha256sum > /dev/null; then
    line=$(sha256sum < "$file")
  elif command -v shasum > /dev/null; then
    line=$(shasum -a 256 < "$file")
  else
    echo "::error::sha256.sh: neither sha256sum nor shasum is installed, so $file can't be checked" >&2
    return 1
  fi
  if ! [[ $line =~ [0-9a-f]{64} ]]; then
    echo "::error::sha256.sh: no SHA-256 of $file in what the tool printed: $line" >&2
    return 1
  fi
  if [ "${BASH_REMATCH[0]}" != "$want" ]; then
    echo "::error::sha256.sh: $file has the SHA-256 ${BASH_REMATCH[0]}, not $want" >&2
    return 1
  fi
  echo "sha256.sh: $file: OK"
}
