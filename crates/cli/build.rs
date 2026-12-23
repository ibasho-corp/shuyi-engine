//! Embeds what `shuyi` carries from outside this crate's folder
//! (`build/embedded.rs` lists it): `shuyi-embed` writes the folders'
//! tables, and watches them, so a change there rebuilds `shuyi`; the single
//! files are copied to `$OUT_DIR`, where `include_str!` reads them.
//!
//! In a checkout they are read where they are. This crate's package holds
//! no file from outside its folder, so there they are read from the copies
//! `cargo xtask package-files` made in `.package/` before it was packaged.

use std::fs;
use std::path::{Path, PathBuf};

#[path = "build/embedded.rs"]
mod embedded;
#[path = "src/contract/docs/example_text.rs"]
mod example_text;

use embedded::{FILES, Folder, PACKAGE, PACKAGE_FILES, folders};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build/embedded.rs");
    println!("cargo::rerun-if-changed=src/contract/docs/example_text.rs");
    let root = Path::new("../..");
    // The repository around this crate, not whatever folder a package was
    // unpacked in.
    let checkout = root.join("crates/cli/build/embedded.rs").is_file();
    let package = Path::new(PACKAGE);
    assert!(
        checkout || package.is_dir(),
        "this package of shuyi-cli has no `{PACKAGE}/`: `cargo xtask package-files` makes it \
         before `cargo package` (ADR-0258)"
    );
    let out = std::env::var_os("OUT_DIR").map_or_default(PathBuf::from);
    for folder in folders() {
        if !checkout {
            shuyi_embed::Table::new(folder.table)
                .dir(package.join(folder.table))
                .write();
        } else if folder.text {
            embed_text(&folder, root, &out).unwrap_or_else(|error| panic!("{error}"));
        } else {
            let table = shuyi_embed::Table::new(folder.table).dir(root.join(folder.from));
            folder
                .skip
                .iter()
                .fold(table, |table, &pattern| table.skip(pattern))
                .write();
        }
    }
    for (name, from) in FILES {
        let file = if checkout {
            root.join(from)
        } else {
            package.join(PACKAGE_FILES).join(name)
        };
        println!("cargo::rerun-if-changed={}", file.display());
        fs::read(&file)
            .and_then(|bytes| fs::write(out.join(name), bytes))
            .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    }
}

/// Writes the table of a folder embedded as text: what each file says
/// ([`Folder::content`]), under `$OUT_DIR/<table>-text` at its path, then
/// that folder embedded. It watches the sources, and not what it writes: a
/// path written during the run is newer than the run, and would rerun this
/// script on every build.
fn embed_text(folder: &Folder, root: &Path, out: &Path) -> Result<(), String> {
    let walk = folder.walk(root)?;
    let text = out.join(format!("{}-text", folder.table));
    // What a removed file left there goes too.
    if text.exists() {
        fs::remove_dir_all(&text).map_err(|error| format!("{}: {error}", text.display()))?;
    }
    for entry in &walk.files {
        let Some(content) = folder.content(entry)? else {
            continue;
        };
        let to = text.join(&entry.path);
        to.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&to, content))
            .map_err(|error| format!("{}: {error}", to.display()))?;
    }
    // A folder, so that a file added to it reruns this script, and each
    // file read.
    for path in walk
        .folders
        .iter()
        .chain(walk.files.iter().map(|entry| &entry.file))
    {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    shuyi_embed::Table::new(folder.table)
        .dir(&text)
        .write_to(Path::new("."), out)
        .map(|_| ())
        .map_err(|error| format!("shuyi-embed: table `{}`: {error}", folder.table))
}
