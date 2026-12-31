use super::*;
use crate::ids::git_tests::git as run_git;

/// The sources of `files`, each a path and its text.
fn of(files: &[(&str, &str)]) -> Sources {
    let texts: BTreeMap<&str, &str> = files.iter().copied().collect();
    let names: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    sources(&names, &|path| {
        texts.get(path).map(|text| (*text).to_owned())
    })
}

fn total(files: &[(&str, &str)]) -> u64 {
    of(files).values().sum()
}

const PAGE: &str = "site/content/learn/book/a.md";

#[test]
fn a_page_counts_the_text_and_the_code_the_file_holds() {
    let head = "+++\ntitle = \"A\"\n+++\n";
    let count = |body: &str, code: &str| {
        total(&[
            (PAGE, &format!("{head}{body}")),
            ("site/snippets/src/a.rs", code),
        ])
    };
    let plain = count("One.\n", "");
    assert_eq!(plain, 1 + 5);
    assert_eq!(count("One.\r\n", ""), plain);
    // A passage for a newcomer the file leaves out adds nothing.
    let passage = |to: &str| {
        format!("One.\n\n{{% newcomer(to=\"{to}\", topic=\"b\") %}}\nMany.\n{{% end %}}\n")
    };
    assert_eq!(count(&passage("rust"), ""), plain + 1);
    assert!(count(&passage("shuyi"), "") > plain + 1);
    // A snippet's shown lines count, and the rest of its file doesn't.
    let call = "{{ snippet(file=\"src/a.rs\", anchor=\"x\") }}\n";
    let code = "// ANCHOR: x\nlet a = 1;\n// ANCHOR_END: x\n";
    let shown = count(call, code);
    assert_eq!(shown, 1 + call.len() as u64 + 11);
    assert_eq!(count(call, &format!("{code}fn more() {{}}\n")), shown);
    assert!(count(call, &code.replace("= 1", "= 100")) > shown);
}

#[test]
fn a_page_the_file_leaves_out_counts_nothing_and_a_listed_one_its_title() {
    let project = "+++\ntitle = \"P\"\n[extra]\nproject = true\n+++\nText.\n";
    let step = "+++\ntitle = \"S\"\n+++\nText.\n";
    assert_eq!(
        total(&[
            ("site/content/learn/book/p/_index.md", project),
            ("site/content/learn/book/p/01.md", step),
        ]),
        0
    );
    let code = "crates/cli/errors/SH0001.md";
    assert_eq!(total(&[(code, "# SH0001: a\n\nLong text.\n")]), 11);
    assert_eq!(total(&[("docs/guides/a.md", "# A\n\nLong.\n")]), 3);
    assert_eq!(total(&[("docs/guides/README.md", "# G\n\nAll.\n")]), 10);
}

#[test]
fn the_growth_names_the_sources_that_grew_most() {
    let sources = |sizes: &[(&str, u64)]| -> Sources {
        sizes.iter().map(|(p, n)| ((*p).to_owned(), *n)).collect()
    };
    let growth = Growth {
        base: sources(&[("a", 10), ("b", 10), ("c", 10), ("gone", 5)]),
        head: sources(&[("a", 11), ("b", 2_010), ("c", 9), ("d", 3), ("e", 1)]),
    };
    assert_eq!(
        growth.grown(),
        ": this branch grew b by 2,000, d by 3, a by 1 and 1 more"
    );
    assert_eq!(growth.before(10_000), 10_000 + 35 - 2_034);
    let same = Growth {
        base: sources(&[("a", 1)]),
        head: sources(&[("a", 1)]),
    };
    assert_eq!((same.grown().as_str(), same.before(7)), ("", 7));
}

/// The base's sources are its blobs, and the checkout's its files, one not
/// committed too.
#[test]
fn the_sources_are_read_at_the_merge_base_and_in_the_checkout() {
    let root = std::env::temp_dir().join(format!("xtask-llms-growth-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    let commit = || {
        run_git(&root, &["add", "."]);
        run_git(
            &root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-qm",
                "c",
            ],
        );
    };
    write(PAGE, "+++\ntitle = \"A\"\n+++\nOne.\n");
    run_git(&root, &["init", "-q", "-b", "main"]);
    commit();
    run_git(&root, &["switch", "-qc", "branch"]);
    let none = Growth::since(&root, "main").unwrap();
    assert_eq!(none.base, none.head);
    write(PAGE, "+++\ntitle = \"A\"\n+++\nOne, two.\n");
    write("crates/cli/errors/SH0001.md", "# SH0001: a\n");
    let grew = Growth::since(&root, "main").unwrap();
    assert_eq!(grew.base, none.base);
    assert_eq!(grew.before(100), 100 - 5 - 11);
    assert!(Growth::since(&root, "nowhere").is_err());
    let _ = fs::remove_dir_all(&root);
}
