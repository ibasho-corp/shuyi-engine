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
#[path = "build/released.rs"]
mod released;

use embedded::{FILES, Folder, PACKAGE, PACKAGE_FILES, folders};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build/embedded.rs");
    println!("cargo::rerun-if-changed=build/released.rs");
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
    say_which_build(root, checkout);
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

/// Tells the program which build it is ([`released`]): the version it was
/// released as and its commit, each empty for none.
fn say_which_build(root: &Path, checkout: bool) {
    const VCS: &str = ".cargo_vcs_info.json";
    const NAMED: &str = "SHUYI_RELEASE_COMMIT";
    println!("cargo::rerun-if-env-changed={NAMED}");
    let vcs = (!checkout).then(|| {
        println!("cargo::rerun-if-changed={VCS}");
        fs::read_to_string(VCS).unwrap_or_default()
    });
    let named = std::env::var(NAMED).ok();
    let built = released::built(vcs.as_deref(), named.as_deref(), fetched_commit(root))
        .unwrap_or_else(|error| panic!("{error}"));
    let version = if built.released {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    } else {
        String::new()
    };
    println!("cargo::rustc-env=SHUYI_BUILT_RELEASE={version}");
    println!(
        "cargo::rustc-env=SHUYI_BUILT_COMMIT={}",
        built.commit.unwrap_or_default()
    );
}

/// The commit of the checkout at `root`, if cargo fetched it for a git
/// dependency or `cargo install --git` (it marks those with `.cargo-ok`):
/// such a checkout never moves. A person's does, and this script doesn't
/// run at each commit, so theirs isn't said.
fn fetched_commit(root: &Path) -> Option<String> {
    if !root.join(".cargo-ok").is_file() {
        return None;
    }
    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .ok()?;
    let commit = String::from_utf8(output.stdout).ok()?;
    Some(commit.trim().to_owned())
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
