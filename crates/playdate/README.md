# `shuyi-playdate`

Runs a Shuyi Engine game on the Playdate: its buttons and crank, its 1-bit screen, its saves and
its sound, on Panic's SDK. It plays no voice clips yet, shows no picture on the loading card, and
its speed and memory haven't been measured on a device.

It is `shuyi-platform`'s `Platform`, without `std`. A game names it from its `playdate` feature and says how
it starts with `shuyi_playdate::main!`; `shuyi export playdate` builds and
packs it. How to make a game for it is in
[`docs/targets/playdate.md`](../../docs/targets/playdate.md), and the choices
behind it in ADR-0062.

| Path | What |
| ---- | ---- |
| `shim/shim.c` | The SDK's entry point and one small C wrapper per SDK call, compiled against the installed SDK's `pd_api.h`, whose text the exporter writes beside its objects |
| `src/sdk.rs` | `Sdk`, the SDK's calls as a small trait: the tests' fake (`src/fake.rs`) and the device's real calls implement it |
| `src/backend.rs` | `Playdate`, the `Platform` |
| `src/driver.rs` | `Driver`, the update callback's body around `App::frame`; its tests run the whole loop on the fake |
| `src/report.rs` | `RunReport`, the opt-in run report: its timings, the reads of the load, and its lines |

| `src/input.rs` | The buttons and the crank; the only file that names buttons |
| `src/display.rs` | The frame buffer and its changed rows, the card and the errors |
| `src/storage.rs` | The game's saves on the SDK's files, which pass the power-cut suite over the fake |
| `src/audio.rs` | `Speaker`, the shared player's `Backend` on the SDK's sample and file players; its tests run on the fake |
| `src/stack.rs` | The arithmetic of the game's own stack: its high-water mark, its red zone, the guard on a nested call. `src/device/game_stack.rs` is the switch itself |
| `src/device/` | Only with `--cfg shuyi_playdate_sdk`: `Sdk` on the real SDK, the allocator, the panic handler, the stack switch. The only `unsafe` |

Without that cfg the crate builds on any machine, so the workspace's host
builds and tests never need the SDK. It is a cfg and no cargo feature: a build
with `--all-features` has `std`, whose panic handler the SDK's would clash
with.
