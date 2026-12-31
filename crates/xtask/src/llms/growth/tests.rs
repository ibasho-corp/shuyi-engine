use super::*;
use crate::ids::git_tests::git;

#[test]
fn the_growth_names_the_pieces_that_grew_most() {
    let weight = |sizes: &[(&str, usize)]| Weight {
        size: 0,
        pieces: sizes.iter().map(|(p, n)| ((*p).to_owned(), *n)).collect(),
    };
    let before = weight(&[("a", 10), ("b", 10), ("c", 10), ("gone", 5)]);
    let now = weight(&[("a", 11), ("b", 2_010), ("c", 9), ("d", 3), ("e", 1)]);
    assert_eq!(
        now.grown(&before),
        ": this branch grew b by 2,000, d by 3, a by 1 and 1 more"
    );
    assert_eq!(before.grown(&before), "");
}

/// A repository with a page of each kind, on a branch of its `main`.
struct Repo(std::path::PathBuf);

const PAGE: &str = "site/content/learn/a.md";
const CODE: &str = "site/snippets/a.rs";
const TRIES: &str = "site/tutorial/tries.toml";

impl Repo {
    fn new(name: &str) -> Self {
        let dir = format!("xtask-llms-growth-{name}-{}", std::process::id());
        let repo = Self(std::env::temp_dir().join(dir));
        let _ = fs::remove_dir_all(&repo.0);
        repo.write(
            "site/content/learn/_index.md",
            "+++\ntitle = \"Learn\"\n+++\n",
        );
        repo.write(
            PAGE,
            "+++\ntitle = \"A\"\n+++\nOne.\n\n{{ snippet(file=\"a.rs\", anchor=\"x\") }}\n\n\
             {{ try_it(name=\"blue\") }}\n",
        );
        repo.write(CODE, "// ANCHOR: x\nlet a = 1;\n// ANCHOR_END: x\n");
        repo.write(
            TRIES,
            "[blue]\nstep = \"01-new\"\nalt = \"Red.\"\nafter = \"Blue.\"\n\n[[blue.edits]]\n\
             file = \"palette.ron\"\nfind = \"red\"\nreplace = \"blue\"\n",
        );
        repo.write("crates/cli/errors/SH0001.md", "# SH0001: a\n\nLong.\n");
        repo.write(
            parts::FILE,
            "cap = 9\n[[part]]\nid = \"t\"\ntitle = \"T\"\nanswers = \"What?\"\n\
             pages = [\"_index.md\", \"a.md\"]\n",
        );
        repo.write(HEADER, "# The engine\n");
        // What `site/errors.sh` makes, and git doesn't keep.
        repo.write(".gitignore", "/site/content/learn/errors/\n");
        repo.write(
            "site/content/learn/errors/_index.md",
            "+++\ntitle = \"Codes\"\n[extra]\nlookup = true\n+++\n",
        );
        repo.write(
            "site/content/learn/errors/sh0001.md",
            "+++\ntitle = \"SH0001: a\"\n+++\nLong.\n",
        );
        git(&repo.0, &["init", "-q", "-b", "main"]);
        git(&repo.0, &["add", "."]);
        let name = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
        git(&repo.0, &[&name[..], &["commit", "-qm", "c"]].concat());
        git(&repo.0, &["switch", "-qc", "branch"]);
        repo
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn replace(&self, path: &str, from: &str, to: &str) {
        let text = fs::read_to_string(self.0.join(path)).unwrap();
        assert!(text.contains(from), "{path}: {from}");
        self.write(path, &text.replace(from, to));
    }

    /// The bytes of the topic and of `llms.txt`, at the base and in the
    /// checkout.
    fn sizes(&self) -> [(usize, usize); 2] {
        let facts = Facts {
            version: "0.1.0".to_owned(),
            commit: "abc".to_owned(),
            date: "2026-12-31".to_owned(),
            base: "https://a.invalid/".to_owned(),
        };
        let tree = learn_at(&self.0, "main").unwrap();
        [tree.root(), &self.0].map(|root| {
            let made = Before::at(root, &facts, 1, &[]);
            assert_eq!(made.cap, Some(9));
            (made.topics["llms/t.md"].size, made.index.size)
        })
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_base_weighs_what_the_checkout_does_until_the_text_grows() {
    let repo = Repo::new("same");
    let [before, now] = repo.sizes();
    assert_eq!(before, now);
    // An anchor's new name, and a problem code's text, aren't in the files.
    repo.replace(PAGE, "anchor=\"x\"", "anchor=\"longer\"");
    repo.write(
        CODE,
        "// ANCHOR: longer\nlet a = 1;\n// ANCHOR_END: longer\n",
    );
    repo.replace("crates/cli/errors/SH0001.md", "Long.", "Longer.");
    assert_eq!(repo.sizes(), [before, before]);
    // A page under a new name of the same length.
    let to = repo.0.join(PAGE).with_file_name("b.md");
    fs::rename(repo.0.join(PAGE), to).unwrap();
    repo.replace(parts::FILE, "a.md", "b.md");
    git(&repo.0, &["add", "."]);
    assert_eq!(repo.sizes(), [before, before]);
}

#[test]
fn the_code_and_a_try_grow_the_topic_and_the_header_the_index() {
    let repo = Repo::new("grew");
    let [before, _] = repo.sizes();
    repo.replace(CODE, "= 1", "= 100");
    assert_eq!(repo.sizes(), [before, (before.0 + 2, before.1)]);
    repo.replace(TRIES, "Blue.", "Bluer.");
    assert_eq!(repo.sizes(), [before, (before.0 + 3, before.1)]);
    repo.replace(HEADER, "engine", "engines");
    assert_eq!(repo.sizes(), [before, (before.0 + 3, before.1 + 1)]);
}

#[test]
fn a_new_skill_s_page_is_the_branch_s_own() {
    let repo = Repo::new("skill");
    let skill = "---\nname: a\ndescription: A.\n---\n\n# A\n\nDo it.\n";
    repo.write("skills/README.md", "# Skills\n");
    repo.write("skills/a/SKILL.md", skill);
    git(&repo.0, &["add", "."]);
    let name = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    git(&repo.0, &[&name[..], &["commit", "-qm", "s"]].concat());
    git(&repo.0, &["branch", "-f", "main"]);
    for n in 0..9 {
        let folder = format!("skills/b{n}/SKILL.md");
        repo.write(&folder, &skill.replace("name: a", &format!("name: b{n}")));
    }
    how_to::write_site(&repo.0, &repo.0.join("site")).unwrap();
    let [before, now] = repo.sizes();
    // "1 pages", and "10 pages".
    assert_eq!(now, (before.0, before.1 + 1));
}

#[test]
fn a_base_there_is_none_of_is_an_error() {
    let repo = Repo::new("nowhere");
    assert!(learn_at(&repo.0, "nowhere").is_err());
}
