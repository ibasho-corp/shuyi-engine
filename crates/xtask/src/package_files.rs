//! `cargo xtask package-files`: copies what `shuyi-cli` embeds from outside
//! its folder into `crates/cli/.package/`, so that its package holds it
//! (ticket 4247, ADR-0258).
//!
//! A package holds only its crate's folder. The folders and files are the
//! ones `crates/cli/build/embedded.rs` lists, which `build.rs` embeds from
//! the checkout or, in a package, from these copies. Git ignores the
//! folder, and `shuyi-cli`'s `include` packages it. It is written anew each
//! time, so a file removed at the root goes there too.
//!
//! It copies the module catalog into `crates/shuyi/.package/` the same way
//! (ADR-0261), for `shuyi modules` and `shuyi add` on a game whose engine
//! comes from crates.io: the concerns, and each module's manifest, README
//! and skill, laid out as in the repository. A module the game has off is no
//! package cargo resolved for it, so the front door carries them all.

use std::fs;
use std::path::{Path, PathBuf};

/// `shuyi-cli`'s folder, from the repository's root.
const CLI: &str = "crates/cli";

/// The front door's folder, from the repository's root.
const SHUYI: &str = "crates/shuyi";

/// The concerns, from the repository's root and in the catalog's copy.
const CONCERNS: &str = "docs/modules.ron";

/// What a module's `Cargo.toml` is called in the catalog's copy, as
/// `shuyi_cli::catalog::PACKAGED_MANIFEST` reads it: under its own name it
/// would keep its folder out of the package.
const MANIFEST: &str = "package.toml";

#[path = "../../cli/build/embedded.rs"]
mod embedded;
#[path = "../../cli/src/contract/docs/example_text.rs"]
mod example_text;

/// Writes the copies of the repository `root` into its `crates/cli/.package/`
/// and `crates/shuyi/.package/`, and says how many files it wrote.
pub fn run(root: &Path) -> Result<usize, String> {
    let embedded = write(root, &root.join(CLI).join(embedded::PACKAGE))?;
    let catalog = write_catalog(root, &root.join(SHUYI).join(embedded::PACKAGE))?;
    Ok(embedded + catalog)
}

fn fail(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

/// A folder of copies, emptied first, and how many files it has.
struct Copies<'a> {
    package: &'a Path,
    count: usize,
}

impl<'a> Copies<'a> {
    fn new(package: &'a Path) -> Result<Self, String> {
        if package.exists() {
            fs::remove_dir_all(package).map_err(|error| fail(package, error))?;
        }
        Ok(Self { package, count: 0 })
    }

    /// Writes `bytes` at `path`.
    fn put(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        // To cargo a folder with a manifest is another package, which it
        // leaves out of this one without a word.
        if path.rsplit('/').next() == Some("Cargo.toml") {
            return Err(format!(
                "{path}: a `Cargo.toml` keeps its folder out of the package: skip it in \
                 {CLI}/build/embedded.rs, or give it another name"
            ));
        }
        let to = self.package.join(path);
        to.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&to, bytes))
            .map_err(|error| fail(&to, error))?;
        self.count += 1;
        Ok(())
    }

    /// Copies the file `from` to `path`.
    fn copy(&mut self, path: &str, from: &Path) -> Result<(), String> {
        let bytes = fs::read(from).map_err(|error| fail(from, error))?;
        self.put(path, &bytes)
    }

    /// Copies the folder `from` to `path`, if it is there.
    fn copy_folder(&mut self, path: &str, from: &Path) -> Result<(), String> {
        if !from.is_dir() {
            return Ok(());
        }
        let walk = shuyi_embed::walk(from, &[]).map_err(|error| fail(from, error))?;
        for entry in &walk.files {
            self.copy(&format!("{path}/{}", entry.path), &entry.file)?;
        }
        Ok(())
    }
}

/// The modules of the repository `root`: each folder of `crates/` whose
/// `Cargo.toml` has a `[package.metadata.shuyi]`, with its package's name,
/// in order.
fn modules(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let crates = root.join("crates");
    let entries = fs::read_dir(&crates).map_err(|error| fail(&crates, error))?;
    let mut modules = Vec::new();
    for entry in entries.flatten() {
        let manifest = entry.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let text = fs::read_to_string(&manifest).map_err(|error| fail(&manifest, error))?;
        let table: toml::Table = text.parse().map_err(|error| fail(&manifest, error))?;
        let package = table.get("package");
        let metadata = package.and_then(|p| p.get("metadata")?.get("shuyi"));
        let name = package.and_then(|p| p.get("name")?.as_str());
        if let (Some(_), Some(name)) = (metadata, name) {
            modules.push((name.to_owned(), entry.path()));
        }
    }
    modules.sort();
    Ok(modules)
}

