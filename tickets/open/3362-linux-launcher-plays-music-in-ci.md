---
id: "3362"
title: "CI hears a packed Linux release play a music track from its folder, started through the launcher"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3362 — CI hears a packed Linux release play music, started through the launcher

## Context

3361 made a Linux package's `<bin>` a launcher that runs the program
`<bin>.bin` beside it ([ADR-0193](../../docs/adr/0193-a-linux-package-starts-through-a-launcher.md)).
The program stays in the package's root, so the engine still finds its
pack, music and voices from `std::env::current_exe()`'s parent
(`crates/app/src/pack_file.rs`, `crates/app/src/audio.rs`'s
`folder_beside`). CI's `bench` job checks it with
`tools/export-check/launcher.sh`: Hello, Grid's packed release, started
through the launcher under Xvfb and `strace`, reads its pack and finds a
`music` folder beside its program.

3361's criterion asked for more: that the release **plays a music track
from that folder**. No example or template ships music (Hello, Grid's,
Snake's and Trails' `audio.ron` list none), so 3361 traced the folder
being found, not a track being played, and moved the rest here.

## Nick input

None.

## Scope

**In:**
- A game CI exports for Linux with `--release`, a music track in its
  `audio.ron` that its first screen plays, and its `music` folder shipped
  beside the program (`export.beside`). Prefer a fixture beside Lune Café
  (`tools/export-check/`) or a feature of Hello, Grid's export that adds
  only the track, over changing what Hello, Grid shows or its book
  pictures. The track is the engine's own: a short `.ogg` from
  `tools/sound-parity/corpus` (`music_a.ogg`), or one made by our tools.
- In `tools/export-check/launcher.sh` (CI's `bench` job), that game started
  through its launcher under Xvfb, with ALSA's default device a `file`
  plugin over `null` (`~/.asoundrc`), and the file it writes not silent
  after a few seconds; the trace shows the track's file opened from the
  `music` folder beside the program.

**Out (do not do):**
- Changing the launcher or the package's layout (3361, ADR-0193).
- Sound parity's recordings (`sound-parity.yml`): they measure the
  backends, not a package.

**Estimated size:** about 250 lines (the fixture's files and code 150,
the CI check 60, docs 40).

## Implementation steps

1. Choose the game (a fixture or Hello, Grid's export), add the track and
   its `audio.ron` entry, and ship `music` beside the program.
2. Export it in the `export` job's Linux leg (or in `launcher.sh` from the
   package's artifact) and start it through its launcher as above.
   If 3590 is done, wait with its wait for the trace, not a sleep.
3. Assert the recorded file holds a sample that isn't zero, and that the
   trace opened `<folder>/music/<track>`.
4. Docs: `docs/targets/desktop.md`'s *What a Linux package needs to
   start* names the check.

## Acceptance criteria

- [ ] A packed release (`--release`, its pack and a music folder beside
      the program), started through the launcher, loads its pack and
      plays a track from that folder: CI records sound that isn't silence
      and traces the track's file opened beside the program.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (CI): the run above, failing when the track isn't found
  (try it once with the folder removed, and say in the notes that it
  failed).

## Completion notes

*(Filled in by the session that completes the ticket.)*
