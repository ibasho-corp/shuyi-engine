---
id: "2567"
title: "check-skills and the no-examples copy read links with a Markdown parser, as check-links does"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2567 — `check-skills` and the no-examples copy read links with a Markdown parser, as `check-links` does

## Context

Found by an analysis of the engine for areas that do the same job twice
(2026-10-28). The links of Markdown are found in three places, two of
them by hand in `crates/cli/src/skills.rs`:

- **`links_in`** (line 811): `shuyi check-skills` reads each skill
  file's links with it, and `link_problem` (line 842) says what is wrong
  with each target (a file not in the pack, a link that leaves the pack,
  a fixed page on the engine's `main`). It scans the prose of each line
  (from `split_code`, line 721) for `](` and takes everything up to the
  next `)`. That misreads three kinds of link:
  - a link with a title, `[a](b.md "A title")`: the target read is
    `b.md "A title"`, and `check-skills` reports "no such file in the
    skill pack" for a file that is there;
  - a target with parentheses, `[a](notes(1).md)`: the target read is
    `notes(1`, the same wrong report;
  - a reference link, `[a][r]` with `[r]: ../../docs/x.md` on a line of
    its own: never read, so a link that leaves the pack passes, though a
    game gets only the pack (1134).

  A second loop (lines 824–836) adds every URL of the engine's
  repository on a line, in code too; it is right as it is.
- **`unlinked_examples`** (line 163): for `shuyi new --no-examples`,
  `Skill::without_examples` turns each link to a worked example into its
  words with it. It has the same hand-written scan, so it keeps a link
  with a title or a reference link to an example that the copy leaves
  out, and it rewrites links inside code. No skill in `skills/` has such
  a link today (searched on 2026-12-22), so this is latent.
- **`cargo xtask check-links`' `relative_links`**
  (`crates/xtask/src/links.rs:333`): reads the same links with
  `pulldown-cmark` (`Parser::new(text).into_offset_iter()`, every
  `Tag::Link` and `Tag::Image`, the line counted from the event's offset),
  so titles, parentheses, angle brackets and reference links are read as
  Markdown reads them.

`pulldown-cmark` is already in `Cargo.lock` (0.13.6, through
`crates/xtask/Cargo.toml:18`, with `default-features = false`), and its
own dependencies there are `bitflags`, `memchr` and `unicase`. Its
license is `MIT` (its `Cargo.toml`), which ADR-0002 §8 allows and
`deny.toml`'s `allow` list has. Its default features are `getopts` (the
binary's options) and `html` (the renderer, `pulldown-cmark-escape`);
neither is needed. `tools/layers.ron` gives `shuyi-cli` `outside: Any`,
so no line there. A game's `tools` feature builds `shuyi-cli`
(`templates/shuyi-default/base/crates/game/Cargo.toml.tmpl`), so the
parser compiles into each game's tool build: CI's `compile-times` job
measures that.

Amended 2026-12-22 (audit): `unlinked_examples` joined the scope, without
which the first criterion could not be met, and the line numbers moved.

## Nick input

None.

## Scope

**In:**
- `crates/cli/Cargo.toml` depends on `pulldown-cmark = { version =
  "0.13", default-features = false }`, the same requirement as xtask's,
  so `Cargo.lock` keeps one copy, with a comment line saying what it is
  for (`check-skills`' links).
- **One private helper** in `skills.rs` over
  `Parser::new(text).into_offset_iter()`: for each `Tag::Link` and
  `Tag::Image` (inline, reference and autolinks), its byte range, the
  range of its words and its `dest_url`, trimmed. Links in code are not
  links.
- `links_in`'s first loop is that helper's targets, each with its line
  counted from the range's start as xtask does. Its doc comment says it
  reads the links as Markdown does.
- `unlinked_examples` puts a link's words in the place of its range when
  its target is an example, by the rule it has now (`is_example` of the
  target from the skill's folder), and copies everything else byte for
  byte. A reference link's definition line stays: with no link using it,
  Markdown shows nothing and the parser gives no link.
- The second loop of `links_in` (the engine's URLs anywhere on a line)
  and its rule of not adding a URL already found on that line stay as
  they are. So does `split_code`: `commands_in` still uses it.
- **For the game:** no API change (all these functions are private).
  `check-skills` stops reporting a link with a title or with parentheses
  that is fine, and starts reporting a reference link that leaves the
  pack or names a missing file; a game that checks its own skills can see
  the second kind. The skills `--no-examples` writes today don't change.
- **Either order with 4026:** if 4026 is done, keep its rule for links to
  the `example/` folder and to another skill's example, now on the
  parser's links, and its property green; if not, nothing to do (4026
  adds them).

**Out (do not do):**
- `crates/xtask/src/links.rs`: it checks the repository's files on
  disk, and percent-decodes targets; `shuyi-cli` doesn't depend on
  xtask, and the two calls are a few lines each. Leave it.
- Percent-decoding targets or checking `#anchors` in `link_problem`.
- Links written in HTML (`<a href>`), which neither check reads.
- Moving `commands_in` or `split_code` onto the parser.

## Implementation steps

1. Add the dependency to `crates/cli/Cargo.toml` (above), and check
   `cargo tree -p shuyi-cli -e normal -i pulldown-cmark` shows one 0.13
   with no `getopts` and no `pulldown-cmark-escape`.
2. Before changing the code, write the `--no-examples` copy of each skill
   of `Pack::embedded()` to a scratch folder, to compare with in step 5.
3. In `crates/cli/src/skills.rs`, write the helper and call it from
   `links_in` and `unlinked_examples`. Update their doc comments.
4. Add the tests below in `crates/cli/src/skills/tests.rs`.
5. Compare the copies with step 2's: the same bytes. Say so in the
   completion notes.
6. Run `cargo shuyi check-skills skills --tickets tickets/open`; fix any
   link in `skills/` it now reports.
7. Run the gates.

## Acceptance criteria

- [ ] `grep -nF 'find("](")' crates/cli/src/skills.rs` finds nothing.
- [ ] `cargo tree -p shuyi-cli -e normal -i pulldown-cmark` lists one
      `pulldown-cmark` 0.13, and `cargo tree -p shuyi-cli -e normal`
      has no `getopts` and no `pulldown-cmark-escape`.
- [ ] The tests below pass, and every existing test in
      `crates/cli/src/skills/tests.rs` and `crates/cli/tests/it/skills.rs`
      passes unchanged.
- [ ] The `--no-examples` copy of every skill of the pack is the same
      bytes as before the change.
- [ ] All gates in the `run-gates` skill pass, `cargo deny check` and
      `cargo xtask compile-times --budget` among them.

## Tests required

- Unit (`crates/cli/src/skills/tests.rs`, with its `good`, `pack` and
  `found` helpers): a skill whose body links an existing
  `references/a.md` as `[t](references/a.md "A title")` and an existing
  `references/b(1).md` as `[p](references/b(1).md)` reports nothing; a
  reference link `[r][out]` with `[out]: ../../docs/contract.md` reports
  "the link leaves the skill pack" on the line of `[r][out]`; a link in a
  code span or a fenced block is still not read.
- Unit, `without_examples`: `[x](example.ron "The example")` and a
  reference link to `example.ron` become their words; the same link in a
  fenced block is untouched; the copy passes `check`.
- The existing `a_link_must_name_a_file_of_the_pack_and_never_main`,
  `a_code_span_that_wraps_is_still_code_and_a_lone_backtick_ends_with_its_paragraph`
  and
  `a_skill_without_its_examples_keeps_the_rest_unlinks_them_and_says_where_they_are`
  pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
