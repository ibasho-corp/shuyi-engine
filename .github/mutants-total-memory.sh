#!/usr/bin/env bash
# Runs a command (a `cargo mutants` run of .github/workflows/mutants.yml)
# in a cgroup of its own whose memory, all its processes together, is
# capped at `MUTANTS_TOTAL_MEMORY` (ticket 3587).
#
# `mutants-memory-cap.sh` caps each test process, which turns one test that
# allocates without end into a failed test. But a shard runs two mutants at
# once, each with nextest's four test threads: eight capped processes could
# still hold more than the runner's 16 GB together, and the runner would be
# lost before any of them reached its own cap. Past the total, the kernel
# ends the cgroup's largest process (a test that grows without end), nextest
# reports its test as killed, and the mutant is caught; the runner itself,
# outside the cgroup, keeps its memory. Swap is left out, so a leak meets the
# cap at once instead of slowing to the swap's pace first.
#
# GitHub's Ubuntu runners use cgroup v2 with the memory controller on, and
# give the job passwordless sudo, which a new cgroup and moving into it need.
set -euo pipefail
total="${MUTANTS_TOTAL_MEMORY:?the workflow sets the total, like 12G}"
group=/sys/fs/cgroup/shuyi-mutants
sudo mkdir -p "$group"
echo "$total" | sudo tee "$group/memory.max" > /dev/null
echo 0 | sudo tee "$group/memory.swap.max" > /dev/null
echo "$$" | sudo tee "$group/cgroup.procs" > /dev/null
echo "mutants-total-memory: $(cat /proc/self/cgroup), memory.max $(cat "$group/memory.max")"
exec "$@"
