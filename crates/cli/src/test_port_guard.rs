//! The guard: no test finds "a port nothing listens on" by binding a
//! listener, reading its address and dropping it before it connects.
//! Another test running beside it could bind the port in between
//! (`crate::test_port` says how), so such a test holds one with
//! `test_port::Refused`. Test code is found as `test_exe_guard` finds it.
//! A listener caught is one whose address is read straight off its bind
//! (the listener a temporary, dropped at once), or one a `let` binds whose
//! only uses read its address and drop it, the address then used after
//! the drop. A listener handed elsewhere and dropped escapes it.

// Ticket 4237.

use std::fs;
use std::path::{Path, PathBuf};

use crate::test_exe_guard::{ROOTS, rust_files, test_lines, test_modules};

/// The files left out: the helper, and this guard, whose tests hold the
/// lines it finds.
const LEFT_OUT: &[&str] = &["test_port.rs", "test_port_guard.rs"];

/// How many lines a binding or a chain may spread over and still be
/// found.
const SPAN: usize = 4;

/// The name a `let` binds a listener to, if `text` (a statement,
/// lines joined) starts as one: `let [mut] name[: type] = …TcpListener::bind(`.
fn bound_listener(text: &str) -> Option<&str> {
    let name = let_name(text)?;
    let value = text.split_once('=')?.1;
    let call = value.split(';').next().unwrap_or(value);
    call.contains("TcpListener::bind(").then_some(name)
}

/// Whether `text` reads a listener's address straight off its bind,
/// dropping the listener at once: `TcpListener::bind(…)` then, past
/// any `.unwrap()`, `.expect(…)` or `?`, `.local_addr(`.
fn chained(text: &str) -> bool {
    text.match_indices("TcpListener::bind(").any(|(at, call)| {
        let Some(mut rest) = after_parens(&text[at + call.len() - 1..]) else {
            return false;
        };
        loop {
            rest = rest.trim_start();
            if let Some(more) = rest.strip_prefix('?') {
                rest = more;
            } else if let Some(more) = rest.strip_prefix(".unwrap()") {
                rest = more;
            } else if let Some(more) = rest
                .strip_prefix(".expect")
                .or_else(|| rest.strip_prefix(".unwrap_or_else"))
                .and_then(after_parens)
            {
                rest = more;
            } else {
                return rest.starts_with(".local_addr(");
            }
        }
    })
}

/// What follows the balanced parentheses `text` starts with.
fn after_parens(text: &str) -> Option<&str> {
    let mut depth = 0usize;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(&text[at + 1..]);
                }
            }
            _ if depth == 0 => return None,
            _ => {}
        }
    }
    None
}

/// The name `line` binds, if it is a `let`.
fn let_name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("let ")?;
    let rest = rest.strip_prefix("mut ").unwrap_or(rest);
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&rest[..end]).filter(|name| !name.is_empty())
}

/// Each use of the word `name` in `line`, as what follows it.
fn uses<'a>(line: &'a str, name: &str) -> Vec<(&'a str, &'a str)> {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    line.match_indices(name)
        .filter(|&(at, _)| {
            !word(line[..at].chars().next_back()) && !word(line[at + name.len()..].chars().next())
        })
        .map(|(at, _)| (&line[..at], &line[at + name.len()..]))
        .collect()
}

/// The lines (as numbered in `lines`) where a test finds a free port
/// by dropping a listener: one bound by a `let` whose only uses, up
/// to the end of its block, read its address and drop it, the address
/// then used after the drop; or one whose address is read straight off
/// its bind.
fn dropped_ports(lines: &[(usize, &str)]) -> Vec<usize> {
    let mut found = Vec::new();
    for (index, (number, line)) in lines.iter().enumerate() {
        let end = (index + SPAN).min(lines.len());
        let joined: String = lines[index..end]
            .iter()
            .map(|(_, line)| line.trim())
            .collect();
        let first = line.trim();
        if first.contains("TcpListener::bind(") && chained(&joined) {
            found.push(*number);
            continue;
        }
        let Some(name) = bound_listener(&joined).filter(|_| first.starts_with("let ")) else {
            continue;
        };
        let (mut dropped, mut other, mut used_after) = (false, false, false);
        // What the listener's address is read into.
        let mut addresses: Vec<&str> = Vec::new();
        let mut later = lines[index + 1..].iter().map(|(_, line)| line.trim());
        // The rest of the binding's own statement isn't a use.
        if !first.ends_with(';') {
            for line in later.by_ref() {
                if line.ends_with(';') {
                    break;
                }
            }
        }
        // Up to the end of the block the binding is in.
        let (mut opened, mut closed) = (0, 0);
        for line in later {
            opened += line.matches('{').count();
            closed += line.matches('}').count();
            if closed > opened {
                break;
            }
            if dropped && addresses.iter().any(|a| !uses(line, a).is_empty()) {
                used_after = true;
            }
            for (before, after) in uses(line, name) {
                if before.ends_with("drop(") && after.starts_with(')') {
                    dropped = true;
                } else if after.starts_with(".local_addr(") {
                    addresses.extend(let_name(line));
                } else {
                    other = true;
                }
            }
        }
        if dropped && !other && used_after {
            found.push(*number);
        }
    }
    found
}

