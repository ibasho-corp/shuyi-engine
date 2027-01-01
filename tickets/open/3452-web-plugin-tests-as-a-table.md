---
id: "3452"
title: "A new JS plugin of the web build is one row in the shell's file list and one row in one test table, and a plugin with no row fails"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3452 — A new JS plugin is one row, and one row in one test table

## Context

The redundancy sweep of 2026-11-28 found that `crates/cli/src/web.rs`
(the tests at lines 1728–2305 today) tests each JS plugin with the same
three tests, copied:

- that the plugin provides exactly the functions its Rust side imports;
- that its version matches the Rust constant;
- that `index.html` loads it in the right place (for example
  `index_html_loads_sound_js_between_the_bundle_and_the_game`).

The plugins are gamepad, mouse, languages, sound, net, player files,
page files, pack file and storage: nine, about 450 lines. (Pack file has
one test for its imports and its version together, at line 2109.) One
table over (JS file, Rust source, import prefix, plugin name, version
constant, load position) is about 120 lines. The per-plugin extra checks
stay as small extra tests: sound's `fill` export, the import counts, and
net's cap on messages.

The list of the shell's files is copied too. `SHELL` (name and text) and
`SHELL_NOTICES` (name and origin) hold the same 12 names in the same
order, and a test keeps them equal.
`package_copies_wasm_and_writes_the_shell` writes 11 of the names a third
time.

Four open tickets each add one more such plugin, and would each add
three more test copies (about 40 lines each) and a row in each list: 3068
(the clock), 3043 (the lifecycle), 2377 (reduced motion) and 3229
(context loss). (3062 adds no plugin.)

Amended 2026-12-22 (audit): the shell's two parallel lists become one, and a plugin with no row in the test table fails.

## Nick input

None.

## Scope

**In:**
- **One list of the shell's files:** `SHELL` becomes a table of
  `ShellFile { name, text, origin }`, in the same order, and
  `SHELL_NOTICES` goes. `origin` stays written by hand, not worked out
  from `notices::FILES`: a vendored script with no row there must fail
  the test, not pass as the engine's own. The packaging test loops over
  `SHELL`, and the two vendored scripts' header lines stay asserted word
  for word.
- **One table-driven test set** in `web.rs` for every plugin, and the
  plugin's extra asserts kept as their own tests.
- **The guard:** each `.js` file of `SHELL` with `Origin::Engine` has a
  row in the test table, or is named in a short list of scripts that are
  no plugin, with why (empty today).
- **The open tickets that name `SHELL_NOTICES`** (`grep -rln
  SHELL_NOTICES tickets/open`): this PR rewrites their step to the one
  row.
- **From 3043 (done):** `lifecycle.js`'s three copied tests become a row.
  The version's also compares its two codes, and the order's says it loads
  before `storage.js`: keep both.
- **Either order with 3068, 2377 and 3229:** if one is done,
  its plugin becomes a row and its three copied tests go. If not,
  nothing to do (it adds a row, as its clause says).
- **Either order with 2435** (the web page's key codes): if 2435 is done,
  its script is one more row, and its copied tests go. If not, nothing to
  do (it adds a row).
- **Behaviour:** none.

**Out (do not do):**
- Merging the plugins into one JS file: their versions would be
  coupled.
- Changing `index.html`'s load order, or the files' order in `SHELL`.

**Estimated size:** about 650 lines changed (about 500 removed, 150
added), estimated.

## Implementation steps

1. Make `SHELL` the one list, and point `shell_works`, the packaging and
   the tests at it.
2. Write the table, the three table tests and the guard.
3. Delete the per-plugin copies, keeping the extra asserts.
4. Check that a wrong version or a missing function in one row fails,
   naming the plugin.
5. Edit the open tickets that name `SHELL_NOTICES`.

## Acceptance criteria

- [ ] `grep -c "fn index_html_loads_" crates/cli/src/web.rs` is 1 (the
      table's test), and `grep -rn SHELL_NOTICES crates tickets/open`
      finds only this ticket.
- [ ] Changing one plugin's version constant fails the table test with
      that plugin's name.
- [ ] Guard: taking one plugin's row out of the test table fails, naming
      its file.
- [ ] A build's `dist/web` and its `NOTICES.txt` are the same bytes as
      before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the table over every plugin, the guard, plus the kept extra
  asserts.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
