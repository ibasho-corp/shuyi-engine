# `shuyi-server`

Shuyi Engine's headless server backend: a `Director`'s rooms of a
fixed-tick game, served over WebSocket on one port, with `/healthz` and
`/stats` beside it
([ADR-0155](../../docs/adr/0155-real-time-rooms-a-server-broadcasts-each-steps-inputs.md)
§5). The rooms, the director and their wire are `shuyi-net`'s, pure; this
crate is the I/O around them: tokio on one thread, the sockets and the
clock. It holds no rule, and never a window: `tools/layers.ron` keeps
`shuyi-app`, `shuyi-ui` and macroquad out of it.

**Not for the open internet yet.** A client that leaves and joins again, or
opens links again and again, can make a server send a round's whole history
each step. Keep a server off the open internet until the release that fixes
this.

A game owns its server binary. It reads its settings, often a RON file
(`ServerConfig::from_ron`), and calls `shuyi_server::run(config, game)`,
which serves until a SIGTERM or a Ctrl-C, then sends every player the
room's `Closing` frame and returns. The crate's docs list `/stats`' fields,
which a watcher reads, and the limits: sockets in all and per address,
the longest message, the messages a second, the frames waiting for a
player that stopped reading, and the proxy in front, if any.

**Rule 13:** a game depends on this crate only from its own `server`
feature, off by default, so no client build reaches tokio or a socket
server (trails' `trails-server`, 2789).

| Path | What |
| ---- | ---- |
| `src/lib.rs` | `run`, `Server` and its `Handle`, `ServerError`; the docs of the port, `/stats` and the limits |
| `src/config.rs` | `ServerConfig`, `Proxy` and `ProxyHeader`, and their RON |
| `src/serve.rs` | A run: the state the tasks share, the accept loop, the stop signals, `/healthz` and `/stats` |
| `src/conn.rs` | One socket's task: its head, its route, and a player's WebSocket joined to the director's task |
| `src/hub.rs` | The director's task: the connection tasks as one `Transport`, and the loop at the game's steps a second |
| `src/http.rs` | The request head, the routes and the address a request counts as, pure |
| `src/limits.rs` | The caps on sockets, in all and per address |
| `src/logger.rs` | The stdout logger `run` installs when the binary set none |
| `tests/it/` | The server over sockets on 127.0.0.1, with `Dots` and a test game of big steps |
| `tests/signals.rs` | A SIGTERM's stop, on Unix |

Not here: TLS and the monthly cost guard (2640), the deployment (2618)
and watching it (2619), a relay (1141), and a referee for turn games
(1146).
