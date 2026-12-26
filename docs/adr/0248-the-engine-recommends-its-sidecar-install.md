# ADR-0248: What the engine ships may recommend Shuyi Crew and Shuyi Studio as a sidecar install, from one text in one file, and never needs them

- **Status:** Accepted
- **Date:** 2026-12-20
- **Related tickets:** 4062 (this), game#1483 (the game pins its own
  Shuyi Crew)
- **Amends:** ADR-0214 §2 (what the engine ships may name them to recommend them, and still never needs them); ADR-0214 §5 (the guard lets one file of `crates/` name them)
- **Governs:** `crates/cli/src/contract/doctor/sidecar.rs`,
  `crates/cli/src/contract/doctor.rs`, `crates/cli/src/contract/new.rs`,
  `crates/xtask/src/siblings.rs`, `site/static/install.sh`,
  `site/static/install.ps1`, `docs/crew-pins.md`,
  `crates/xtask/src/crew/ledger.rs`, `crates/xtask/src/crew.rs`

## Context

ADR-0214 §2 kept every name of Shuyi Crew and Shuyi Studio out of what the
engine ships (its crates but `xtask`, the templates, the skill pack but a
pass-through), and §5's guard, `cargo xtask check-siblings`, failed any
mention there. `docs/crew-pins.md` promised projects that pin the engine
the engine's own Shuyi Crew pin: where it is and its form, a change to
either a `Breaking:` line.

On 2026-12-20 Nick decided otherwise ([`decisions.md`](../decisions.md),
*Shuyi Crew and Shuyi Studio are a sidecar install the engine recommends,
never one it hands on*): "we just recommend it as a sidecar install, they
shouldn't be tied together though, but on shuyi new or cargo install shuyi
engine it should tell them to use Shuyi Crew / studio for best results".

- `D-2026-12-20.1`: the engine never hands Shuyi Crew on. A project
  installs it itself and pins its own release; developing the engine
  still requires it at the engine's pin (ADR-0214 §1 and §3 stand).
- `D-2026-12-20.3`: `shuyi new`'s closing lines, an optional check of
  `shuyi doctor` (shown, never a failure), the install scripts' last
  lines, and the install sections of the README, the `shuyi` crate's
  page and the website recommend them, and say how to install them.

Cargo has no post-install step for a package, so `cargo install` can't
print anything; the install script and the README are the install path
that carries the message instead.

## Decision

**1. Recommend, never need** (amends ADR-0214 §2). What the engine ships
may *name* Shuyi Crew and Shuyi Studio to recommend them, in the places
`D-2026-12-20.3` lists and nowhere else, and still never *needs* them:

- no Cargo edge from a shipped crate or a template to their packages
  (ADR-0214 §3's rule and its check stand);
- no engine command installs or downloads them: `shuyi setup` plans only
  the failed checks that aren't optional, and the doctor's row leaves the
  check's `install` (the command setup runs) empty, naming the commands in
  its `help` as every other optional row does;
- nothing behaves differently with or without them but that row, which is
  `optional` and so never fails `doctor` nor brings `SH1003`;
- no file a new game gets names them: the closing lines are `shuyi new`'s
  output, not a file it writes, and `--json` and the MCP server's `new`
  answer carry no field for them.

**2. One text, in one file.** `RECOMMENDATION`, in
`crates/cli/src/contract/doctor/sidecar.rs`: the prose ("For best
results, …", what each is in one clause, "no game needs them"), then each
install command on its own line, indented by two spaces
(`cargo install shuyi-crew --locked`, `claude plugin install shuyi-studio
--marketplace ibasho-corp/shuyi-crew`, from Shuyi Crew's
`studio/README.md`). The same file holds `doctor`'s row, `shuyi-crew`,
which passes with `shuyi-crew --version`'s first line, and their tests.
`new` and `doctor` reach it by a path that names neither sibling.

- `shuyi new`'s text ends with it, after a blank line.
- `site/static/install.sh` and `site/static/install.ps1` print it last,
  line for line, after their `shuyi-install: ` mark.
- `README.md`'s install section and the book's quick start
  (`site/content/learn/book/quick-start.md`) carry its prose as one
  paragraph, however wrapped, and each command as a line.
- `shuyi-cli`'s and `shuyi`'s manifests set `readme = "../../README.md"`:
  their crates.io pages are the README, which had no page text before.

A test in the file holds each copy to the text: the scripts' last lines,
and the docs' paragraph and commands. The text holds no quote, `$`,
backtick or backslash, so the scripts print it as written.

**3. The guard** (amends ADR-0214 §5). `cargo xtask check-siblings` keeps
failing a mention in `crates/` but `crates/xtask/`, and in `templates/`,
but for an exact list of files, `RECOMMENDS` in
`crates/xtask/src/siblings.rs`, which holds the one file above. A file
beside it, another file of its crate, or the same path in another crate
still fails, and a test says so. The scripts and the docs are outside the
folders the guard reads, so they need no entry. The skill pack's rule
(ADR-0214 §2's pass-through) is unchanged.

**4. The engine's pin is its own.** `docs/crew-pins.md` no longer promises
projects the place or the form of the engine's pin: a change to either is
no `Breaking:` line. The pin, its watcher and the `crew` job are the
engine's development (ADR-0214 §1, §3; ADR-0232), as before. The ticket
lint read any edit of that file as a pin move, which must add a section;
it now lets a PR that keeps every section and adds none change the words
above them (`check_kept` in `crates/xtask/src/crew/ledger.rs`). A pin
moved without its section still fails, as the ledger's last section is
held to the pin, and a `Crew pin:` PR must add its own section
(`check_pin_pr` in `crates/xtask/src/crew.rs`).

## Consequences

- A developer who starts with the install script or `shuyi new` learns of
  Shuyi Crew and Shuyi Studio and how to install them; one who never
  installs them builds, runs and ships as before, and `doctor` passes.
- A change of their install commands is one edit of one text and its
  copies, which the test points at. The book's quick start went over its
  word cap by the section, and its cap rose with that reason.
- The guard reads words, so a second place that wants to recommend them
  is a new entry in `RECOMMENDS`, in a PR that says why; the list can't
  grow by a looser match.
- The game moves its Shuyi Crew by its own pin (`D-2026-12-20.2`,
  game#1483), not by moving its engine pin.

## Alternatives considered

- **A word allowance (a mention that opens "For best results").** It
  would let any file of a shipped crate recommend them in its own words,
  and the text would drift; the ticket asked for an exact list.
- **Allow `new.rs` and `doctor.rs` whole.** Two large files, each free to
  name them anywhere; one small file that holds only the recommendation
  keeps the allowance as narrow as the decision.
- **Fill the doctor row's `install`.** The field is what `shuyi setup`
  runs, as the contract's schema documents it; an optional row with one
  would read as a step setup takes, against the rule that no engine
  command installs them.
- **Print it from `cargo install`.** Cargo runs no step after installing
  a package.