/// Writes the module catalog into the folder `package`, emptied first.
fn write_catalog(root: &Path, package: &Path) -> Result<usize, String> {
    let mut copies = Copies::new(package)?;
    copies.copy(CONCERNS, &root.join(CONCERNS))?;
    for (name, dir) in modules(root)? {
        let folder = dir.file_name().unwrap_or_default().to_string_lossy();
        let to = format!("crates/{folder}");
        copies.copy(&format!("{to}/{MANIFEST}"), &dir.join("Cargo.toml"))?;
        copies.copy(&format!("{to}/README.md"), &dir.join("README.md"))?;
        copies.copy_folder(&format!("{to}/skill"), &dir.join("skill"))?;
        let skill = format!("skills/{name}");
        copies.copy_folder(&skill, &root.join(&skill))?;
    }
    Ok(copies.count)
}

/// Writes what `shuyi-cli` embeds into the folder `package`, emptied first.
fn write(root: &Path, package: &Path) -> Result<usize, String> {
    let mut copies = Copies::new(package)?;
    for folder in embedded::folders() {
        for entry in &folder.walk(root)?.files {
            if let Some(content) = folder.content(entry)? {
                copies.put(&format!("{}/{}", folder.table, entry.path), &content)?;
            }
        }
    }
    for (name, from) in embedded::FILES {
        let path = format!("{}/{name}", embedded::PACKAGE_FILES);
        copies.copy(&path, &root.join(from))?;
    }
    Ok(copies.count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The copies hold the files most easily lost, hidden ones and a
    /// script, and nothing stale.
    #[test]
    fn the_copies_hold_the_hidden_files_and_drop_what_went() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let to = std::env::temp_dir().join(format!("shuyi-package-files-{}", std::process::id()));
        fs::create_dir_all(to.join("skills")).unwrap();
        fs::write(to.join("skills/gone.md"), "removed since").unwrap();
        let count = write(&root, &to).unwrap();
        assert!(count > 300, "{count} files");
        assert!(!to.join("skills/gone.md").exists());
        let template = embedded::folders()
            .into_iter()
            .find(|folder| folder.table == "templates")
            .unwrap()
            .walk(&root)
            .unwrap();
        for part in [
            "/.cargo/",
            "/.github/",
            "/.devcontainer/devcontainer.json",
            "/scripts/setup-linux.sh",
        ] {
            let entry = template
                .files
                .iter()
                .find(|entry| format!("/{}", entry.path).contains(part))
                .unwrap_or_else(|| panic!("the template has no {part}"));
            assert_eq!(
                fs::read(to.join("templates").join(&entry.path)).unwrap(),
                fs::read(&entry.file).unwrap(),
                "{part}"
            );
        }
        for file in [
            "skills/shuyi-input/SKILL.md",
            "files/modules.ron",
            "files/shim.c",
        ] {
            assert!(to.join(file).is_file(), "{file}");
        }
        let _ = fs::remove_dir_all(&to);
    }

    /// The catalog's copy holds each module `check-modules` knows, by the
    /// front door's own features, and no `Cargo.toml`.
    #[test]
    fn the_front_doors_copy_holds_every_modules_manifest_readme_and_skill() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let to = std::env::temp_dir().join(format!("shuyi-package-catalog-{}", std::process::id()));
        fs::create_dir_all(to.join("crates/gone")).unwrap();
        let count = write_catalog(&root, &to).unwrap();
        assert!(!to.join("crates/gone").exists());
        let found = modules(&root).unwrap();
        let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            ["shuyi-ecs", "shuyi-net", "shuyi-procgen", "shuyi-script"]
        );
        for file in [
            "docs/modules.ron",
            "crates/ecs/package.toml",
            "crates/ecs/README.md",
            "crates/net/package.toml",
            "skills/shuyi-net/SKILL.md",
            "skills/shuyi-procgen/SKILL.md",
        ] {
            assert!(to.join(file).is_file(), "{file}");
        }
        assert!(!to.join("skills/shuyi-input").exists());
        assert!(count >= 11, "{count} files");
        let _ = fs::remove_dir_all(&to);
    }
}
