---
id: "2896"
title: "The engine's skill pack listed where agent users look for skills: skills.sh and the Claude Code plugin directories, each listing checked to install the released pack"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2005"]
nick_input: decision
completed:
touches: ["skills/", "docs/releasing.md"]
---

# 2896 — The skill pack listed where agent users look

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 21) found that the two most-starred projects in the new field are
skill packs, not engines: Claude Code Game Studios (43,882 stars, MIT)
and awesome-gamedev-agent-skills (16,907 stars, Apache-2.0, distributed
through skills.sh with a router skill). People who make games with
agents find tools there.

Shuyi's skill pack (`skills/`, 18 skills, also served by the MCP
server) is found only by people who already found the engine. Listing
it is going public in a new place, which is Nick's call (`AGENTS.md`,
*Who decides what*), so this waits for the first release (2005) and
for his answer.

## Nick input

**Decision:** may the engine's skill pack be listed in public skill
directories (skills.sh, Claude Code plugin marketplaces), and from
which release?

## Open questions

- Q1 [product] Which directories? | default: skills.sh and one Claude Code plugin marketplace, both free | open
- Q2 [product] (needs Q1) From the first release, or later? | default: the first release | open

## Scope

**In:**
- For each directory Nick names: what it needs (a manifest, a
  repository layout, a submission), checked on the day and written in
  the completion notes with its URL.
- The manifests in this repository, generated from `skills/` by the
  xtask that already checks the pack, so they can't drift; a check in
  the gates that they match.
- `docs/releasing.md`: the step that updates each listing at a release.
- A smoke test: install the pack from each listing into an empty
  folder and see the skills load (by hand, recorded in the notes, if a
  directory can't be driven from CI).

**Out (do not do):**
- Paid listings, or any directory that needs a contract (D-2026-11-28.31).
- Changing any skill's text for the listing.

## Implementation steps

1. Ask Nick (the `ask-nick` skill) Q1 and Q2.
2. For each directory, read its rules and write what it needs.
3. Generate the manifests; add the gate.
4. The release step; the smoke test.

## Acceptance criteria

- [ ] Nick's answer is recorded in `docs/decisions.md`.
- [ ] Each listing's manifest is generated and checked by the gates.
- [ ] A fresh install from each listing loads every skill (notes say
  how it was tried).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the manifest generator over a fixture pack.

## Completion notes
