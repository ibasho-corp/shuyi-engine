//! `cargo xtask package-files`: copies what `shuyi-cli` embeds from outside
//! its folder into `crates/cli/package/`, so that its package holds it
//! (ticket 4247, ADR-0152 §6).
//!
//! A package holds only its crate's folder. The folders and files are the
//! ones `crates/cli/build/embedded.rs` lists, which `build.rs` embeds from
//! the checkout or, in a package, from these copies. Git ignores the
//! folder, and `shuyi-cli`'s `include` packages it. It is written anew each
//! time, so a file removed at the root goes there too.

use std::fs;
use std::path::Path;

/// `shuyi-cli`'s folder, from the repository's root.
const CLI: &str = "crates/cli";

#[path = "../../cli/build/embedded.rs"]
mod embedded;
#[path = "../../cli/src/contract/docs/example_text.rs"]
mod example_text;

/// Writes the copies of the repository `root` into its `crates/cli/package/`,
/// and says how many files it wrote.
pub fn run(root: &Path) -> Result<usize, String> {
    write(root, &root.join(CLI).join(embedded::PACKAGE))
}

/// Writes the copies into the folder `package`, emptied first.
fn write(root: &Path, package: &Path) -> Result<usize, String> {
    let fail = |path: &Path, error| format!("{}: {error}", path.display());
    if package.exists() {
        fs::remove_dir_all(package).map_err(|error| fail(package, error))?;
    }
    let mut count = 0;
    let mut put = |path: &str, bytes: &[u8]| {
        // To cargo a folder with a manifest is another package, which it
        // leaves out of this one without a word.
        if path.rsplit('/').next() == Some("Cargo.toml") {
            return Err(format!(
                "{path}: a `Cargo.toml` keeps its folder out of the package: skip it in \
                 {CLI}/build/embedded.rs, or give it another name"
            ));
        }
        let to = package.join(path);
        to.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&to, bytes))
            .map_err(|error| fail(&to, error))?;
        count += 1;
        Ok(())
    };
    for folder in embedded::folders() {
        for entry in &folder.walk(root)?.files {
            if let Some(content) = folder.content(entry)? {
                put(&format!("{}/{}", folder.table, entry.path), &content)?;
            }
        }
    }
    for (name, from) in embedded::FILES {
        let from = root.join(from);
        let bytes = fs::read(&from).map_err(|error| fail(&from, error))?;
        put(&format!("{}/{name}", embedded::PACKAGE_FILES), &bytes)?;
    }
    Ok(count)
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
}
