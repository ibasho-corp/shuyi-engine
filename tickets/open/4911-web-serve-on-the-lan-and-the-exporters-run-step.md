---
id: "4911"
title: "`shuyi web --serve` on the local network, `shuyi export web --run`, and the book's server on the shared reader"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2528"]
nick_input: none
completed:
---

# 4911 — `shuyi web --serve` on the local network, `shuyi export web --run`, and the book's server on the shared reader

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

Split from 2528 on 2027-01-01, so that the page which shows a change comes
first (`docs/research/first-hour.md`). 2528's text has each part whole: read
its bullets on `--lan`, on 3004's run step, on 2522's bridge and on
`cargo xtask book-pad`.

## Nick input

`None.`

## Scope

**In:**
- `--lan`, with its address, its warning and its `Host` rule, as 2528 has it.
- `shuyi export web --run` through the same server, with `dev` off.
- 2522's bridge started by `--serve --link`.
- `cargo xtask book-pad` on `crates/cli/src/http.rs`, its own reader gone.

**Out (do not do):**
- A QR code (2407).

## Implementation steps

1. `--lan` in `web::parse_args` and `web/serve.rs`, with 2528's tests for it.
2. The web exporter's `run`, in `crates/cli/src/export/web.rs`.
3. The bridge, in `web/serve.rs`.
4. `crates/xtask/src/book_pad.rs`: remove its `read_request` and `Response`.

## Acceptance criteria

- [ ] `--lan` prints the address and the warning, and a page opened by that address loads.
- [ ] `shuyi export web --run` serves the exported folder with no dev script in it.
- [ ] `grep -rn "fn read_request" crates/xtask/src/book_pad.rs` finds nothing, and its tests pass unchanged but for paths.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the `Host` rule with and without `--lan`. Integration: the exporter's run step on port 0.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
