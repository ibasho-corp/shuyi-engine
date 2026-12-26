---
id: "3743"
title: "Shipped skill text is linted: a gate fails a skill in skills/ or .claude/skills/ that pipes a download into a shell, names a host off an allowed list, holds something shaped like a secret, or names one machine's home folder"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3743 — Shipped skill text is linted

## Context

The engine ships skills to every game (`skills/`, the `shuyi-*` pack,
read through the MCP's `skill://` resources), and keeps its own in
`.claude/skills/`. An agent follows a skill's text as instructions, so a
line there that downloads and runs a script, or names a host, runs on
every machine that reads it. Today the skill gates check that a skill's
worked examples build (`cargo xtask skill-examples`) and that the docs
map's rules are kept (`cargo xtask docs-rules`, 3534). Nothing reads the
text for unsafe commands.

Ticket 2925's report (`docs/research/2925-skills-as-glue.md`, row 62)
found such a check in Everything Claude Code's packaging (MIT). It
refuses a skill with a host not on an allowed list, a download piped
into a shell, a secret, an absolute home path, a symbolic link, bad
front matter or a duplicate name. Nick chose it on 2026-12-03
(`docs/decisions.md`, *which of others' agent habits the studio's loop
takes*).

## Nick input

None.

## Scope

**In:**
- **`cargo xtask skill-text`** over every Markdown and script file under
  `skills/` and `.claude/skills/`. It fails on:
  - a download piped into a shell or an interpreter (`curl … | sh`,
    `iwr … | iex`, and their kin);
  - a URL whose host is not in `tools/skill-hosts.ron`, a list that
    starts with the hosts the skills name today, each with why;
  - a string shaped like a secret (a GitHub, cloud or API token prefix,
    a private key header);
  - an absolute path into one user's home (`C:\Users\<name>`,
    `/home/<name>`, `/Users/<name>`);
  - a symbolic link;
  - a skill whose front matter lacks `name` or `description`, or whose
    `name` is used twice.

  Each failure names the file, the line, the rule and the fix. A line
  that must break a rule says so in an allow entry in
  `tools/skill-hosts.ron` with its reason, never inline.
- The check joins `cargo xtask gates --fast` beside `docs-rules`, and
  runs when a path under either skills folder changes.

**Out (do not do):**
- Judging what a skill tells an agent to do, beyond these patterns.
- Skills from outside this repository.

**Estimated size:** about 350 lines (code 150, tests 150, data and docs
50).

## Implementation steps

1. The file walk and the rules; one message per rule.
2. `tools/skill-hosts.ron` seeded from today's skills; fix or allow
   what the first run finds.
3. The gate row and its trigger paths.
4. Tests.

## Acceptance criteria

- [ ] Each rule fails on a fixture line and names the file and line.
- [ ] Today's `skills/` and `.claude/skills/` pass, each allow entry
      carrying a reason.
- [ ] `cargo xtask gates --fast` runs it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each rule, failing and passing.
- Integration: the check over a temporary skills folder.

## Completion notes
