//! The server over real sockets on 127.0.0.1: each test starts its own on
//! a free port, with `Dots` (or a test game of its own), and plays it
//! with WebSocket clients. One test program; each file is a module.

mod common;
mod http;
mod limits;
#[cfg(target_os = "linux")]
mod memory;
mod play;
mod proxy;
mod stdout;
