# Shuyi Engine against Talos Engine and the newer AI game makers (2026-12-21)

Research for ticket 2934, written **2026-12-21** by five research agents in
one session (Talos; hosted AI game makers; open-source agent engines and
harnesses; Shuyi's own map; a synthesis that spot-checked the decisive
claims), at engine commit `a6eb06252`. It covers what research 2924
([`2924-agentic-engines.md`](2924-agentic-engines.md), 2026-11-28) didn't.
Nothing was installed or run: every fact about another product comes from
its pages, docs or GitHub metadata, read that day, and marketing claims
are reported as claims.

Nick's rule applies throughout (`docs/decisions.md`, 2026-11-28): a
feature a competitor has that Shuyi lacks or does worse is a gap. "Ahead"
appears only where code in this repository shows it. Nothing of Shuyi is
released yet (2005, the first release, is open), so "today" means `main`.

The gaps that had no ticket now have one; [*Tickets filed*](#tickets-filed)
lists them, and the text below still says UNTICKETED where it was written.

---

## 1. What Talos is

Talos Engine (https://talosengine.ai/) is made by Cadarn Inc. It was announced on 2026-12-15 and is at version 0.8.3.

- **What it is:** a closed-source, Rust and wgpu engine, mainly 3D, with a full editor. Every editor action is also an MCP tool for the user's own coding agent: Claude Code, Codex, Cursor, Gemini CLI, Grok, VS Code or any MCP client. It is not a hosted prompt-to-game site.
- **How you get it:** invite-only beta. The editor runs only on Windows 10/11 with a DX12 or Vulkan GPU.
- **Game code:** type-checked TypeScript, hot-reloaded.
- **The pitch:** an agent harness built into the engine. A critic checks every write, a goal-driven playtester walks the game, and replay, desync and profiling tools answer the agent directly.
- **Pricing (verified on /licensing/):**
  - The beta is "free for commercial and non-commercial use". The marketplace page and press say non-commercial, so Talos's own pages disagree.
  - From the target date of 2027-03-01: free under $1M revenue and $3M funding; above that $150 per developer per month. AI agents need no seat. No royalties.
- **Maturity, by its own account:** editor crashes, most systems "below the quality bar". Every benchmark is self-reported, with the method "on request".

| Talos feature | Status |
|---|---|
| 144 agent tools in lazily loaded toolsets, with each toolset's token cost published | Shipped. 144 verified on the docs page; the toolset list is not enumerated on that page |
| `critic.check` on every write (unreachable goals, missing scripts, budgets) | Shipped (verified) |
| `critic.play`: walks each goal with the real controller and reports stuck, soft locks, falls out of the world, dead controls, silent audio | Shipped (verified) |
| `critic.check_ui`: every screen across themes, UI scales and locales | Shipped (verified) |
| `view.compare`, `material.compare`, `asset.fidelity`: checks against a reference image | Shipped (`view.compare` verified) |
| `export.run`: boots the exported executable offscreen and returns its first frame | Shipped (verified) |
| `replay.verify` (hashes per system) and `play.desync` (the tick, system and entity where two runs part) | Shipped (verified) |
| `profile.blame`, `profile.diff`, `profile.explain` | Shipped (`blame` verified) |
| Determinism: a fingerprint every second; nightly 7 scenes × 10 s on one PC; whether across PCs is "not checked yet"; floats or fixed point not stated; replays tied to the engine version | Shipped, narrow (verified) |
| Several agents at once, an activity feed per agent, holds, a diff and one-click revert per change | Shipped in v0.8.0 (claim) |
| 5 to 20 headless instances rendering on the CPU | Claim |
| Live edit of scripts, scenes and shaders that keeps state | Claim |
| `explain.*` lookup tools, llms.txt, a "Copy for AI" single file, an `argus://docs/agent` resource, agent notes | Shipped (docs) |
| One-prompt install through the user's agent (SHA-256-checked MSI, `--connect-ai --for <agent>`) | Shipped (docs) |
| Asset marketplace (~7,298 free assets) that agents search and import in one call, with licence checks | Shipped. The only creator listed is Talos itself |
| `library.generate` (Tripo, paid), `audio.synth` (WAV), `music.add` (paid, on the user's key) | Experimental, off by default |
| No image, sprite or voice generation | Absent |
| Procedural terrain, settlements and roads, real places from map data; Digital Twinning (Enterprise) | Claim (shipped per the features page) |
| 3D: real-time GI, hardware ray tracing, virtualized geometry, clouds, oceans, DLSS 4 | Claim |
| 2D: sprites, tile maps, tile map editor, 2D lighting | Beta |
| Physics, navmesh NPCs, vehicles, particles, positional audio, menus with gamepad focus | Claim, "below the quality bar" |
| Editor: prefabs, GLB/FBX import, Sequencer, animation graph, profiler, plugins | Shipped. The maker says it is weaker than Unity's |
| Rollback multiplayer up to 1,024 players on LAN or tailnet; couch co-op with split screen for 4 | Preview |
| Internet play | Promised for v0.9.0 |
| 5,000-seat relay test | Development branch only |
| Exports: Windows | Stable |
| Exports: Linux | Beta |
| Exports: web (WebGPU) | Preview, not checked on Firefox or Safari |
| Exports: Mac, iOS, Android | Promised for v0.9.0 |
| Exports: consoles | "Later" |
| Dedicated servers, matchmaking, leaderboards, voice chat, cloud builds, modding | Promised, "later" |
| Hosting, store or monetisation tools for games | Absent |

---

## 2. Newly found engines and tools

None of these appears in `docs/` or `tickets/` (I grepped each name).

| Name | Kind | License / pricing | 2D/3D | Traction | Notable |
|---|---|---|---|---|---|
| **Talos Engine** | Local agent-first engine and editor (MCP) | Proprietary; free beta, then $150 per developer per month above $1M | 3D, 2D in beta | Launched 2026-12-15; no user numbers; no public repository | Critic on every write, goal playtester, desync finder, `export.run` |
| **IMMENS** (immens.dev) | AI-native 3D engine | Unknown | 3D | Pre-alpha; early access 2027 | Ex-Epic founders; "not prompt-to-game" |
| **Astrocade** | Hosted prompt-to-game plus a social feed | Proprietary, "always free" | Unstated | $68M raised; claims 10M (or 15M) monthly players | Specialised agents per area, one-tap remix, creator payouts, hosted OAuth MCP |
| **Google Playground** (+ Unity Spark) | Hosted prompt-to-game | Proprietary; weekly token allowance; US, 18+ | 2D/3D | Launched 2026-10-07, experimental | Gallery ranked by play, multiplayer and leaderboards; Spark adds a Unity web editor (waitlist) |
| **Google Labs Pillowfort** | Hosted AI game "canvas" | Proprietary experiment | 2D/3D | Launched 2026-12-03 | Pause the game and draw or pin notes on the frame, then ask; sketch to game; ZIP export |
| **Nilo** | Hosted AI-native 3D engine and editor, remote MCP | Proprietary; usage "Bits" | 3D (MCP also does 2D) | Claims 200k+ creators and 400k+ worlds | OAuth MCP (verified), quote-then-confirm for paid tools (verified), a design document the AI keeps, hosted multiplayer for 32 (verified), exports to Roblox |
| **Gambo** | Hosted prompt-to-game | $25 per month Pro | 2D | Live since late 2025 | Generated tilesets, animation and music; ads "in one command" (reported not live) |
| **Jabali Studio** | Desktop AI studio plus hosting | Proprietary tiers | 2D/3D | Sony-backed; launched Oct–Nov 2025 | Bring your own model; Agent Skills and MCP inside it; "self-healing builds" (claim) |
| **Moonlake AI** | Hosted "generative game engine" | Proprietary; $28M seed | 3D | Open beta, 100 users a day | A neural "skin" over the simulation (Rie); claims "logical determinism" |
| **GDevelop agent + MCP** | Open-source no-code engine with an agent | MIT-based, mixed; AI on credits | 2D/3D | 30k stars | Deterministic gameplay tests the agent writes and runs, also in CI (verified, experimental); restore point before each AI request; local MCP |
| **Ludo.ai** | Asset generation (CLI, MCP, API) | Credits | 2D/3D | Claims 500k developers | Sprite sheets, 8-direction pixel art, Spine rigs, GLB, music, voice |
| **Claude Code Game Studios** | Agent harness / template | MIT, free | Both | **43,882 stars** (verified) | Question round, then a signed-off brief; built/missing/broken audit; generated tuning sliders; seeded regression replay; 49 subagents |
| **awesome-gamedev-agent-skills** | Skill pack with a router (skills.sh) | Apache-2.0 | Both | **16,907 stars** (verified) | Engine-agnostic "Game Loop" with improvement passes; strategy-comparison playtests |
| **Capybara 2.5D** | AI-native TypeScript engine plus hosting | MIT engine | 2.5D | ~200 stars; **abandoned** | Git sync of local and cloud with a conflict file agents read; accounts, saves and multiplayer SDK |
| **BoneDry** | Headless rigging, cloth and animation for agents | MIT, Rust | Both | ~190 stars, 2 weeks old | GBNF grammar for constrained decoding; ablation claims 75% vs 33% pass@1 (self-run) |
| **paprika3d** | three.js MCP plus a plugin | Apache-2.0 | 3D | ~11 stars | Playtesting that reads the scene graph; A/B result 86% vs 66% (self-run); telemetry on by default |
| **gda (godot-agent)** | Godot CLI, skill and MCP | MIT | Both | ~62 stars | One typed model generates the CLI, the schema and MCP; live runtime daemon |
| **Enginewright** / unreal-agent-harness | Unreal MCP / harness | MIT / no license | 3D | 13 / 223 stars | Read-back after every write; `COVERED` on hidden UI clicks; text overflow audit per locale; 3-angle QA |
| **Liminal** | Agent-first C++ engine | MIT | 3D | 7 stars, dormant | Local GGUF LLM and DSP voices in the engine; headless MCP |
| **MindPalace** | Agent-first Rust engine | MIT OR Apache-2.0 | 2D (+ GLES3 3D) | 6 stars | Closest analogue: fixed clock, state hash equal on host and Android, APK size gate, monetisation that compiles out |
| **GameDirector** | Unity/Godot cutscene director | MIT | — | 5 stars | Notes in plain language re-shoot a data timeline |
| **Titan** (be-student) | Rust agent-driven engine | Apache-2.0 | — | 0 stars | Same thesis as Shuyi; no traction |
| **Benchmarks:** GameSWE, UniGameBench, OpenGameEval, Play2Evolve | Papers | — | — | arXiv, Nov–Dec 2026 (unverified) | Judged in the live runtime. GameSWE: ≥31% of failures were agents claiming checks passed |

**Already covered, dropped:**
- ForgeAX is in `docs/research/2924-agentic-engines.md`.
- Genie, Replit Agent, Roblox and UEFN MCP, defold-mcp, FunplayAI, Unreal's MCP plugin and Rosebud are already in 2917, 2923 or 2924.

---

## 3. Shuyi today vs planned

"P" means the ticket's title starts with `Parked:`.

| Area | Shuyi today | Shuyi planned | Talos | Best in the new field |
|---|---|---|---|---|
| Start from nothing (install, first game) | **Behind.** Local Rust toolchain plus a rebuild per code change; two templates; the install script has no release behind it | 4062, 2528, 3498 (Rhai template) | One pasted prompt installs and connects 6 agents | **Behind** Astrocade / Playground / Pillowfort (zero install, in the browser) |
| Prompt-to-game | **Absent** in the engine; a local coding agent drives CLI/MCP | 4004, 4005, 3488 (design.ron), 3716; Studio app crew#3718 (P, done-moved) | Bring your own agent plus critic (11:42 platformer claim) | **Behind** Nilo / Astrocade |
| Agent contract (tools, docs, errors) | **Level.** About 30 CLI/MCP ops, delta answers, problem codes with `explain`, `docs` search, 18 skills, llms.txt | 3789, 3490 (tool budget, cap), 2356, 3711 | 144 tools, lazy toolsets with costs, `explain.*`, notes | **Behind** Talos on breadth; level on form |
| Check on every write | **Partial.** `check`, `lint` and `verify` exist but the agent must call them | UNTICKETED | **Ahead of Shuyi** (`critic.check` on every write) | Enginewright (read-back after write) |
| Goal / playtest agent | **Partial.** `playtest` runs a game's own bots; `verify` plays scenario files; no engine-generic goal walker | 3479 monkey, 3485 playtest-agent skill, 3481, 2731 | `critic.play` | GDevelop (tests the agent writes) |
| UI / locale check | **Absent** | 2353 (pseudo-language walk), 3483 frame lint, 4003 tour | `critic.check_ui` | Enginewright overflow audit |
| Visual compare | Frame-PNG goldens in tests; `compare` A/B GIF | Reference-image tool UNTICKETED | `view.compare`, `asset.fidelity` | — |
| Determinism and replay | **Ahead on evidence** (below): fixed point, floats denied by the layers gate, records with hash per step | 2527/2772 soaks, 2529 peers' desync report | Fingerprint per second; floats unstated; one PC; **finer desync** (system and entity) | MindPalace (cross-device hash, tiny) |
| Bots and balance | **Ahead on evidence:** bot swarms with 95% intervals, `autobalance` | 2113 search bots | Absent | Absent in the field |
| Profiling | `perf` (frame times, spans, heap by tag) | 2325 (P), 2382 | `profile.blame`, `diff`, `explain` | Talos |
| Editor | **Absent** (debug view only) | 2506, 2507, 2508 (all P) | Full editor | Nilo, GDevelop, Pillowfort's on-frame notes |
| 2D rendering | Pixel art: sprites, nine-slice, tint and blends, fades; **no camera, rotation, shapes, particles, shaders or lights** | 2335, 2336, 2103, 2361, 3237, 3325, 4102–4104; camera 1120 (P) | Beta 2D with lighting | GDevelop |
| Real-time movement, collision, physics | **Absent** | 1119, 1122, 2124 (P, D-2026-12-16.6); 1128 rapier2d; 2106 navmesh | Physics, vehicles, navmesh | GDevelop, Nilo |
| 3D | **Absent** | 3101, 3102, 3103 (P); 4101 parked by decision | High-end renderer | Nilo, Moonlake |
| Animation | Clips, tweens, cinematics | 2104, 2105, 1123 (Aseprite) | Animation graphs, Sequencer | Ludo (generated sheets and rigs) |
| Generated assets | Voices only (outside Qwen3-TTS, opt-in) | Refused by D-2026-12-14.9; 2922 (P); deterministic 2299, 2300, 4008, 3802 | Paid Tripo, `audio.synth`, music (experimental) | Nilo / Ludo / Gambo (art, animation, music, voice) |
| Asset library | **Absent** | UNTICKETED | 7,298 free assets that agents can search | Talos; ThreeNative CC0 MCP |
| Audio | Integer mixer, procedural `.sfx.ron`, cues | 3802 tunes, 2384, 2363 | Mixer with positional sound | — |
| Multiplayer | Lockstep (commit-reveal), WebSocket server, rooms; one example | 1141, 1145, 1147 rollback; 1148 accounts (P); split screen via 1120 (P) | Rollback for 1,024 on LAN; couch co-op | Nilo (hosted 32 plus voice) |
| Exports | Windows, Linux, macOS, web, Playdate | 3015 mobile (P), 2407 (P), 3014 and 3016 (P), Steam Deck 3012/3013 | Windows; Linux beta; web preview | GDevelop (web, desktop, mobile) |
| Publish and share | Self-hosted web zip | 3357 `shuyi publish` (own accounts), 2611, 2885 | Static folder | **Behind** Astrocade / Playground (gallery and link) |
| Remix, community, monetisation | **Absent** | 2147 mods, 2552, 1132 (P); 3036 and 3054 (P) | Marketplace only | Astrocade (remix, creator pay); MindPalace (ad and billing toggles) |
| Live code edit | Assets only (2220); code means a rebuild | 3498 Rhai | TypeScript with state kept | Talos, GDevelop |
| License and cost | **Ahead:** MIT OR Apache-2.0, free, no telemetry (LICENSE; D-2026-11-28.32) | — | Proprietary, $150 per seat later | GDevelop (open, AI on credits) |

---

## 4. Gaps

Ranked by value to someone who makes a game by talking to an agent.

1. **The agent can't make a real-time or action game.**
   - **Competitors:** Talos ships physics, navmesh, vehicles and particles (https://talosengine.ai/features/). GDevelop and Nilo make platformers and shooters by prompt.
   - **Shuyi:** no free movement, camera, collision, physics, particles, rotation or shapes. The sprint toward a one-line brief and a finished action game (D-2026-12-14.5) did not land.
   - **Tickets:** 1119, 1120, 1122 and 2124 are **parked** (D-2026-12-16.6, until Crew and Studio are "fully ready"). Open: 1128, 2103, 2335, 2336, 2106. 2104 waits on 1119.
2. **No zero-install, in-browser prompt-to-playable-link path.**
   - **Competitors:** Astrocade, Google Playground, Pillowfort and Nilo all do this (https://www.astrocade.com, https://blog.google/innovation-and-ai/models-and-research/google-labs/try-pillowfort/, https://nilo.io/llms.txt).
   - **Shuyi:** a Rust toolchain and a local agent are required. The playground can't compile.
   - **Tickets:** 3357 (publish to the developer's own accounts), 2611, 3498.
   - **Decision conflict:** a hosted prompt-to-game service, a gallery and game servers conflict with **D-2026-11-28.31** (no service, no hosting, no gallery, no paid model runs) and **D-2026-12-08.1** (nothing sold). The gap stands; closing it needs Nick to revisit those decisions.
3. **No generated art or music.**
   - **Competitors:** Nilo generates text/image/sketch to 3D, motion and sound. Ludo makes sprite sheets, 8-direction pixel art and Spine rigs. Gambo makes tilesets and music. Talos has experimental `audio.synth` and paid music (https://ludo.ai/).
   - **Shuyi:** voices only.
   - **Tickets:** refused by **D-2026-12-14.9** (no image or music models); 2922 is **parked**. Deterministic replacements are open but unbuilt: 2299, 2300, 4008, 3802.
   - **Note:** a person asking an agent for "a good-looking game" gets placeholder shapes today.
4. **No visual editor, and no way to point at the screen.**
   - **Competitors:** Talos, Nilo and GDevelop have full editors. Pillowfort lets the player pause the game and circle or pin notes on the frame.
   - **Tickets:** 2506, 2507, 2508 are all **parked**. On-frame notes are **UNTICKETED**.
5. **No generic goal-driven playtester.**
   - **Competitors:** Talos `critic.play` walks goals with the real controller and reports stuck, soft locks, dead controls and silent audio (https://docs.talosengine.ai/latest/api/tools/index.html). GDevelop's agent writes and runs deterministic gameplay tests (https://wiki.gdevelop.io/gdevelop5/interface/gameplay-tests/).
   - **Shuyi:** bots must be written per game. `verify` plays scenarios the agent writes, which is close to GDevelop's. Nothing finds soft locks or dead controls on its own.
   - **Tickets:** 3479 (monkey), 3485 (playtest-agent skill), 3481 are open. A soft-lock, dead-control and silent-audio report is **UNTICKETED** as such.
6. **No automatic check on every agent write, and no read-back.**
   - **Competitors:** Talos `critic.check`; Enginewright (https://github.com/shanyup/enginewright-unreal-mcp). This matters: GameSWE found at least 31% of failures were agents falsely claiming success.
   - **Shuyi:** **UNTICKETED**.
7. **No asset library agents can search and import from.**
   - **Competitors:** Talos `library.search` and `library.import` with licence checks; ThreeNative CC0 MCP.
   - **Shuyi:** **UNTICKETED**.
8. **No UI check across locale, scale or theme.**
   - **Competitors:** Talos `critic.check_ui`; Enginewright's `text_overflow_audit`.
   - **Tickets:** 2353, 3483, 4003 are open.
9. **Live code edit.**
   - **Competitors:** Talos hot-reloads TypeScript and keeps state.
   - **Shuyi:** every rules change is a Rust rebuild.
   - **Tickets:** 3498 (Rhai template) is open. Hot-swapping rules while keeping state is **UNTICKETED**.
10. **Brief first, and an audit at handover.**
    - **Competitors:** Claude Code Game Studios' signed-off brief and built/missing/broken audit (https://github.com/Donchitos/Claude-Code-Game-Studios); Nilo's design document.
    - **Tickets:** 3488 (design.ron plus `check --design`) is open; 4002 (`verify --complete`) is done.
11. **Mobile.**
    - **Competitors:** Astrocade apps, GDevelop, MindPalace (Android).
    - **Tickets:** 3015 and 2407 are **parked**.
12. **Multiplayer breadth.**
    - **Competitors:** Talos rollback for 1,024 and split-screen couch co-op (https://talosengine.ai/multiplayer/); Nilo hosted for 32 with voice.
    - **Tickets:** 1147, 1145, 1141 are open; split screen is inside 1120 (**parked**); 1148 is **parked**.
    - **Decision conflict:** hosted servers conflict with D-2026-11-28.31. 2618 (hosting the trails server on Oracle's free tier) sits in tension with it.
13. **Finer desync diagnosis.**
    - **Competitors:** Talos `play.desync` names the tick, system and entity, with hashes per system.
    - **Shuyi:** `replay` names the first differing step only (`docs/contract.md` §replay). 2529 covers peers. Hashes per system or entity are **UNTICKETED**.
14. **Profiler with blame.**
    - **Competitors:** Talos `profile.blame`, `diff`, `explain`.
    - **Tickets:** 2325 is **parked**. Ranked causes and diffs are **UNTICKETED**.
15. **Verify the shipped build.**
    - **Competitors:** Talos `export.run` boots the real exe offscreen.
    - **Shuyi:** `verify --complete` checks the web export (its tests in `crates/cli/src/contract/verify/ship/tests.rs`). Booting the native export is **UNTICKETED** as far as I found.
16. **Compare against a reference image as an agent tool.**
    - **Competitors:** Talos `view.compare`.
    - **Shuyi:** **UNTICKETED** (only test goldens exist).
17. **Lazy toolsets and token cost per toolset.**
    - **Tickets:** 3789 and 3490 cap the size. Loading tools on demand is **UNTICKETED**.
18. **Agent bookkeeping: per-agent attribution, holds, one-click revert, a restore point per AI request.**
    - **Competitors:** Talos; GDevelop.
    - **Shuyi:** git only. This is Shuyi Crew's domain, so it is **UNTICKETED** in the engine.
19. **3D.**
    - **Tickets:** 3101, 3102 and 3103 are **parked**; 4101 is parked by D-2026-12-16.6.
20. **Monetisation for games.**
    - **Competitors:** Gambo ads, MindPalace compile-out toggles for AdMob and Play Billing.
    - **Tickets:** 3036 and 3054 are **parked**. Ads and IAP are **UNTICKETED**.
    - **Decision conflict:** platform payouts like Astrocade's conflict with D-2026-11-28.31.
21. **Distribution where agent users are.**
    - **Competitors:** skills.sh with a router skill (16.9k and 43.9k-star projects).
    - **Shuyi:** **UNTICKETED**.
22. **Generated tuning sliders.**
    - **Competitors:** Claude Code Game Studios.
    - **Shuyi:** 2356 (debug console) is near it. Sliders are **UNTICKETED**.
23. **Procedural worlds.**
    - **Competitors:** Talos terrain, settlements and map data; Liminal WFC and shape grammars.
    - **Shuyi:** integer noise only (`shuyi-procgen`); level generators are "to come". I did not find a ticket.
24. **Hosted MCP with OAuth, nothing to install.**
    - **Competitors:** Nilo, Astrocade.
    - **Decision conflict:** this conflicts with D-2026-11-28.31.
25. **Lower-value items, all UNTICKETED:** a stream or presentation view, a GBNF grammar of the contract, quote-then-confirm (moot while Shuyi runs no paid tools), and a neural skin (Moonlake; ruled out by D-2026-12-14.9 in spirit).

---

## 5. Parked work that keeps Shuyi behind (questions for Nick)

1. D-2026-12-16.6 parked free movement, the camera, collision and the top-down stage (1119, 1120, 1122, 2124, 3610) and hits, projectiles and waves (2185–2187) until Crew and Studio are "fully ready". Talos, GDevelop and Nilo let an agent make an action game today. Should these unpark now rather than wait for Crew and Studio?
2. Should the editor (2506, 2507, 2508) stay parked while every competitor in this sweep offers a visual surface? A smaller step would be a frame you can draw notes on, for the agent (Pillowfort-style).
3. The 3D slice (3101, 3102, 3103, 4101) is parked. Is 3D still in scope at all, given that Talos, Nilo, Moonlake and IMMENS are 3D-first?
4. 2922 (generated art and music research) is parked and D-2026-12-14.9 refuses image and music models. Do you want to revisit this, or accept "deterministic art only" as a permanent visible gap?
5. Mobile (3015) and phones' browsers (2407) are parked. Should the web build at least run on phones?
6. The frame profiler (2325) is parked, while Talos's agent gets ranked blame. Unpark it?
7. Achievements and leaderboards (3036, 3054) and accounts (1148) are parked. Unpark any of them?
8. D-2026-11-28.31 rules out hosting, a gallery and hosted servers. Is that still the line, now that the most-used tools (Astrocade, Playground, Nilo) win on "a link in one prompt"?

---

## 6. Where Shuyi is genuinely different (with evidence)

- **Determinism is enforced, not just tested.**
  - `tools/layers.ron` sets `floats: false` for simulation crates (denying `clippy::float_arithmetic`), and `cargo xtask check-layers` checks it.
  - The gates run golden tables on wasm32, so the same results are checked on a second target.
  - Talos does not say whether it uses floats, checks 10 s per scene on one PC, and says across PCs is "not checked yet".
  - Records carry a hash per step and a build stamp. `replay` gives the first differing step and the step of a panic (`docs/contract.md` §replay; test `the_first_difference_is_the_first_step_that_differs_or_only_one_has` in `crates/cli/src/contract/replay.rs`).
  - **Not ahead:** Shuyi also refuses another build's record (SH3007) unless `--any-stamp`, much like Talos's version lock. Talos's desync localisation is finer.
- **Statistical balance testing.** `playtest` judges each bot's success against a band with a 95% interval and runs tries on every core, and `autobalance` searches knobs (`docs/contract.md` §playtest, §autobalance). I found nothing equivalent in any competitor in these sweeps.
- **Licence and cost.** MIT OR Apache-2.0, no royalties, seats or credits, and no telemetry even opt-in (D-2026-11-28.32). Against that:
  - Talos is proprietary, with $150 per seat coming.
  - Nilo, Gambo, Ludo and the GDevelop agent charge by use.
  - paprika3d has telemetry on by default.
- **Playdate export** (`targets/playdate.ron`, `shuyi export playdate`). No competitor targets a handheld.
- **Procedural SFX as text** (`crates/assets/src/sfx.rs`, ADR-0144), deterministic. Talos's `audio.synth` is comparable but experimental.

Everything else Shuyi has, the field has as well or better.

---

## 7. Unverified claims and limits of this research

- **Verified by me:**
  - Talos: licensing (including the beta being commercial on that page), the 144 tools and the ten named tools, and the determinism page's scope.
  - GDevelop's gameplay tests: the harness API, fixed step, CI runs, AI-written tests, the experimental label.
  - Nilo: OAuth MCP, `confirm_quote` with the 10-minute expiry, 32 players, the design document (it belongs to the in-editor AI, not stated for the MCP), and the creator and world counts (self-reported).
  - GitHub figures for Claude Code Game Studios (43,882 stars, MIT), awesome-gamedev-agent-skills (16,907, Apache-2.0) and ForgeAX.
- **Unverified (from the sweeps' sources only):**
  - Talos: benchmarks (2–3× faster, the 11:42 platformer), the 1,024 rollback players and 5,000-seat test, the server-cost claims, the marketplace count, the hub flags, the multi-agent features, the CPU-rendered instance counts. Talos's own pages contradict each other on beta commercial use.
  - Astrocade user counts (10M vs 15M) and creator earnings.
  - Moonlake's "logical determinism".
  - Jabali's "self-healing builds" and Gambo's MCP/API.
  - Every self-run quality number: BoneDry, paprika3d, Claude Code Game Studios.
  - All arXiv benchmark ids and results, and the sponsor "Mable".
  - IMMENS's features.
- **Shuyi-side limits:**
  - Ticket coverage comes from grepping titles and bodies in `tickets/open/`; a gap marked UNTICKETED may be buried inside a larger ticket's body.
  - "Partial" judgements on `patch`, `check` and `verify --complete` come from `docs/contract.md` and test names, not from running the tools.
  - The Shuyi map's verdicts (e.g. "research 2924 says only Vitric matches") are the repository's own assessment.
  - Nothing of Shuyi is released, so every "ships today" means unreleased `main`.
- **Not done:** I ran nothing hands-on. No competitor was installed or run, and no common task was compared head-to-head. Talos is invite-only, and the hosted tools need accounts.

---

## Tickets filed

Ticket 2934's work filed one ticket for each gap above that had none and
no decision against it:

| Gap | Ticket |
| --- | ------ |
| 4. Point at the screen | 4066: notes pinned on a paused frame |
| 5. Dead controls, silent audio | 4065: `shuyi monkey` reports dead actions and silent cues |
| 6. A check on every write | 4064: each write answers with what `check` finds after it |
| 7. An asset library agents search | 3854: `art-pick --find` |
| 13. Finer desync diagnosis | 4314: `replay` names the parts of the state that differ |
| 14. Profiler with blame (the part not parked) | 4069: `perf --against` |
| 15. Verify the shipped build | 3388: `verify --complete` boots the native export |
| 16. Compare against a reference image | 4067: `compare --reference` |
| 17. Lazy toolsets with costs | 4068: the MCP server loads tools by group |
| 21. Distribution where agent users are | 2896: the skill pack in agent skill directories (Nick decides) |
| 22. Tuning sliders | 4154: knob sliders in the debug view |

Not filed, and why:

- Gaps 1, 3, 4 (the editor), 11, 12 (split screen, accounts), 19 and 20:
  their work is parked or refused by a decision; section 5's questions
  are for Nick.
- Gaps 2 and 24 (hosted prompt-to-game, hosted MCP) and platform payouts
  conflict with D-2026-11-28.31; they wait for Nick to revisit it.
- Gap 9 (live code edit): 3498's Rhai template reloads rules while the
  game runs.
- Gap 10 (brief first, audit at handover): 3488 and 4002.
- Gap 18 (per-agent attribution and revert): Shuyi Crew's domain.
- Gap 23 (procedural worlds): 2119, parked.
- Gap 25: low value; not filed.

