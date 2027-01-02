# The first hour: what a one-prompt browser game shows, and the same game built twice

Asked by Nick on 2027-01-01: does the engine give an agent an environment
that helps it build a game, or does it slow it down against one prompt for a
three.js page? Ten agents studied one public recording and built the same
small game twice. The tickets that follow from it are in
[`ROADMAP.md`](../ROADMAP.md), *What 0.3.0 and 0.4.0 hold*, and name the
moments below by their time.

## The recording

A streamer with no programming background dictates one prompt for about seven
minutes and gets a 3D driving game in the browser, then changes it for two
hours with an audience playing (<https://youtu.be/sYgkrAKuTdg>, 58 minutes,
cut). Times in brackets are the video's. Clock times were read from the
pictures, so they are good to a minute or two.

| Time | What happened |
| --- | --- |
| [2:34–9:40] | One spoken prompt: a car that drives freely, eats, grows, splits; a noise for each contact; three songs |
| [10:24–10:42] | Asks to play it with others. A private link is there at once, and kept up to date |
| [12:42] | First play, liked at once. He is told it took 15 minutes; the PC's clock says about 26 |
| [12:50–13:42] | First complaints: too slow when big, wants a boost |
| [19:26–20:46] | Twice the speed, a dash every ten seconds, a map three times bigger |
| [19:40] | About 50 minutes in, the board still says one agent is working |
| [21:43] | The link goes public, about 43 minutes after the private one |
| [22:27], [30:34], [49:01], [55:35] | Nothing left to eat; too hard at the start; an empty map; power-ups too strong |
| [35:00–36:00] | Trees out; bigger food, events and four power-ups in |
| [37:46–40:40] | Ten cars, ten colours, fifteen steps of growth: five agents, two cars each |
| [40:40], [51:13], [56:10] | New versions he doesn't see; players told to refresh; saves thought lost |
| [50:07], [56:13] | Bombs to be taken out, and asked for again |

**What made it fast.** One agent wrote the first version. The many came
later, on work that came in separate files. A change took 12 to 20 minutes to
reach him, mostly work waiting for one shared publish, so compiling was not
his limit. He never asked for a library: the agent chose one it knows by
heart, with nothing to install or compile.

**What made it fun.** One verb with a visible result, a hunter that becomes
food, a reply to every contact, and a new toy every few minutes. Many of his
fixes were numbers.

**What went wrong.** Things he had taken out came back, or stayed. Hits felt
wrong. Crashes with a crowd. These are what an engine with checks can catch.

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

## What follows

- **The first ten minutes:** a start that already moves, and a page that shows
  a change by itself. No picture of ours will be faster than a page that
  compiles nothing.
- **From the second request on:** one scenario for each thing asked for, a
  picture of any moment and a playtest in one command each. This is where the
  engine can win, and nothing has shown yet that it does.
- **The strict checks** come when the game is worth keeping.
- **The proof** is 2935: six runs, six requests each, faults counted, and the
  result published either way.

3D and hundreds of players stay in 0.4.0.
