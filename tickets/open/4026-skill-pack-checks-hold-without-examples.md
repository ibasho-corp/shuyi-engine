---
id: "4026"
title: "A skill pack that passes check-skills passes on every no-examples copy shuyi new makes: a metamorphic property, fixing two latent broken links"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4026 — A skill pack that passes passes on its no-examples copy too

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

`shuyi new --no-examples` copies the skill pack without the worked
examples (`Pack::without_examples`, `crates/cli/src/skills.rs:99`), and
turns each link to an example into plain words (`unlinked_examples`,
lines 163-190). The engine checks the full pack (`check`, line 483); a
game made without examples checks its copy. 3995 found the class once (a
500-line cap passed on the pack and failed on the copy) and fixed it by
example.

Two more cases pass on the pack and break on the copy, traced in the
code:

1. A link to the folder, `[..](example/)`. The target resolves to
   `example`, and `is_example("example")` (lines 151-159) is false, so
   `unlinked_examples` keeps the link. In the pack, `link_problem`
   (lines 880-891) accepts it, because files start with `example/`. The
   copy drops `example/*`, so the link is broken.
2. A link to another skill's example, `../other/example.ron`. The `..`
   leaves the skill's folder, so `inside` is false (line 182) and the
   link is kept, but the copy deletes the other skill's example.

## Nick input

None.

## Scope

**In:**
- A metamorphic property: a clean `check(pack)` implies a clean
  `check(pack.without_examples())`.
- The fix of the two cases.
- **Either order with 2567:** if 2567 is done, `unlinked_examples` finds
  its links with a Markdown parser: make this fix in its rule for which
  targets are examples, and draw titled and reference links in the
  generator too; if not, nothing to do (2567 keeps this rule and property
  when it changes the reader).

**Out (do not do):**
- Start options (2568): no counterexample, and `check_start`'s examples
  cover it.
- Changing which files are examples.

## Implementation steps

1. In `crates/cli/src/skills/tests.rs`, write a generator of packs: 1..4
   skills, each with a `SKILL.md` of 480..=500 lines, optional
   `example.ron`, `example-<name>.ron` and `example/` files, a
   `reference/x.md`, and links drawn from: its own example, `example/`,
   `./example/x.rs`, `../other/example.ron`, `reference/x.md`, a URL;
   some links inside code fences.
2. Property: if `check(&pack, ..)` has no problems, then
   `check(&pack.without_examples(), ..)` has none.
3. Fix `unlinked_examples` to treat a link to the `example/` folder, and
   a link to another skill's example, as example links (unlinked in the
   copy); or make `link_problem` refuse them in the pack. Choose the
   one the property and the existing tests accept, and say which in the
   PR.
4. Keep 3995's 499- and 500-line cases and the two cases above as fixed
   cases.

## Acceptance criteria

- [ ] A pack with `[see](example/)` and one with `[see](../other/example.ron)`
      either fail `check` on the pack, or pass on both the pack and its
      copy.
- [ ] The property holds over 512 cases, and fails on today's code
      (checked before the fix).
- [ ] 3995's cases keep their results.
- [ ] Guard (AGENTS.md rule 14): the property in `shuyi-cli`'s skills
      tests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the metamorphic pack property.
- Unit: the fixed cases in step 4.

## Completion notes

*(Filled in by the session that completes the ticket.)*
