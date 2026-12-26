//! A WebSocket echo server on 127.0.0.1, to try a game's online play by
//! hand: every connection gets each of its messages back,
//! text as text and binary as binary, in order, until it closes.
//!
//! ```text
//! cargo run -p shuyi-app --example ws-echo --features net -- 7000
//! ```
//!
//! Then a web build opened with `?server=ws://127.0.0.1:7000` connects to
//! it through `shuyi::net::page_server()`. End its process to stop it: each
//! open link sees its close. The port is the first argument, 7000 without
//! one.
//! A desktop tool only: it does nothing on the web.

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::net::TcpListener;
    use std::process::ExitCode;
    use std::thread;

    use tungstenite::Message;

    let port = match std::env::args().nth(1).map(|arg| arg.parse::<u16>()) {
        None => 7000,
        Some(Ok(port)) => port,
        Some(Err(error)) => {
            eprintln!("ws-echo: the port isn't a number from 0 to 65535: {error}");
            return ExitCode::FAILURE;
        }
    };
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("ws-echo: can't listen on 127.0.0.1:{port}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let address = listener
        .local_addr()
        .map_or_else(|_| format!("127.0.0.1:{port}"), |a| a.to_string());
    eprintln!("ws-echo: listening on ws://{address}");
    for stream in listener.incoming().flatten() {
        let peer = stream
            .peer_addr()
            .map_or_else(|_| "?".to_owned(), |a| a.to_string());
        thread::spawn(move || {
            let mut socket = match tungstenite::accept(stream) {
                Ok(socket) => socket,
                Err(error) => {
                    eprintln!("ws-echo: {peer}: no WebSocket: {error}");
                    return;
                }
            };
            eprintln!("ws-echo: {peer} connected");
            let mut echoed = 0_u64;
            loop {
                match socket.read() {
                    Ok(message @ (Message::Binary(_) | Message::Text(_))) => {
                        if socket.send(message).is_err() {
                            break;
                        }
                        echoed += 1;
                    }
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
            eprintln!("ws-echo: {peer} gone after {echoed} messages");
        });
    }
    ExitCode::SUCCESS
}

#[cfg(target_arch = "wasm32")]
fn main() {}
