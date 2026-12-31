---
id: "3076"
title: "A panic on the Playdate leaves a crash report, written without allocating and offered at the next start"
type: feature
milestone: "Engine: Playdate"
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3010", "3046"]
nick_input: none
completed:
---

# 3076 — A crash report on the Playdate

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

**From 3010 (done):** `shuyi-playdate`'s panic handler
(`crates/playdate/src/device/panic.rs`) writes the panic's message to the
SDK's error screen and console. 3010 left writing a
`shuyi_platform::crash::CrashReport` there to this ticket, since 3046
wasn't done when 3010 landed. **From 3046 (done):** the report, its key
(`crash_key`), `parse` and `keep_newest` are in
`shuyi_platform::crash`, which builds without `std`
([ADR-0079](../../docs/adr/0079-crash-reports-one-panic-hook-per-backend-writing-through-the-games-storage-offered-once-and-the-games-record-added-on-native.md)).

What the code says about the way there (read 2026-12-22):

- **The usual path allocates at every step.** Running out of memory panics
  too, and the handler can't tell which panic it has, so it allocates
  nothing (its comment says so). `CrashReport::new` and `to_text` build
  `String`s, `crash_key` formats one, `SdkStorage` writes a `.tmp`, a
  `.bak` and a rename, and `Device::write_data` makes a C string on the
  heap (`c_string`). None of them can be used in the handler.
- **What it can use:** `FixedText` (`crates/playdate/src/text.rs`), a C
  string of a fixed size; and the shim's `pd_file_open_write`,
  `pd_file_write`, `pd_file_flush` and `pd_file_close`, which take C
  strings and bytes. `FixedText` writes nothing more after its first
  overflow, so a long message would lose what comes after it, the closing
  `)` too, and the report wouldn't parse.
- **There is no wall clock.** The `Sdk` trait has `millis()` alone, which
  the shim reads from `getCurrentTimeMilliseconds`. `offer_last_crash`
  skips a report whose `when` isn't above the last one offered, so a
  `when` from `millis()` would hide a later crash that came sooner after
  its start.
- **Offering is done already.** `App`'s load calls `offer_last_crash` on
  every backend's storage and fills `Setup::last_crash`. **From 3095
  (done):** only a report with `fatal: true` is offered
  ([ADR-0083](../../docs/adr/0083-a-crash-report-says-whether-the-panic-ended-the-game-and-only-those-are-offered.md)),
  and one without the field reads as `true`.
- Nothing in `crates/playdate` calls `keep_newest`, and `panic.rs` is
  compiled for the device only, so a host test can't reach code in it.

Amended 2026-12-22 (audit): the scope now says how a report is written
with no heap and with a real time, and drops the offering, which `App`
does.

## Nick input

None.

## Scope

**In:**
- **`crates/playdate/src/crash.rs`**, built on the host too, with no
  allocation in it:
  - `write_report(out: &mut FixedText<N>, message, location, when)` writes
    the report's RON by hand: `version` (`REPORT_VERSION`), `when`,
    `message`, `location`, `engine` (`ENGINE_VERSION`) and `target`
    (`playdate`). `CrashReport` defaults every other field. No backtrace
    and no record;
  - the message and the place are escaped as RON strings (`"`, `\`, line
    ends and other control characters) and each is capped on its own at a
    whole character, before the buffer is full, so the closing `)` always
    fits. Pick `N` (about 1 KB) and check that the game's stack, on which
    the handler runs, has room;
  - `report_name(when)` gives `crash-<when>.ron` as a `FixedText`: the
    file `SdkStorage` reads for `crash_key(when)`.
- **The shim gains one call**, `pd_epoch_ms`: the SDK's time since its own
  epoch, moved to 1970. Check the call and its epoch in the SDK's
  documentation on the day.
- **The handler** writes the file straight into the data folder with the
  four file calls, no `.tmp` and no `.bak`, and then shows the error screen
  as today. It does so for every panic, so there is one path.
  - It ignores every failure. Whether the SDK's own file calls allocate
    when the heap is full isn't known: check the documentation, and say
    what was found. A file cut short doesn't parse, and is skipped.
  - A static flag stops a panic inside the handler from writing again: it
    goes on to the error screen.
- **The newest reports stay.** `Playdate::storage`
  (`crates/playdate/src/backend.rs`) calls `keep_newest` as it hands the
  storage over, at each start, never in the handler: 5, as `shuyi-app`
  keeps on native (`CrashReports::new`).
- **Docs.** `docs/platform-backends.md`'s *Panics* section says how the
  Playdate writes its report and why not through its storage, and
  `docs/targets/playdate.md` says where the file is.

**Out (do not do):**
- Sending a report anywhere.
- Offering it to the game, or what the game shows: `App` does the first,
  and the second is the game's.
- The frame, the top screen and the log's lines in this report: a ticket
  if a crash can't be read without them.

**Estimated size:** about 300 lines (code 130, tests 130, docs 40).

## Implementation steps

1. Read `shuyi_platform::crash`, the *Panics* section of
   `docs/platform-backends.md`, `text.rs`, `storage.rs` and the shim.
2. Write `crash.rs` with its host tests, then `pd_epoch_ms`.
3. Call them from the handler, and `keep_newest` from `Playdate::storage`.
4. The docs, then the gates.

## Acceptance criteria

- [ ] `CrashReport::parse` reads what `write_report` wrote for a message
      with quotes, backslashes, line ends and a two-byte character, and for
      one far longer than fits, and gives the message back (its beginning,
      for the long one) with its place and `fatal: true`.
- [ ] `write_report` and `report_name` make no allocation, counted by a
      counting allocator in a host test.
- [ ] Over the fake SDK's files, a file written under `report_name` is
      offered as `Setup::last_crash` at the next start, once; two crashes
      in two runs are both offered.
- [ ] Six reports in the data folder are five after a start.
- [ ] A debug panic in the Simulator leaves the file and still shows the
      error screen, or the completion notes say why it wasn't run.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the escapes, the caps, the name, no allocation.
- Integration: a report offered through `App`'s load over the fake SDK;
  the newest five kept.
- Manual: the Simulator, as above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
