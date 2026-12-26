#!/usr/bin/env bash
# cargo's runner for the test binaries of the mutants workflow
# (.github/workflows/mutants.yml, ticket 3587): it runs one test binary
# with its memory capped, so a mutant that makes a loop allocate
# without end fails its test (the allocator's "memory allocation of …
# failed" aborts it), instead of filling the runner's memory until GitHub
# reports the whole shard as a lost runner.
#
# The cap is on the data segment (`ulimit -d`, RLIMIT_DATA: the private
# writable memory a process maps, the heap's included), not the address
# space (`ulimit -v`): under a 2 GiB address space the preview server's
# tests, which hold about 65 threads, failed, since every thread's malloc
# arena and stack is reserved there whether used or not.
#
# cargo and nextest run every test binary through
# `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER`, and nothing else: rustc,
# the linker and the build scripts stay uncapped. A process a test spawns
# (a `cargo build` of a fixture) inherits the cap, each process on its own.
set -euo pipefail
ulimit -d "${MUTANTS_TEST_MEMORY_KIB:?the workflow sets the cap in KiB}"
exec "$@"
