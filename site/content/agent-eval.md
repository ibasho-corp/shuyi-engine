+++
title = "The agent eval"
description = "How well a coding agent makes a game with Shuyi Engine: each task's pass rate, minutes, cost and lines added, run by run of the eval."
template = "agent-eval.html"
+++

Before each release, CI gives Claude Code each task of the engine's
eval, a small game to make from a prompt, with the engine's tools and
docs, and grades the game it makes through the engine's own checks. Each
task runs three times at a release, as the same prompt passes one week
and fails the next: the pass rate is what counts, and a week with one
graded run is marked *indicative*. Before 0.1.0 each task ran once.

The numbers are each week's medians over its graded runs. The minutes
run from the agent's start to its exit; the cargo minutes are the part
spent in cargo, building and testing. The cost is Claude Code's own
estimate of a run's price: the eval runs on a subscription, where it
measures the share of the plan a run takes, not a bill. The lines are
those the agent added to the new game. A run's transcript and its notes
are never published.

How the eval and its tasks work:
[`evals/README.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/evals/README.md).
