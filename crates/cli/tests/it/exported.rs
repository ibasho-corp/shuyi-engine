//! A Windows program `shuyi export windows` wrote, read back for the game's
//! identity and for what it asks of a laptop's graphics chips. CI's `export`
//! job exports its fixture game, Lune Café (`tools/export-check/lune-cafe`,
//! which says `export.gpu: fast`), names the program in `SHUYI_EXPORTED_EXE`
//! and runs these with `--ignored` (`tools/export-check/identity.sh`), and
//! names a game that says nothing in `SHUYI_SILENT_EXE`.

/// `text` in UTF-16LE, as a Windows resource holds a string.
fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// Whether `bytes` holds `needle`.
fn holds(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|window| window == needle)
}

/// The names NVIDIA's and AMD's drivers read from a program's export table.
const GPU_NAMES: [&str; 2] = [
    "NvOptimusEnablement",
    "AmdPowerXpressRequestHighPerformance",
];

/// The program the variable `variable` names.
fn program(variable: &str) -> Vec<u8> {
    let path = std::env::var_os(variable).unwrap_or_else(|| panic!("{variable} names no file"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The little-endian number of `N` bytes at `at`.
fn number<const N: usize>(bytes: &[u8], at: usize) -> usize {
    let mut whole = [0; 8];
    whole[..N].copy_from_slice(&bytes[at..at + N]);
    usize::try_from(u64::from_le_bytes(whole)).unwrap()
}

/// Each name in the export table of the 64-bit Windows program `exe`, with
/// the 32-bit number it points at, as the file holds it.
fn exports(exe: &[u8]) -> Vec<(String, usize)> {
    let pe = number::<4>(exe, 0x3c);
    assert_eq!(&exe[pe..pe + 4], b"PE\0\0");
    let optional = pe + 24;
    assert_eq!(number::<2>(exe, optional), 0x20b, "not a 64-bit program");
    let sections = optional + number::<2>(exe, pe + 20);
    // Where the address `rva` of the loaded program is in the file.
    let at = |rva: usize| {
        (0..number::<2>(exe, pe + 6))
            .map(|index| sections + 40 * index)
            .find_map(|section| {
                let into = rva.checked_sub(number::<4>(exe, section + 12))?;
                (into < number::<4>(exe, section + 16))
                    .then(|| number::<4>(exe, section + 20) + into)
            })
            .unwrap_or_else(|| panic!("no section holds {rva:#x} in the file"))
    };
    // The first data directory of a PE32+ optional header: the exports.
    let table = number::<4>(exe, optional + 112);
    if table == 0 {
        return Vec::new();
    }
    let table = at(table);
    let functions = at(number::<4>(exe, table + 28));
    let names = at(number::<4>(exe, table + 32));
    let ordinals = at(number::<4>(exe, table + 36));
    (0..number::<4>(exe, table + 24))
        .map(|index| {
            let name = &exe[at(number::<4>(exe, names + 4 * index))..];
            let name = name.split(|&byte| byte == 0).next().unwrap();
            let ordinal = number::<2>(exe, ordinals + 2 * index);
            let value = number::<4>(exe, at(number::<4>(exe, functions + 4 * ordinal)));
            (String::from_utf8_lossy(name).into_owned(), value)
        })
        .collect()
}

#[test]
#[ignore = "CI's export job runs it on the program it exported, named in SHUYI_EXPORTED_EXE"]
fn the_exported_program_asks_for_the_fast_gpu() {
    let exe = program("SHUYI_EXPORTED_EXE");
    // The linker's version, which tells GNU ld (2.x) from lld (14.0).
    println!(
        "linked by {}.{}",
        exe[number::<4>(&exe, 0x3c) + 26],
        exe[number::<4>(&exe, 0x3c) + 27]
    );
    let found = exports(&exe);
    for name in GPU_NAMES {
        assert!(
            found.contains(&(name.to_owned(), 1)),
            "no {name} of value 1 in {found:?}"
        );
    }
}

#[test]
#[ignore = "CI's export job runs it on a program whose project says nothing, in SHUYI_SILENT_EXE"]
fn a_program_that_says_nothing_exports_neither_gpu_name() {
    let found = exports(&program("SHUYI_SILENT_EXE"));
    for name in GPU_NAMES {
        assert!(found.iter().all(|(n, _)| n != name), "{found:?}");
    }
}

#[test]
#[ignore = "CI's export job runs it on the program it exported, named in SHUYI_EXPORTED_EXE"]
fn the_exported_program_says_who_the_game_is() {
    let exe = program("SHUYI_EXPORTED_EXE");
    assert!(holds(&exe, b".rsrc\0\0\0"), "no .rsrc section in the table");
    for text in ["VS_VERSION_INFO", "Lune Café", "Shuyi Engine", "1.2.3"] {
        assert!(holds(&exe, &utf16(text)), "no {text:?} in UTF-16LE");
    }
    // `VS_FIXEDFILEINFO`: its signature, its structure's version, then the
    // file's version 1.2.3.4 as two 32-bit numbers, major and minor first.
    let fixed: Vec<u8> = [0xFEEF_04BD_u32, 0x0001_0000, 0x0001_0002, 0x0003_0004]
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect();
    assert!(holds(&exe, &fixed), "no FILEVERSION 1,2,3,4");
}
