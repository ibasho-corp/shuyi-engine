---
id: "4821"
title: "Parked: Shuyi export ios signs the app and sends it to TestFlight, from a run started by hand or by a tag"
type: feature
milestone: "Parked: export targets"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["4817", "4818"]
nick_input: setup
completed:
---

# 4821 — Shuyi export ios signs the app and sends it to TestFlight, from a run started by hand or by a tag

> **Parked**: phones are parked (`docs/decisions.md`, D-2026-11-08.8 and
> D-2026-11-28.29). Nick asked for this ticket to be written, not started.
> Whoever unparks it, on his word, sets `status: todo` and drops `Parked:`
> from the title. Nothing in the release under way waits for it.

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.7): phones are in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), played with the pointer
   alone on the desktop and the web, which wants to ship on iPhone first
   and Android second. The request is this engine ticket, one of the seven
   that split 3015 (parked): 4817, 4818, 4819, 4820, 4821, 4822 and 4823.
2. **The job:** a developer without a Mac starts one run and gets the new
   build on their iPhone.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the App Store's signature and upload as a step of
   the `ios` exporter. Each developer brings their own account, as 3051
   (parked) plans for macOS and Windows.
5. **An example from another genre:** any game with an `ios` export.

GitHub bills macOS minutes to a private repository, at $0.062 each on
2026-12-30 (<https://docs.github.com/en/billing/reference/actions-runner-pricing>).
So a build runs when it is asked for, never on a pull request.

## Nick input

**Setup** (Nick, or any game's developer, each on their own account):

1. Join the Apple Developer Program (a yearly fee; read the price that day).
2. In App Store Connect, make the app's record with the id in `shuyi.ron`.
3. Make an App Store Connect API key with the role the docs page names, and
   download it: Apple shows it once.
4. Put the key, its id and the issuer's id in the game repository's secrets,
   under the names the docs page gives.
5. Install TestFlight on an iPhone, and add its Apple account as a tester.

## Scope

**In:**
- **`shuyi export ios --sign`** makes a signed archive for the App Store, and
  **`--upload`** sends it. Without them nothing changes from 4817.
- **Credentials** come only from environment variables with fixed names:
  `SHUYI_APP_STORE_KEY` (the `.p8` key in base64), `SHUYI_APP_STORE_KEY_ID`,
  `SHUYI_APP_STORE_ISSUER` and `SHUYI_APPLE_TEAM_ID`. One error names all
  the missing ones, and no value is ever shown. An empty value counts as
  missing.
- **Certificates:** Xcode's own signing with the API key, if it works on a
  hosted runner, so no developer needs a Mac to make a certificate. If it
  doesn't, a `.p12` file and a provisioning profile, and the docs say how to
  make both on Windows and Linux.
- **Secrets stay hidden:** every value, and its decoded text, is taken out of
  the tools' output. A key's file is made for the run, readable by its user
  alone, and deleted at the end, after a failure too.
- **The build number** only grows: `app.build` from `shuyi.ron`, or a higher
  one that the run gives. A number already used is refused before the build,
  with the next free one.
- **The store's question on encryption** is answered in the app's properties
  from a field of `shuyi.ron` that the developer sets. Without it the export
  fails and names the field; it never guesses.
- **A workflow in the game template**, `ios.yml`, started by hand or by a tag
  the game chooses, on one macOS runner, with a time limit and one run at a
  time. It has no `pull_request` and no `schedule`. The run's summary says
  the minutes used.
- After the first build that installs, `ios.ron`'s `status` changes.

**Out (do not do):**
- sending a version to the public store, its text and its pictures;
- macOS and Windows signatures (3051, parked);
- a rented Mac.

**Estimated size:** about 900 lines (code 450, tests 300, docs 150).

## Implementation steps

1. Reading the credentials and hiding them, with tests.
2. Signing on a hosted runner; write down which way worked.
3. The build number, the encryption answer and the upload.
4. The template's workflow and the docs page.

## Acceptance criteria

- [ ] A run started by hand puts the example in TestFlight, and it installs on an iPhone.
- [ ] No secret's value, in base64 or decoded, is in the log of a run that works or of one that fails.
- [ ] A missing variable, a used build number and a missing encryption answer each fail before the build, and say what to do.
- [ ] The template's workflow can't start from a pull request, and a test holds that.
- [ ] After a failed run no key's file is left.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the credentials from a map; what is hidden; the next build number; the workflow's triggers.
- Integration: a run by hand on a macOS runner, linked in the completion notes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
