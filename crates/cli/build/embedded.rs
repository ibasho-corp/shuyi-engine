//! What `shuyi` embeds from outside this crate's folder (ADR-0258): the
//! folders `shuyi_embed::files!` names, and single files. One list for
//! three readers, each including this file by `#[path]`: `build.rs`, which
//! embeds them from the checkout, or from [`PACKAGE`] in this crate's
//! package; `cargo xtask package-files`, which fills [`PACKAGE`]; and the
//! test of what the MCP server's origin covers.

use std::fs;
use std::path::Path;

use super::example_text::example_text;

/// The folder of this crate that holds the copies its package carries:
/// hidden from the repository's checks and ignored by git, made by `cargo xtask package-files`, never by hand.
pub const PACKAGE: &str = ".package";

/// Where [`PACKAGE`] keeps [`FILES`], beside a folder for each table.
pub const PACKAGE_FILES: &str = "files";

/// The single files `include_str!` reads from `$OUT_DIR`: the name there,
/// and the file, from the repository's root.
pub const FILES: [(&str, &str); 7] = [
    ("modules.ron", "docs/modules.ron"),
    // The front crate's features. A folder that holds a `Cargo.toml` is
    // another package to cargo, so the copy has another name.
    ("shuyi-features.toml", "crates/shuyi/Cargo.toml"),
    ("how-do-i.toml", "site/data/how-do-i.toml"),
    ("engine-terms.toml", "site/data/engine-terms.toml"),
    ("shim.c", "crates/playdate/shim/shim.c"),
    (
        "SDL_GameControllerDB-LICENSE.txt",
        "crates/app/SDL_GameControllerDB-LICENSE.txt",
    ),
    (
        "CLDR-LICENSE.txt",
        "crates/assets/src/message/CLDR-LICENSE.txt",
    ),
];

/// What the examples' and the tutorial's tables leave out: everything but
/// the text `docs` reads (`.rs` and `.md`, and the tutorial's files a
/// snippet shows), and the builds' and tools' folders.
const NOT_TEXT: [&str; 19] = [
    "**/target/**",
    // What a game's tools write (`bench`'s and `export`'s reports, which
    // are Markdown too): embedding them would rebuild `shuyi` after each
    // run, and the corpus would depend on what ran before.
    "**/dist/**",
    "**/.sentry-native/**",
    "**/*.png",
    "**/*.snap",
    "**/*.lock",
    "**/.gitignore",
    "**/*.map",
    "**/*.meta",
    "**/*.json",
    "**/*.dlg",
    "**/*.dat",
    "**/*.bin",
    "**/*.bdf",
    "**/*.txt",
    "**/*.wav",
    "**/*.ogg",
    "**/*.ttf",
    "**/*.toml",
];

/// A folder `shuyi` embeds.
pub struct Folder {
    /// Its table's name.
    pub table: &'static str,
    /// The folder, from the repository's root.
    pub from: &'static str,
    /// The patterns it leaves out.
    pub skip: Vec<&'static str>,
    /// Whether it embeds only its `.md` files and the [`example_text`] of
    /// its `.rs` files.
    pub text: bool,
}

impl Folder {
    fn whole(table: &'static str, from: &'static str, skip: &[&'static str]) -> Self {
        Self {
            table,
            from,
            skip: skip.to_vec(),
            text: false,
        }
    }

    /// Its files under the repository `root`, but those it leaves out.
    pub fn walk(&self, root: &Path) -> Result<shuyi_embed::Walk, String> {
        let skip: Vec<String> = self.skip.iter().map(|&s| s.to_owned()).collect();
        shuyi_embed::walk(&root.join(self.from), &skip)
            .map_err(|error| format!("{}: {error}", self.from))
    }

    /// What it embeds of its file `entry`; `None` for one it doesn't.
    pub fn content(&self, entry: &shuyi_embed::Entry) -> Result<Option<Vec<u8>>, String> {
        let bytes =
            || fs::read(&entry.file).map_err(|error| format!("{}: {error}", entry.file.display()));
        if !self.text {
            return bytes().map(Some);
        }
        let extension = Path::new(&entry.path).extension();
        if extension.is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            return bytes().map(Some);
        }
        if !extension.is_some_and(|e| e.eq_ignore_ascii_case("rs")) {
            return Ok(None);
        }
        let source = String::from_utf8(bytes()?)
            .map_err(|error| format!("{}: {error}", entry.file.display()))?;
        Ok(Some(example_text(&source).into_bytes()))
    }
}

/// The folders: `new`'s template and the skill pack it copies into a game,
/// and the corpus `docs` searches (ADR-0154): the Learn pages, the
/// direction guides, the book's snippets, the tutorial's files the snippets
/// show, and the examples.
pub fn folders() -> Vec<Folder> {
    let mut tutorial: Vec<&str> = NOT_TEXT
        .into_iter()
        // A snippet shows a level's map and a test's frame.
        .filter(|pattern| !matches!(*pattern, "**/*.txt" | "**/*.map"))
        .collect();
    tutorial.extend(["**/font/**", "**/examples/**", "**/.cargo/**"]);
    let mut examples = NOT_TEXT.to_vec();
    examples.push("**/*.ron");
    vec![
        Folder::whole("templates", "templates/shuyi-default", &[]),
        Folder::whole("skills", "skills", &[]),
        // Without the pages the site's build generates (ignored by git), so
        // the corpus doesn't depend on whether the site was built first: the
        // problem codes' pages are in it from their table already.
        Folder::whole(
            "learn",
            "site/content/learn",
            &["book/guides/**", "errors/**"],
        ),
        // From their source, not the copies the site's build makes of them.
        Folder::whole("guides", "docs/guides", &[]),
        // Its `Cargo.toml` is shown by no page, and would keep the folder
        // out of this crate's package, as a package of its own.
        Folder::whole(
            "snippets",
            "site/snippets",
            &["**/target/**", "**/Cargo.toml"],
        ),
        Folder::whole("tutorial", "site/tutorial", &tutorial),
        Folder {
            text: true,
            ..Folder::whole("examples", "examples", &examples)
        },
    ]
}
