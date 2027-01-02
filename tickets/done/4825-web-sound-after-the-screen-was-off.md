---
id: "4825"
title: "A web game's sound comes back after the device's screen was off"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: sign-off
completed: 2027-01-02
---

# 4825 — A web game's sound comes back after the screen was off

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), from a playtest of its
   web build. It has no ticket there.
2. **The job:** a player leaves a web game alone until the tablet's screen
   turns off, wakes it, and the game still has its sound.
3. *(No friction review: a defect.)*
4. **The generic shape:** whenever the browser or the system stops the
   page's audio output, the engine starts it again once the page is shown,
   and tries again until it is heard.
5. **An example from another genre:** a card game left open on a tablet
   while its player makes tea.

**Seen, once:** the game's page on itch.io, in Safari on an iPad, full
screen, with an Apple keyboard. The screen turned off after about a minute
without input. After waking, the game went on with no sound.

**The cause is likely, not proven.** Nobody has reproduced it on a device
with the console open. The iPadOS version isn't known.

**Read in the code:**
- `crates/cli/web/index.html` (lines 102–122) tracks every `AudioContext`
  the page makes and, on `keydown`, `mousedown` and `touchend`, resumes the
  ones whose `state` is `"suspended"`. Safari has one more state,
  `"interrupted"`, which this skips: no key or touch brings such a context
  back.
- `crates/cli/web/sound.js`, `shuyi_sound_hold` (line 316), calls
  `context.suspend()` when the page is hidden and `context.resume()` once
  when it is shown again. Nothing reads the promise, and nothing tries
  again.
- It is called from `App::on_system_event` (`crates/platform/src/app.rs`)
  on `SystemEvent::Suspend` and `Resume`, which come from
  `crates/cli/web/lifecycle.js`: `visibilitychange`, `pagehide`, and
  `pageshow` of a page kept by the browser. The suspend runs inside the
  browser's event. The resume waits for the next animation frame.
- If the screen turns off and the page hears no `visibilitychange`, the
  context is interrupted with no hold, and no `Resume` follows either.
- `idle` (line 213) takes `state === "running"` as proof that the worklet
  plays. With a context that says `running` and stands still, nobody asks
  for the mix: what the game plays waits in the queue.
- `held` is the system's hold only. A game that pauses its sounds
  (`AudioQueue::pause_sounds`, ADR-0056) does it in the mix, never on the
  context. So starting the context again can't wake a paused sound. The
  handler in `index.html` doesn't know of `held`: a context the hold
  suspended is `"suspended"` too, and a key press would resume it.