#[test]
fn no_test_drops_a_listener_to_find_a_free_port() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ROOTS {
        let dir = root.join(dir);
        if dir.exists() {
            rust_files(&dir, &mut files);
        }
    }
    // The walk reached the two tests ticket 4237 moved to `Refused`.
    for test in [
        "crates/cli/src/mcp/attached/tests.rs",
        "crates/cli/src/contract/attach/tests.rs",
    ] {
        assert!(
            files.iter().any(|f| f.ends_with(test)),
            "{test} wasn't read"
        );
    }
    let texts: Vec<(&PathBuf, String)> = files
        .iter()
        .map(|file| {
            let bytes = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            (file, String::from_utf8_lossy(&bytes).into_owned())
        })
        .collect();
    let modules: Vec<PathBuf> = texts
        .iter()
        .flat_map(|(file, text)| test_modules(file, text))
        .collect();
    let mut found = Vec::new();
    for (file, text) in &texts {
        if LEFT_OUT.contains(&file.file_name().and_then(|n| n.to_str()).unwrap_or("")) {
            continue;
        }
        let shown = file.strip_prefix(&root).unwrap_or(file).display();
        for number in dropped_ports(&test_lines(file, text, &modules)) {
            found.push(format!("{shown}:{number}"));
        }
    }
    assert!(
        found.is_empty(),
        "a test drops a listener to find a port nothing listens on, which \
         another test running beside it can take before the connect: hold \
         one with `crate::test_port::Refused` (ticket 4237)\n{}",
        found.join("\n")
    );
}

fn numbered(text: &str) -> Vec<(usize, &str)> {
    text.lines().enumerate().map(|(i, l)| (i + 1, l)).collect()
}

#[test]
fn the_reader_finds_a_dropped_listener_and_one_read_off_its_bind() {
    let text = "fn a() {\n\
        let free = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();\n\
        let nowhere = free.local_addr().unwrap().to_string();\n\
        drop(free);\n\
        connect(&nowhere);\n\
        }\n\
        fn b() {\n\
        let mut spare =\n\
            std::net::TcpListener::bind(\"127.0.0.1:0\")\n\
            .expect(\"a port\");\n\
        let port = spare.local_addr()?.port();\n\
        drop(spare);\n\
        serve_on(port);\n\
        }\n\
        fn c() {\n\
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))\n\
            .unwrap()\n\
            .local_addr()\n\
            .unwrap()\n\
            .port();\n\
        let p = std::net::TcpListener::bind(\"127.0.0.1:0\")?.local_addr()?;\n\
        }\n";
    assert_eq!(dropped_ports(&numbered(text)), [2, 8, 16, 21]);
}

#[test]
fn a_listener_kept_or_used_is_not_a_dropped_port() {
    let text = "fn taken() {\n\
        let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();\n\
        let port = taken.local_addr().unwrap().port();\n\
        assert_eq!(main(&port), 2);\n\
        }\n\
        fn served() {\n\
        let listener = TcpListener::bind(\"127.0.0.1:0\").unwrap();\n\
        let port = listener.local_addr().unwrap().port();\n\
        let (stream, _) = listener.accept().unwrap();\n\
        drop(listener);\n\
        }\n\
        fn kept_to_the_end() {\n\
        let listener = TcpListener::bind(\"127.0.0.1:0\").unwrap();\n\
        let address = listener.local_addr().unwrap();\n\
        connect(&address);\n\
        drop(listener);\n\
        }\n\
        fn other() {\n\
        let listener_2 = TcpListener::bind(\"127.0.0.1:0\").unwrap();\n\
        let free = TcpListener::bind(\"127.0.0.1:0\").unwrap();\n\
        serve(free);\n\
        drop(free);\n\
        let refused = Refused::new();\n\
        connect(&refused.address());\n\
        }\n";
    assert_eq!(dropped_ports(&numbered(text)), Vec::<usize>::new());
}

#[test]
fn a_refused_address_refuses_and_keeps_its_port() {
    let refused = crate::test_port::Refused::new();
    let address = refused.address();
    let socket = address.parse().unwrap();
    let connect = std::net::TcpStream::connect_timeout(&socket, std::time::Duration::from_secs(5));
    assert!(connect.is_err(), "{address} took a connection");
    // No listener may take the port while it is held.
    assert!(
        std::net::TcpListener::bind(&*address).is_err(),
        "{address} was taken by another listener"
    );
}
