//! The launcher a Linux package starts through (ADR-0193): `<bin>` in the
//! package's root is a POSIX `sh` script (`launcher.sh`), and the program is
//! `<bin>.bin` beside it ([`program_name`]). The script asks the loader the
//! program names (its `PT_INTERP`, [`interpreter`]) which needed libraries
//! it can't find, in its trace mode (`LD_TRACE_LOADED_OBJECTS=1`), without
//! running the program: none, it `exec`s the
//! program; else it names each, and the package that brings it, on
//! standard error and in a dialog, and exits 127.

/// The launcher's text, with the game's name, the program's file name and
/// its loader still to fill in.
const TEXT: &str = include_str!("launcher.sh");

/// What the export fills in, in the order the text holds them.
const HOLES: [&str; 3] = ["@GAME@", "@PROGRAM@", "@LOADER@"];

/// The program's file name beside the launcher `bin`: `<bin>.bin`.
pub fn program_name(bin: &str) -> String {
    format!("{bin}.bin")
}

/// The launcher of the game named `game` (players read it), whose program
/// is the file `program` beside it, loaded by `loader` (`None`: a program
/// with no loader, which it starts unchecked). Each is one quoted word of
/// the script, filled in where the text names it and nowhere else.
pub fn text(game: &str, program: &str, loader: Option<&str>) -> String {
    let mut out = String::with_capacity(TEXT.len() + 128);
    let mut rest = TEXT;
    for (hole, value) in HOLES.into_iter().zip([game, program, loader.unwrap_or("")]) {
        let (before, after) = rest
            .split_once(hole)
            .unwrap_or_else(|| unreachable!("launcher.sh holds {hole}"));
        out.push_str(before);
        out.push_str(&quote(value));
        rest = after;
    }
    out.push_str(rest);
    // A checkout on Windows may have written the text with CRLF, which
    // `sh` reads as part of each word.
    out.replace("\r\n", "\n")
}

/// `value` as one word of `sh`: in single quotes, each of its own written
/// `'\''`.
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// The ELF program header's type of the loader's path.
const PT_INTERP: u32 = 3;

/// The loader the 64-bit little-endian ELF program `bytes` names in its
/// `PT_INTERP` header (`/lib64/ld-linux-x86-64.so.2` on x86-64), or `None`
/// for another file, or a program without one (linked statically).
pub fn interpreter(bytes: &[u8]) -> Option<String> {
    let field = |at: usize, len: usize| bytes.get(at..at.checked_add(len)?);
    let half = |at| field(at, 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let word = |at| field(at, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let long = |at| {
        field(at, 8).and_then(|b| {
            let mut eight = [0; 8];
            eight.copy_from_slice(b);
            usize::try_from(u64::from_le_bytes(eight)).ok()
        })
    };
    // `\x7fELF`, 64-bit, little-endian.
    if field(0, 6)? != b"\x7fELF\x02\x01" {
        return None;
    }
    let (table, size, count) = (long(0x20)?, usize::from(half(0x36)?), half(0x38)?);
    (0..usize::from(count)).find_map(|n| {
        let header = table.checked_add(n.checked_mul(size)?)?;
        if word(header)? != PT_INTERP {
            return None;
        }
        let path = field(
            long(header.checked_add(8)?)?,
            long(header.checked_add(32)?)?,
        )?;
        let path = path.split(|b| *b == 0).next()?;
        String::from_utf8(path.to_vec()).ok()
    })
}

#[cfg(test)]
pub(super) mod tests;