**Known of Safari:**
- [MDN, `BaseAudioContext.state`](https://developer.mozilla.org/en-US/docs/Web/API/BaseAudioContext/state):
  in iOS Safari, turning the screen off makes the state `interrupted`, and
  the page has to call `resume()`. `suspend()` during an interruption gives
  `suspended`, and `resume()` during one gives `interrupted`.
- [WebKit 281955](https://bugs.webkit.org/show_bug.cgi?id=281955): the page
  is shown again and the context stays `interrupted`. The system refused to
  start the audio session.
- [WebKit 263627](https://bugs.webkit.org/show_bug.cgi?id=263627) and
  [276687](https://bugs.webkit.org/show_bug.cgi?id=276687): the state is
  `running`, `currentTime` stands still and nothing is heard. The first
  report of 276687 tells of a clock that moved without sound; no page can
  see that case.
- [WebKit 276016](https://bugs.webkit.org/show_bug.cgi?id=276016): people
  there got their sound back with `suspend()`, then `resume()`, one of them
  250 ms apart.
- All four were open on 2027-01-02.
- Phaser suspends and resumes its context 100 ms after the page is shown
  (`onGameVisible` in
  [`WebAudioSoundManager.js`](https://github.com/phaserjs/phaser/blob/master/src/sound/webaudio/WebAudioSoundManager.js),
  for [its issue 6829](https://github.com/phaserjs/phaser/issues/6829)).

**Earlier fixes of the web's sound** (2050, 3088) are about the first
sounds after a start. None is about an output the system took away.

**Next to it:** 3507 runs the page's checks in Firefox and WebKit, on
Linux, which has no screen lock. 2407 is phones' browsers as a target.

## Nick input

**Sign-off:** on an iPad, in Safari, open the page the worker gives, press
a key or tap so that the music plays, and turn the screen off with the top
button for ten seconds. Wake it and say whether the music is back, at once
or after the first tap. Do it again after letting the screen turn off by
itself, and once in full screen. CI has no
iPad, so nothing else shows that this worked.

## Scope

**In:**
- On every sign that the page is back (`visibilitychange` to visible,
  `pageshow`, the window's `focus`) and on every key, click or touch, the
  output is started unless it is held, closed or really running.
- **Really running** means `state` is `"running"` and `currentTime` moves.
  Any other state but `"closed"` is resumed, one this code doesn't know
  included.
- A context that says `running` and stands still gets `suspend()`, then
  `resume()` a moment later.
- After the page comes back, a few tries over about two seconds, then one
  at each key, click or touch. Never a loop without an end, and a refused
  promise is caught: no console error.
- The same check while the game plays on, without a hide or a show: another
  tab's sound can take the output too (276687).
- **A held output stays held.** No gesture or timer starts it while `held`
  is set, and a resume that settles late, after a new hold, is undone.
- **No burst.** While the output isn't really running, the mix is treated
  as it is today for a context that doesn't start: it waits `START_MS`,
  then the time that passes is mixed and discarded. So what comes back is
  the game's sound of that moment, after at most the worklet's lead of old
  sound. The start's lead applies again, as after a hold.
- A browser whose context runs sees no new call.
- A `Behaviour:` line. No API change, and no game changes anything: it gets
  this with the release that has it.

**Out (do not do):**
- Sound that plays on with the screen off or the page hidden.
- Keeping the screen on: 4826.
- Closing the context and building a new one. If the sign-off shows that
  nothing less works, stop and write a ticket.
- The longer lead for slow frames: 3389.
- The music's clock against the mix: 4181.
- WebKit in CI: 3507. Moving the plugin to wasm-bindgen: 3331 (parked),
  which takes `sound.js` as it finds it.
- A report or a PR to WebKit (`AGENTS.md`, rule 12).

**Estimated size:** about 400 lines (code 130, tests 220, docs 50).

## Implementation steps

1. In `crates/cli/web/sound.js`, write one function that decides what the
   context needs (nothing, `resume()`, or `suspend()` and `resume()`) from
   `held`, its state and whether `currentTime` moved since an earlier look.
   The plugin's timer already ticks every `IDLE_MS`: look there. Judge a
   clock as standing only after three ticks or more in a row with the same
   `currentTime`, over at least 250 ms. A long gap between two ticks starts
   the count again: after a long frame the page may read an old
   `currentTime` once. A context that has just said `running` counts as
   playing until its clock is judged standing. After that, it counts only
   once the clock moves.
2. Use the same answer in `idle`, in place of `state === "running"`, so
   that a standing context no longer counts as playing.
   `START_MS` counts once from the loss: no try and no gesture starts it
   anew.
3. The tries, to start with: at once, then 250, 750 and 1750 ms after the
   page is back, and 250 ms between a `suspend()` and its `resume()`. Name
   them as constants. The sign-off may change them. Call it from `shuyi_sound_hold(0)`, the three page events and the three
   gestures, all heard by `sound.js` itself. A browser may allow a resume
   only inside the gesture's event, so the gesture's call to `resume()` is
   made there, not at the next tick.
4. In `index.html`, the handler must no longer resume the context
   `sound.js` owns. The other one it tracks is of the old sound plugin in
   `mq_js_bundle.js`, which no build plays through since 3079. If nothing
   needs the tracking, remove it. If something does, make it resume any
   state but `running` and `closed`.
5. Give the fake context in `tools/sound-parity/ring_test.js` a clock,
   promises, and states a test can set. Write the tests below there.
6. Update the contract at the top of `sound.js`, its words in
   `crates/sound-out/src/web.rs`, and `crates/cli/web/README.md` (*The
   engine's own `sound.js`*). `PLUGIN_VERSION` changes only if the
   functions do.
7. Ask for the sign-off. The iPad needs the page over HTTPS, as an
   `AudioWorklet` needs a secure context. `pages.yml` publishes the
   examples only from `main`, so their published page shows the bug before
   the merge and the mend after it. Don't publish an unmerged build for
   this: without one the PR says that no real iPad was tried, and how to try
   it after the merge. Write down the iPadOS version, and the states seen if a Mac's inspector was at
   hand.

## Acceptance criteria

- [x] A context that goes `interrupted` runs again after the page is shown,
      and after a key press alone if no page event came.
- [x] A context whose first `resume()` is refused, or never settles, is
      tried again with no input, and again at the next key, click or touch.
- [x] A context that says `running` with a standing clock is suspended and
      resumed, once per try, and a running one with a moving clock never is,
      also after a frame of two seconds.
- [x] While held, no key, click, touch, page event or timer resumes it.
- [x] After ten seconds without an output, the sounds asked for in that time
      aren't heard together when it comes back.
- [x] With the output running, the calls made on the context are the ones
      made before this ticket.
- [ ] ~~`check.py boot` on the examples shows no new console error.~~
      (not done: dropped, Playwright isn't installed here; CI's `web-render`
      runs it. By hand, Snake's release page logged no error in Chromium.)
- [x] The notes have the sign-off's answer, or say that no real iPad was
      tried.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- `tools/sound-parity/ring_test.js` (node, CI's `sound-parity` job), on a
  fake context: one that goes `interrupted`, with and without a hold; one
  whose first resume fails; one that is `running` with a frozen clock; a
  hold during a retry; the mix discarded while nothing plays, then the
  lead's blocks in order; and a healthy one, with its calls counted. These
  are the guard.
- If `index.html`'s handler stays: a case in
  `tools/web-check/js-tests/index.html`, which needs its script in a file
  of its own.
- Manual, on a real iPad: the sign-off. CI can't do it.

## Completion notes

**Done.** `sound.js` now starts its output again by itself. It hears the
page shown again (`visibilitychange`, `pageshow`, `focus`) and each key,
click and touch, and its 20 ms timer watches the context's clock. A
context in any state but `running` and `closed` is resumed. One that says
`running` while its clock stands for 250 ms is suspended, and resumed after
250 ms. There are four tries over 1.75 s after the page is shown, a hold
ends or an output that had played for a second is lost, then one at each
gesture. Nothing starts a held output, and a resume that settles under a
new hold is undone. While nothing plays, the mix waits two seconds from
the loss and is then discarded, and the start's lead applies again.

`index.html` no longer tracks audio contexts: the bundle makes none, and
its handler would have resumed a held output. Its row of
`crates/app/WORKAROUNDS.md` went with it.

**Nick: no real iPad was tried**, so the cause stays likely, not proven.
After the merge, once the site has published, open Snake's page
(`/examples/snake/` on the engine's site) on the iPad in Safari. None of
the published examples has music, so listen for the sound of eating. Eat
once, turn the screen off with the top button for ten seconds, wake it and
eat again. Do it again after the screen turns off by itself, and once in
full screen. Say whether the sound is back, at once or after the first tap,
and which iPadOS it is. If it isn't, the next step is a new context in
place of the old one, as a ticket of its own.

**Tried by hand** in the desktop app's Chromium, Snake's release build on
`127.0.0.1`, before `main` at c67a3c6c8 was merged in (it changed none of these
files), each call on the context logged and the frames driven by a script,
as the pane was hidden:
- left alone: no call;
- suspended from outside: resumed after 12 ms, running after 37 ms;
- its clock frozen for 1.2 s: suspended after 259 ms, resumed after 260 more,
  and once more while it still stood;
- hidden: one suspend, and no resume on a key or a `focus`;
- shown again: one resume, and the clock moves.
No console error. That run found a second resume in the same look as a
restart's, which was mended.

**After the first CI run:** SonarCloud gave the new code 64 % coverage, as it
saw only what a page ran of `sound.js`. `ring_test.js` covers 124 of its 125
new lines, so the `web-render` job now runs it too and merges what node
measured into the same lcov (`js_coverage.py node`).

**Deviations:**
- A context that did play is tried again without a gesture also where the
  browser lets sound start with none.
- An output lost again within a second of playing gets no new tries of its
  own, so a context that flaps can't make them go on for ever.
- A gesture in the 250 ms between a suspend and its resume does nothing:
  the resume is already coming, and straight after a suspend it may not
  help.

Behaviour: shuyi-cli: a web game's sound comes back by itself after the system took the page's audio output away (a tablet's screen turned off, another tab's sound), and the sounds asked for meanwhile are not heard together
Behaviour: shuyi-cli: `index.html` no longer wraps `AudioContext`, so a context that a page's own script makes isn't resumed on a key, click or touch; `sound.js` starts the engine's own
Guard: `tools/sound-parity/ring_test.js` (CI's `sound-parity` job) takes the output away in each way known, held and not; `only_sound_js_starts_the_audio_context` keeps a second starter out of the page
Book: none, no public item changed, and no chapter speaks of the page's audio context
Skills: none, no schema, template, format or problem code changed
Game: nothing to adopt, `gh search code --repo ibasho-corp/visions-of-shuyi` for `AudioContext` and `sound.js` finds only its history and a list of file names, which stay
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
