#!/usr/bin/env bash
# The scope a caller of the mutants workflow asked for (ticket 3547), as
# arguments. Sourced by .github/workflows/mutants.yml, which sets
# `MUTANTS_PACKAGES` (space-separated; the workspace's own config if empty),
# `MUTANTS_FEATURES` (comma- or space-separated), `MUTANTS_TEST_EXCLUDE`
# (space-separated) and, when the outcome cache is on, `MUTANTS_LEFT_PACKAGES`
# (the packages with mutants left to try).
#
#   mutants_args     for `cargo mutants`
#   nextest_args     for the unmutated run

mutants_args=()
for package in ${MUTANTS_PACKAGES:-}; do
  mutants_args+=("--package=$package")
done
if [ -n "${MUTANTS_FEATURES:-}" ]; then
  mutants_args+=("--features=${MUTANTS_FEATURES// /,}")
fi

nextest_args=()
for package in ${MUTANTS_LEFT_PACKAGES:-${MUTANTS_PACKAGES:-}}; do
  case " ${MUTANTS_TEST_EXCLUDE:-} " in
    *" $package "*) ;;
    *) nextest_args+=("--package=$package") ;;
  esac
done
if [ ${#nextest_args[@]} -eq 0 ]; then
  nextest_args=(--workspace)
  for package in ${MUTANTS_TEST_EXCLUDE:-}; do
    nextest_args+=("--exclude=$package")
  done
fi
if [ -n "${MUTANTS_FEATURES:-}" ]; then
  nextest_args+=("--features=${MUTANTS_FEATURES// /,}")
fi
