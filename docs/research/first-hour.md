# The first hour: what a one-prompt browser game shows, and the same game built twice

Asked by Nick on 2027-01-01: does the engine give an agent an environment
that helps it build a game, or does it slow it down against one prompt for a
three.js page? Ten agents studied one public recording and built the same
small game twice. The tickets that follow from it are in
[`ROADMAP.md`](../ROADMAP.md), *What 0.3.0 and 0.4.0 hold*, and name the
moments below by their time.

## The recording

A streamer dictates one prompt for nine minutes and gets a 3D driving game in
the browser, then changes it for almost two hours with an audience playing
(<https://youtu.be/sYgkrAKuTdg>, 58 minutes, cut). Times in brackets are the
video's. On 2027-01-02 twenty more agents read the uncut streams of that
month; what they corrected is in the table, whose clock times come from a
timer on his screen and are good to a few seconds.

| Time | What happened |
| --- | --- |
| [2:34–9:40] | One spoken prompt: a car that drives freely, eats, grows, splits; a noise for each contact; three songs |
| [10:24–10:42] | Asks to play it with others. A private link, solo only, is there 2½ minutes later; the upload itself took 43 seconds |
| [12:42] | First play, liked at once. He is told it took 15 minutes. It took 25½ from sending the prompt; a solo build had run since minute 20 |
| [12:50–13:42] | First complaints: too slow when big, wants a boost |
| [19:26–20:46] | Twice the speed, a dash every ten seconds, a map three times bigger |
| [19:40] | 48 minutes in, the board shows one agent at work: a lull, after 18 had built the first version |
| [21:43] | The online link goes public, 47 minutes after the private one and 70 after the prompt. About 18 of them went to hosting accounts and sign-in |
| [22:27], [30:34], [49:01], [55:35] | Nothing left to eat; too hard at the start; an empty map; power-ups too strong |
| [35:00–36:00] | Trees out; bigger food, events and four power-ups in, 10½ minutes after he asked |
| [37:46–40:40] | Ten cars, ten colours, fifteen steps of growth: five agents, two cars each, seen after 19½ minutes |
| [40:40], [51:13], [56:10] | Updates he doesn't see, held for one shared restart; players told to refresh; about a fifth of the saves not carried over, the cause never settled |
| [50:07], [56:13] | Bombs to be taken out; asked again 8 minutes later, before that update had shipped. Then he wanted them back, changed: nothing else beat a giant |

**What made it fast.** Eighteen agents wrote the first version in ten
parts, and one of them only joined the others' work. A change took 6 to 27
minutes to reach him, mostly 10 to 20: 6 to 10 of agents' work, then a wait
for the batch to ship, then up to 9 while he played something else. So
compiling was not his limit. He never asked for a library: the agent chose one it knows by
heart, with nothing to install or compile.

**What made it fun.** One verb with a visible result, a hunter that becomes
food, a reply to every contact, and a new toy every few minutes. About one in
six of his later requests was a number, one in four without the online ones.

**What went wrong.** He couldn't tell what had shipped. Hits felt wrong. The
server fell twice in the first five minutes with a crowd.

## The rest of the month

The uncut streams, timed the same way:

- **First play:** 49 minutes after the prompt at the median of one evening's five
  browser games, from 26 to 73. His most polished
  browser game, a light-bike arena made from one prompt and never changed,
  took 40 to a link and 46 to a play.
- **A change:** 12 to 18 minutes at the median until he saw it, and 69 % of
  that wait he spent in another project.
- **Six prompts sent in one evening** gave four games that were kept. Two that
  were finished reached nobody: one waited for a paid server, one for him.
- **What the good ones share** isn't brightness: two of five are dark. Something
  fills the whole picture, several colours are at work, the lettering is heavy
  and large, and every event answers in several ways at once.
- **What sank the others:** too many mechanics at once, a first goal nobody
  understood, a game that could not be finished, no sound.

## The same game, twice

One prompt, one agent each, one run each, on 2027-01-01: a car seen from
above in an arena, 30 computer cars, a dash, bombs, a list of the largest, a
small map, sounds and music. Then the video's own changes.

| | Bare three.js | Shuyi 0.1.1 |
| --- | --- | --- |
| All the code written | about 2 min | 10 min |
| Playable | about 2 min 20 s | 16.6 min |
| Playable in a browser | the same | 26.3 min |
| Everything asked for | about 7 min | 31 min |
| A change, until seen in the browser | 7 to 47 s | 5 to 6 min as shipping builds |
| Lines | 426 | 1,710 |
| Read before starting | nothing | about 170 KB of docs pages |

**Read it with care.** One run each, by agents that know both tools. The
three.js start is estimated by about two minutes. Shuyi's compiles ran on a
processor held at 100 % by other builds, with four jobs at low priority, so
its minutes are far above a quiet machine's. The time to write an edit is in
neither row of changes.

**Where Shuyi lost the time:**

- the compiler: 18.5 of the 21 minutes between the last line and the last
  item done;
- `--release` for every look in the browser. A plain `shuyi web` rebuilt in 20
  to 25 s where the shipping build took about 4 min;
- music: a `.wav` refused, then an `.ogg` that passed each check and was a 404
  on the web;
- a painter of 252 lines, since nothing turns a picture or glows;
- an example in the docs whose `Layer` is another type than the prelude's.

Its looks were not behind. Side by side, both games read as finished.

**What three.js hid.** A burst cost a big car almost nothing in every
version, the death screen stayed over a live player, and a frame took 39 ms
to draw once the map had grown. No picture showed any of it: counting did. It
also needed 15 numbers in 11 places for "three times bigger, twice as fast".

**A third run,** on 2027-01-02: the light-bike game's prompt in three.js, by one
agent, on the same busy PC. First picture after 5 min 46 s, first play after
7 min, six changes done after 18½, 678 lines. It made 13 faults of its own, and
found 7 of them only by looking. A late frame took 37.6 ms on the processor's
own graphics. Nobody has played it.

## What follows

- **The first ten minutes:** a start that already moves, and a page that shows
  a change by itself. No picture of ours will be faster than a page that
  compiles nothing.
- **From the second request on:** one scenario for each thing asked for, a
  picture of any moment and a playtest in one command each. This is where the
  engine can win, and nothing has shown yet that it does.
- **The strict checks** come when the game is worth keeping.
- **The proof** is 2935: six runs, seven requests each, faults counted, and the
  result published either way.

3D and hundreds of players stay in 0.4.0.
