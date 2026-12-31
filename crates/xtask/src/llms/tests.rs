use std::fs;
use std::path::{Path, PathBuf};

use super::*;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const BASE: &str = "https://docs.invalid/engine/";

/// The fixture's `site/data/api.toml`.
const API_TOML_ROWS: &str = "[[crate]]\nname = \"shuyi_window\"\ntext = \"a\"\n\n\
                             [[crate]]\nname = \"shuyi\"\ntext = \"b\"\n\n\
                             [[crate]]\nname = \"shuyi_core\"\ntext = \"c\"\n";

/// Every URL Zola builds for the fixture site's Learn.
const BUILT: [&str; 7] = [
    "learn/",
    "learn/book/",
    "learn/book/start/",
    "learn/book/later/",
    "learn/guide/",
    "learn/guide/map/",
    "learn/guide/tips/",
];

#[allow(clippy::unnecessary_wraps)]
fn fixed_date(_: &str) -> Result<String, String> {
    Ok("2026-10-28".to_owned())
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

fn put(dir: &Path, file: &str, text: &str) {
    let path = dir.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let dest = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &dest);
        } else {
            fs::copy(&path, &dest).unwrap();
        }
    }
}

/// The fixture site (`tests/fixtures/llms/`) in a folder of its own, with
/// the manifests (written here, so no other tool takes the fixture for
/// packages) and Zola's output for it, an `index.html` at each URL.
struct Fixture {
    root: PathBuf,
    public: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("xtask-llms-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        copy_dir(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/llms"),
            &root,
        );
        put(
            &root,
            "Cargo.toml",
            "[workspace.package]\nversion = \"0.3.0\"\n",
        );
        put(
            &root,
            "crates/shuyi/Cargo.toml",
            "[package]\nname = \"shuyi\"\ndescription = \"The front door.\"\n",
        );
        put(
            &root,
            "crates/core/Cargo.toml",
            "[package]\nname = \"shuyi-core\"\ndescription = \"The core.\"\n",
        );
        put(
            &root,
            "crates/app/Cargo.toml",
            "[package]\nname = \"shuyi-app\"\ndescription = \"The backend.\"\n\n[lib]\nname = \"shuyi_window\"\n",
        );
        put(
            &root,
            "crates/helper/Cargo.toml",
            "[package]\nname = \"helper\"\n",
        );
        // A tool of the repository, with no API docs: no row (ticket 3955).
        put(
            &root,
            "crates/guard/Cargo.toml",
            "[package]\nname = \"shuyi-guard\"\ndescription = \"The guard.\"\npublish = false\n",
        );
        // The one list of the crates the site documents, by rustdoc name.
        put(&root, "site/data/api.toml", API_TOML_ROWS);
        let public = root.join("public");
        // And the pages outside Learn that its text links.
        for url in BUILT.iter().chain(&["changelog/", "news/"]) {
            put(&public, &format!("{url}index.html"), "<!doctype html>\n");
        }
        Self { root, public }
    }

    fn options(&self) -> Options {
        Options {
            dir: self.public.clone(),
            full_only: false,
            base_url: BASE.to_owned(),
            commit: COMMIT.to_owned(),
            base: None,
        }
    }

    fn run(&self) -> Outcome {
        self.run_with(&self.options())
    }

    fn run_with(&self, options: &Options) -> Outcome {
        run(
            &self.root,
            options,
            &Env {
                date: &fixed_date,
                learn_before: None,
            },
        )
    }

    /// On a branch from the Learn under `before`.
    fn run_since(&self, before: &Self) -> Outcome {
        run(
            &self.root,
            &self.options(),
            &Env {
                date: &fixed_date,
                learn_before: Some(&before.root),
            },
        )
    }

    fn replace(&self, file: &str, from: &str, to: &str) {
        let text = fs::read_to_string(self.root.join(file)).unwrap();
        assert!(text.contains(from), "{file}: {from}");
        put(&self.root, file, &text.replace(from, to));
    }

    /// Adds a part `id` that holds `pages` to the fixture's.
    fn add_part(&self, id: &str, pages: &[&str]) {
        let path = self.root.join(parts::FILE);
        let mut list = fs::read_to_string(&path).unwrap();
        let _ = write!(
            list,
            "\n[[part]]\nid = \"{id}\"\ntitle = \"{id}\"\nanswers = \"What?\"\npages = {pages:?}\n"
        );
        fs::write(path, list).unwrap();
    }

    fn passes(&self) -> Outcome {
        let outcome = self.run();
        assert!(outcome.errors.is_empty(), "{:#?}", outcome.errors);
        outcome
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.public.join(file)).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn has(errors: &[String], part: &str) -> bool {
    errors.iter().any(|e| e.contains(part))
}

// -- the options --

#[test]
fn options_read_the_site_and_end_the_base_with_a_slash() {
    let options = Options::parse(&args(&[
        "--public",
        "site/public",
        "--base-url",
        "https://shuyi.dev",
        "--commit",
        "abc",
    ]))
    .unwrap();
    assert_eq!(
        options,
        Options {
            dir: PathBuf::from("site/public"),
            full_only: false,
            base_url: "https://shuyi.dev/".to_owned(),
            commit: "abc".to_owned(),
            base: None,
        }
    );
    let mut on_a_pr = args(&["--public", "p", "--base-url", "u", "--commit", "c"]);
    on_a_pr.extend(args(&["--base", "HEAD^1"]));
    let options = Options::parse(&on_a_pr).unwrap();
    assert_eq!(options.base.as_deref(), Some("HEAD^1"));
}

#[test]
fn options_full_only_take_out_and_no_public() {
    let full = Options::parse(&args(&[
        "--full-only",
        "--out",
        "dist",
        "--base-url",
        "https://a.invalid/",
        "--commit",
        "abc",
    ]))
    .unwrap();
    assert!(full.full_only);
    assert_eq!(full.dir, PathBuf::from("dist"));
    for wrong in [
        &[
            "--full-only",
            "--public",
            "p",
            "--base-url",
            "u",
            "--commit",
            "c",
        ][..],
        &["--out", "o", "--base-url", "u", "--commit", "c"],
        &["--public", "p", "--base-url", "u"],
        &["--public", "p", "--commit", "c"],
        &[
            "--public",
            "p",
            "--base-url",
            "u",
            "--commit",
            "c",
            "--extra",
        ],
        &["--public"],
    ] {
        assert_eq!(Options::parse(&args(wrong)), None, "{wrong:?}");
    }
}

// -- the front matter --

#[test]
fn the_front_matter_gives_each_key() {
    let text = "+++\ntitle = \"A\"\ndescription = \"B\"\nweight = 30\ndraft = true\n\n[extra]\nchapter = 3\nproject = true\nnewcomer = \"rust\"\n+++\n\nBody\n";
    let front = front_matter("a.md", text).unwrap();
    assert_eq!(front.title, "A");
    assert_eq!(front.description.as_deref(), Some("B"));
    assert_eq!(front.weight, 30);
    assert!(front.draft);
    assert_eq!(front.kind, Kind::Project);
    assert_eq!(front.newcomer.as_deref(), Some("rust"));
    assert_eq!(&text[front.body..], "\nBody\n");
    assert_eq!(front.body_line, 12);
    let lookup = front_matter("a.md", "+++\ntitle = \"A\"\n[extra]\nlookup = true\n+++\n").unwrap();
    assert_eq!(lookup.kind, Kind::Lookup);
}

#[test]
fn the_front_matter_has_defaults_but_a_title() {
    let front = front_matter("a.md", "+++\ntitle = \"A\"\n+++\n").unwrap();
    assert_eq!(
        (
            front.description,
            front.weight,
            front.draft,
            front.kind,
            front.newcomer
        ),
        (None, 0, false, Kind::Plain, None)
    );
    let e = front_matter("a.md", "+++\nweight = 1\n+++\n").unwrap_err();
    assert!(e.starts_with("a.md:1: no `title`"), "{e}");
}

#[test]
fn front_matter_that_isnt_toml_or_isnt_there_fails() {
    let e = front_matter("a.md", "+++\ntitle = \n+++\n").unwrap_err();
    assert!(e.contains("a.md: its front matter isn't TOML"), "{e}");
    let e = front_matter("a.md", "# A\n").unwrap_err();
    assert!(e.contains("a.md:1: no front matter"), "{e}");
    let e = front_matter("a.md", "+++\ntitle = \"A\"\n").unwrap_err();
    assert!(e.contains("no closing `+++`"), "{e}");
}

#[test]
fn a_slug_or_a_path_fails_on_its_line() {
    let e = front_matter("a.md", "+++\ntitle = \"A\"\nslug = \"b\"\n+++\n").unwrap_err();
    assert!(e.starts_with("a.md:3: sets `slug`"), "{e}");
    let e = front_matter("a.md", "+++\npath  = \"b\"\ntitle = \"A\"\n+++\n").unwrap_err();
    assert!(e.starts_with("a.md:2: sets `path`"), "{e}");
}

// -- the URL rule --

#[test]
fn a_url_is_the_file_s_name_or_its_folder_s() {
    assert_eq!(
        url_of("learn/book/quick-start.md").unwrap(),
        "learn/book/quick-start/"
    );
    assert_eq!(url_of("learn/book/_index.md").unwrap(), "learn/book/");
    assert_eq!(
        url_of("learn/guide/map/index.md").unwrap(),
        "learn/guide/map/"
    );
    assert_eq!(
        url_of("learn/errors/sh0001.md").unwrap(),
        "learn/errors/sh0001/"
    );
    assert_eq!(url_of("_index.md").unwrap(), "");
}

#[test]
fn a_name_not_in_slug_form_fails() {
    for source in [
        "learn/book/Quick-Start.md",
        "learn/book/quick_start.md",
        "learn/Book/a.md",
        "learn/2026-10-20-a.md",
        "learn/book/a.txt",
    ] {
        assert!(url_of(source).is_err(), "{source}");
    }
}

// -- the shortcodes --

fn snippets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/llms/site/snippets")
}

#[test]
fn a_snippet_is_its_anchor_s_lines_without_the_nested_anchors() {
    let source = "a\n// ANCHOR: all\nb\n    // ANCHOR: inner\n    c\n    // ANCHOR_END: inner\n// ANCHOR_END: all\nd\n";
    assert_eq!(anchored(source, "all").unwrap(), ["b", "    c"]);
    assert_eq!(anchored(source, "inner").unwrap(), ["    c"]);
    assert_eq!(anchored(source, "none"), None);
    assert_eq!(anchored("// ANCHOR: open\nb\n", "open"), None);
}

#[test]
fn a_snippet_is_the_same_text_as_its_anchored_lines() {
    let (text, errors) = expand(
        "a.md",
        "Before\n\n{{ snippet(file=\"src/garden.rs\", anchor=\"garden\") }}\n\nAfter\n",
        6,
        &snippets(),
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        text,
        "Before\n\n```rust\n/// A garden of rows.\npub struct Garden {\n    pub rows: u8,\n}\n```\n\nAfter\n"
    );
}

#[test]
fn engine_terms_is_appendix_as_table_drawn_from_its_data() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let snippets = root.join(SNIPPETS);
    let (text, errors) = expand(
        "from-another-engine.md",
        "Before\n\n{{ engine_terms() }}\n\nAfter\n",
        1,
        &snippets,
    );
    assert!(errors.is_empty(), "{errors:?}");
    insta::assert_snapshot!("twin-engine-terms", text);
    // The docs search reads the page with the same table (ticket 3413):
    // `shuyi-cli`'s, the full build's alone (ticket 3963).
    #[cfg(feature = "engine")]
    {
        let page =
            shuyi_cli::contract::docs::corpus::learn_page("book/from-another-engine.md").unwrap();
        assert!(page.unknown.is_empty(), "{:?}", page.unknown);
        let table = text
            .strip_prefix("Before\n\n")
            .and_then(|t| t.strip_suffix("\n\nAfter\n"))
            .unwrap();
        assert!(page.text.contains(table), "{}", page.text);
    }
    let (_, errors) = expand("a.md", "{{ engine_terms(x=1) }}", 3, &snippets);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("a.md:3: engine_terms: it takes no argument"),
        "{errors:?}"
    );
    let elsewhere = std::env::temp_dir().join(format!("llms-terms-{}", std::process::id()));
    let (_, errors) = expand(
        "a.md",
        "{{ engine_terms() }}",
        1,
        &elsewhere.join("snippets"),
    );
    assert!(
        errors[0].contains("engine_terms: site/data/engine-terms.toml"),
        "{errors:?}"
    );
}

#[test]
fn a_snippet_of_a_step_reads_the_tutorial_and_no_anchor_is_the_whole_file() {
    let root = std::env::temp_dir().join(format!("llms-step-{}", std::process::id()));
    let step = root.join("tutorial/01-new");
    fs::create_dir_all(&step).unwrap();
    let text = "first\n// ANCHOR: a\nsecond\n// ANCHOR_END: a\n";
    fs::write(step.join("f.ron"), text).unwrap();
    let snippets = root.join("snippets");
    let whole = snippet(
        "step=\"01-new\", file=\"f.ron\", language=\"ron\"",
        &snippets,
    );
    assert_eq!(whole.unwrap(), "```ron\nfirst\nsecond\n\n```");
    let one = snippet("step=\"01-new\", file=\"f.ron\", anchor=\"a\"", &snippets);
    assert_eq!(one.unwrap(), "```rust\nsecond\n```");
    let none = snippet("step=\"02-board\", file=\"f.ron\"", &snippets).unwrap_err();
    assert!(none.contains("site/tutorial/02-board/f.ron"), "{none}");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_snippet_takes_its_language_and_any_quotes() {
    let (text, errors) = expand(
        "a.md",
        "{{ snippet(language='ron',\n  file=`files/garden.ron`, anchor=\"rows\") }}",
        1,
        &snippets(),
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(text, "```ron\n(rows: 3)\n```");
}

#[test]
fn a_snippet_s_unknown_argument_missing_anchor_or_no_file_fails_on_its_line() {
    let (_, errors) = expand(
        "a.md",
        "a\n{{ snippet(file=\"src/garden.rs\", anchor=\"garden\", lang=\"en\") }}\n",
        4,
        &snippets(),
    );
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("a.md:5: snippet: no argument `lang`"),
        "{errors:?}"
    );
    let (_, errors) = expand(
        "a.md",
        "{{ snippet(file=\"src/garden.rs\", anchor=\"gone\") }}",
        1,
        &snippets(),
    );
    assert!(
        has(&errors, "a.md:1: snippet: no `// ANCHOR: gone`"),
        "{errors:?}"
    );
    let (_, errors) = expand("a.md", "{{ snippet(anchor=\"garden\") }}", 1, &snippets());
    assert!(has(&errors, "snippet: no `file`"), "{errors:?}");
}

#[test]
fn an_escaped_shortcode_becomes_plain() {
    let (text, errors) = expand(
        "a.md",
        "```text\n{{/* snippet(file=\"x\", anchor=\"y\") */}} and {%/* note() */%}\n```\n",
        1,
        &snippets(),
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        text,
        "```text\n{{ snippet(file=\"x\", anchor=\"y\") }} and {% note() %}\n```\n"
    );
}

#[test]
fn an_unknown_shortcode_fails_with_its_file_and_line_even_in_code() {
    let (_, errors) = expand(
        "a.md",
        "a\n\n{{ video(id=\"x\") }}\n\n```\n{% note(kind=\"tip\") %}\n```\n",
        5,
        &snippets(),
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors[0].starts_with("a.md:7: the shortcode `video`"),
        "{errors:?}"
    );
    assert!(
        errors[1].starts_with("a.md:10: the shortcode `note`"),
        "{errors:?}"
    );
}

#[test]
fn text_that_isnt_a_call_stays_as_it_is() {
    let body = "`{{name}}` and `{{ engine.docs }}` and {% if %}\n";
    let (text, errors) = expand("a.md", body, 1, &snippets());
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(text, body);
    let (_, errors) = expand("a.md", "{{ snippet(file=\"a\"\n", 1, &snippets());
    assert!(has(&errors, "has no closing `)`"), "{errors:?}");
}

#[test]
fn a_shortcode_left_outside_code_is_found() {
    let text =
        "# A\n\na {{ x }} b, `{{ inline }}`\n\n```\n{{ y }}\n```\n\n    {% z %}\n\n{% w %}\n";
    let errors = left_shortcodes("a/index.md", text);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].starts_with("a/index.md:3:"), "{errors:?}");
    assert!(errors[1].starts_with("a/index.md:11:"), "{errors:?}");
}

// -- the links --

fn twins() -> BTreeMap<String, String> {
    [
        ("learn/book/x.md", "learn/book/x/"),
        ("learn/_index.md", "learn/"),
    ]
    .into_iter()
    .map(|(source, url)| (source.to_owned(), url.to_owned()))
    .collect()
}

fn rewritten(text: &str) -> (String, Vec<String>) {
    let twins = twins();
    let site = Site {
        base: BASE,
        twins: &twins,
    };
    rewrite_links("a.md", text, "learn/book/y/", &site)
}

#[test]
fn a_zola_link_goes_to_the_twin_with_its_anchor() {
    let (text, errors) =
        rewritten("See [x](@/learn/book/x.md#the-rows) and [Learn](@/learn/_index.md).");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        text,
        "See [x](https://docs.invalid/engine/learn/book/x/index.md#the-rows) and \
         [Learn](https://docs.invalid/engine/learn/index.md)."
    );
}

#[test]
fn a_zola_link_outside_learn_goes_to_its_html_page() {
    let (text, errors) =
        rewritten("[News](@/news/_index.md \"News\"), [card](@/examples/hello-grid.md#play)");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        text,
        "[News](https://docs.invalid/engine/news/ \"News\"), \
         [card](https://docs.invalid/engine/examples/hello-grid/#play)"
    );
}

#[test]
fn a_relative_link_or_image_is_made_absolute_against_the_page() {
    let (text, errors) =
        rewritten("![a](a.png) [up](../x/) [z](<z file.txt>) [api](/api/shuyi/index.html)");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        text,
        "![a](https://docs.invalid/engine/learn/book/y/a.png) \
         [up](https://docs.invalid/engine/learn/book/x/) \
         [z](<https://docs.invalid/engine/learn/book/y/z file.txt>) \
         [api](https://docs.invalid/engine/api/shuyi/index.html)"
    );
}

#[test]
fn a_reference_definition_is_rewritten() {
    let (text, errors) =
        rewritten("The [log][l] and [x].\n\n[l]: @/changelog.md\n[x]:\n  @/learn/book/x.md\n");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        text,
        "The [log][l] and [x].\n\n[l]: https://docs.invalid/engine/changelog/\n[x]:\n  \
         https://docs.invalid/engine/learn/book/x/index.md\n"
    );
}

#[test]
fn web_links_anchors_and_code_stay_as_they_are() {
    let text = "[web](https://example.com/a.md) [here](#a) [mail](mailto:a@b.invalid) `[c](c.md)`\n\n```\n[d](d.md)\n```\n";
    let (out, errors) = rewritten(text);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out, text);
}

#[test]
fn a_zola_link_the_url_rule_doesnt_know_fails() {
    let (_, errors) = rewritten("[a](@/news/2026-10-20-hello.md)");
    assert!(
        has(&errors, "a.md: the link to `@/news/2026-10-20-hello.md`"),
        "{errors:?}"
    );
}

// -- the fixture site --

#[test]
fn the_fixture_s_llms_txt() {
    let fixture = Fixture::new("llms-txt");
    fixture.passes();
    insta::assert_snapshot!("llms-txt", fixture.read("llms.txt"));
}

#[test]
fn the_fixture_s_twin() {
    let fixture = Fixture::new("twin");
    fixture.passes();
    insta::assert_snapshot!("twin-start", fixture.read("learn/book/start/index.md"));
}

#[test]
fn the_fixture_s_llms_full_txt() {
    let fixture = Fixture::new("full");
    fixture.passes();
    insta::assert_snapshot!("llms-full-txt", fixture.read("llms-full.txt"));
}

#[test]
fn every_page_but_the_draft_has_its_twin() {
    let fixture = Fixture::new("twins");
    fixture.passes();
    for url in BUILT {
        let twin = fixture.read(&format!("{url}index.md"));
        assert!(twin.starts_with("# "), "{url}: {twin}");
        assert!(
            twin.contains(&format!("\nSource: {BASE}{url}\n")),
            "{url}: {twin}"
        );
    }
    assert!(!fixture.public.join("learn/book/draft/index.md").exists());
    assert!(!fixture.read("llms-full.txt").contains("A draft"));
}

#[test]
fn sections_and_pages_go_by_weight_then_by_name() {
    let fixture = Fixture::new("order");
    fixture.passes();
    let full = fixture.read("llms-full.txt");
    let titles: Vec<&str> = full.lines().filter(|line| line.starts_with("# ")).collect();
    assert_eq!(
        titles,
        [
            "# Shuyi Engine 0.3.0: every page of Learn",
            "# Learn",
            "# The book",
            "# Start",
            "# Later",
            "# The guide",
            "# Tips",
            "# The map",
        ]
    );
}

#[test]
fn the_schemas_are_copied_with_an_index() {
    let fixture = Fixture::new("schemas");
    fixture.passes();
    for name in [
        "versions.json",
        "hello.input.json",
        "hello.output.json",
        "wave.input.json",
    ] {
        let copied = fs::read(fixture.public.join("contract/schemas/v2").join(name)).unwrap();
        let source = fs::read(fixture.root.join(SCHEMAS).join(name)).unwrap();
        assert_eq!(copied, source, "{name}");
    }
    let index = fixture.read("contract/schemas/v2/index.md");
    assert!(
        index.contains(&format!(
            "| `hello` | [hello.input.json]({BASE}contract/schemas/v2/hello.input.json) | \
         [hello.output.json]({BASE}contract/schemas/v2/hello.output.json) |"
        )),
        "{index}"
    );
    assert!(index.contains("| `wave` | [wave.input.json]"), "{index}");
    assert!(index.contains(" | none |"), "{index}");
    assert!(
        fixture
            .read("llms.txt")
            .contains(&format!("({BASE}contract/schemas/v2/index.md)"))
    );
}

#[test]
fn the_api_links_name_each_shuyi_crate_by_rustdoc_s_folder() {
    let fixture = Fixture::new("api");
    let outcome = fixture.passes();
    assert!(
        has(&outcome.notes, "the links into api/ weren't checked"),
        "{:?}",
        outcome.notes
    );
    assert!(
        fixture
            .read("llms.txt")
            .contains(&format!("({BASE}llms/api.md)"))
    );
    let llms = fixture.read("llms/api.md");
    for lib in ["shuyi", "shuyi_core", "shuyi_window"] {
        assert!(
            llms.contains(&format!("({BASE}api/{lib}/index.html)")),
            "{lib}: {llms}"
        );
        // Its items as text, beside its HTML (ticket 3413).
        assert!(
            llms.contains(&format!("[its items as text]({BASE}api/{lib}.txt)")),
            "{lib}: {llms}"
        );
    }
    assert!(!llms.contains("helper"), "{llms}");
    // Not a crate of api.toml, though `shuyi-*` (ticket 3955).
    assert!(!llms.contains("shuyi_guard"), "{llms}");

    // With the API docs built, a missing crate is a broken link, and so is
    // a missing text file.
    put(&fixture.public, "api/shuyi/index.html", "");
    put(&fixture.public, "api/shuyi_core/index.html", "");
    put(&fixture.public, "api/shuyi.txt", "");
    put(&fixture.public, "api/shuyi_core.txt", "");
    put(&fixture.public, "api/shuyi_window.txt", "");
    let outcome = fixture.run();
    assert_eq!(outcome.errors.len(), 1, "{:?}", outcome.errors);
    assert!(
        has(&outcome.errors, "api/shuyi_window/index.html names no file"),
        "{:?}",
        outcome.errors
    );
    fs::remove_file(fixture.public.join("api/shuyi_core.txt")).unwrap();
    put(&fixture.public, "api/shuyi_window/index.html", "");
    let outcome = fixture.run();
    assert_eq!(outcome.errors.len(), 1, "{:?}", outcome.errors);
    assert!(
        has(&outcome.errors, "api/shuyi_core.txt names no file"),
        "{:?}",
        outcome.errors
    );
    assert!(
        !has(&outcome.notes, "the API links weren't checked"),
        "{:?}",
        outcome.notes
    );
}

#[test]
fn llms_txt_says_none_yet_without_a_released_copy() {
    let fixture = Fixture::new("none-yet");
    fixture.passes();
    assert!(
        fixture
            .read("llms.txt")
            .contains("## Released versions\n\nNone yet.\n")
    );
}

#[test]
fn llms_txt_lists_the_released_copies_newest_first() {
    let fixture = Fixture::new("released");
    for version in ["v0.2", "v0.10", "v1.0"] {
        put(
            &fixture.public,
            &format!("{version}/llms-full.txt"),
            "frozen\n",
        );
    }
    put(&fixture.public, "v0.3/index.html", "no copy here\n");
    put(&fixture.public, "vnext/llms-full.txt", "not a version\n");
    fixture.passes();
    let llms = fixture.read("llms.txt");
    let listed: Vec<&str> = llms
        .lines()
        .filter(|line| line.starts_with("- [Shuyi Engine "))
        .collect();
    assert_eq!(
        listed,
        [
            format!(
                "- [Shuyi Engine 1.0]({BASE}v1.0/llms-full.txt): every page of Learn, as released"
            ),
            format!(
                "- [Shuyi Engine 0.10]({BASE}v0.10/llms-full.txt): every page of Learn, as released"
            ),
            format!(
                "- [Shuyi Engine 0.2]({BASE}v0.2/llms-full.txt): every page of Learn, as released"
            ),
        ]
    );
    assert!(!llms.contains("None yet"));
}

/// The full file is a download, with no cap (ticket 4413).
#[test]
fn a_full_file_over_400_000_bytes_passes() {
    let fixture = Fixture::new("no-cap");
    for n in 0..11 {
        let page = format!("long-{n}");
        put(
            &fixture.root,
            &format!("site/content/learn/guide/{page}.md"),
            &format!("+++\ntitle = \"Long\"\n+++\n\n{}\n", "words ".repeat(6_200)),
        );
        let html = format!("learn/guide/{page}/index.html");
        put(&fixture.public, &html, "");
        fixture.add_part(&page, &[&format!("guide/{page}.md")]);
    }
    let outcome = fixture.passes();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    let size = fixture.read("llms-full.txt").len();
    assert!(size > 400_000, "{size}");
    assert!(has(
        &outcome.notes,
        &format!("llms-full.txt: {size} bytes, about {} tokens", size / 4)
    ));
}

/// Two PRs that each fit put the topic `start` a byte over its cap: `main`,
/// and a PR that adds nothing to it or adds to another topic, are warned,
/// and a PR that adds a byte or a section to it fails (tickets 3989 and
/// 4413).
#[test]
fn a_topic_over_its_cap_fails_only_the_pr_that_grew_it() {
    let learn = "site/content/learn";
    let capped = |name: &str, edits: &[(&str, &str, &str)]| {
        let fixture = Fixture::new(name);
        fixture.replace(parts::FILE, "cap = 40_000", "cap = 1_038");
        for (file, from, to) in edits {
            fixture.replace(file, from, to);
        }
        fixture
    };
    let (start, tips) = (
        format!("{learn}/book/start.md"),
        format!("{learn}/guide/tips.md"),
    );
    let fixture = capped("topic", &[]);
    let same = capped("topic-same", &[]);
    let other = capped("topic-other", &[(&tips, "page short", "page")]);
    let over = "llms/start.md is 1,039 bytes, over its cap of 1,038 (`cap` in \
                site/data/doc-parts.toml)";
    for left in [
        fixture.run(),
        fixture.run_since(&same),
        fixture.run_since(&other),
    ] {
        assert!(left.errors.is_empty(), "{left:?}");
        assert_eq!(left.warnings.len(), 1, "{left:?}");
        assert!(left.warnings[0].starts_with(over), "{left:?}");
    }
    let shorter = capped("topic-shorter", &[(&start, "A garden:", "A garden")]);
    let moved = capped(
        "topic-moved",
        &[
            (parts::FILE, ", \"book/later.md\"]", "]"),
            (
                parts::FILE,
                "[\"book/later.md#the-rows\"",
                "[\"book/later.md\"",
            ),
        ],
    );
    for (before, grew) in [
        (
            &shorter,
            "this branch grew site/content/learn/book/start.md by 1.",
        ),
        (
            &moved,
            "this branch grew site/content/learn/book/later.md by ",
        ),
    ] {
        let outcome = fixture.run_since(before);
        assert!(outcome.warnings.is_empty(), "{outcome:?}");
        assert_eq!(outcome.errors.len(), 1, "{outcome:?}");
        assert!(outcome.errors[0].starts_with(over), "{outcome:?}");
        assert!(outcome.errors[0].contains(grew), "{outcome:?}");
    }
    // The branch that adds the topics is held to every cap.
    fs::remove_file(same.root.join(parts::FILE)).unwrap();
    let first = fixture.run_since(&same);
    assert_eq!(first.errors.len(), 1, "{first:?}");
}

#[test]
fn an_llms_txt_over_its_budget_fails_only_the_pr_that_grew_it() {
    let fixture = Fixture::new("index");
    let before = Fixture::new("index-before");
    fixture.passes();
    let size = fixture.read("llms.txt").len();
    let header = fs::read_to_string(fixture.root.join(HEADER)).unwrap();
    let pad = |fixture: &Fixture, bytes: usize| {
        let text = format!("{}\n\n{}", header.trim_end(), "a".repeat(bytes));
        put(&fixture.root, HEADER, &text);
    };
    let fits = INDEX_BUDGET_BYTES - size - 2;
    pad(&fixture, fits);
    pad(&before, fits);
    let outcome = fixture.passes();
    assert!(outcome.warnings.is_empty(), "{outcome:?}");
    assert_eq!(fixture.read("llms.txt").len(), INDEX_BUDGET_BYTES);

    pad(&fixture, fits + 1);
    let over = "llms.txt is 10,001 bytes, over its cap of 10,000";
    let outcome = fixture.passes();
    assert_eq!(outcome.warnings.len(), 1, "{outcome:?}");
    assert!(outcome.warnings[0].starts_with(over), "{outcome:?}");
    let grew = fixture.run_since(&before);
    assert_eq!(grew.errors.len(), 1, "{grew:?}");
    assert!(grew.errors[0].starts_with(over), "{grew:?}");
    let named = "this branch grew site/llms-header.md by 1.";
    assert!(grew.errors[0].contains(named), "{grew:?}");
    pad(&before, fits + 1);
    let left = fixture.run_since(&before);
    assert!(left.errors.is_empty(), "{left:?}");
    assert_eq!(left.warnings.len(), 1, "{left:?}");
}

/// A new page of Learn asks for its part, by the file to edit.
#[test]
fn a_new_page_in_no_part_fails_naming_the_list() {
    let fixture = Fixture::new("no-part");
    put(
        &fixture.root,
        "site/content/learn/guide/new.md",
        "+++\ntitle = \"New\"\n+++\n\nA page.\n",
    );
    put(&fixture.public, "learn/guide/new/index.html", "");
    let outcome = fixture.run();
    assert_eq!(outcome.errors.len(), 1, "{:?}", outcome.errors);
    assert!(
        outcome.errors[0].starts_with("site/data/doc-parts.toml: no part has `guide/new.md`"),
        "{:?}",
        outcome.errors
    );
    // The full file alone reads no parts.
    let options = Options {
        dir: fixture.root.join("out"),
        full_only: true,
        ..fixture.options()
    };
    let outcome = fixture.run_with(&options);
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    fixture.add_part("new", &["guide/new.md"]);
    fixture.passes();
    assert!(fixture.read("llms/new.md").contains("A page."));

    fs::remove_file(fixture.root.join(parts::FILE)).unwrap();
    let outcome = fixture.run();
    assert!(
        has(&outcome.errors, "site/data/doc-parts.toml: "),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn the_fixture_s_part() {
    let fixture = Fixture::new("part");
    fixture.passes();
    insta::assert_snapshot!("part-guide", fixture.read("llms/guide.md"));
}

/// A part's links are checked, by its own name.
#[test]
fn a_part_s_broken_link_fails_naming_the_part() {
    let fixture = Fixture::new("part-links");
    put(
        &fixture.root,
        "site/content/learn/guide/tips.md",
        "+++\ntitle = \"Tips\"\n+++\n\nSee [nothing](/gone/).\n",
    );
    let outcome = fixture.run();
    assert_eq!(outcome.errors.len(), 1, "{:?}", outcome.errors);
    assert!(
        outcome.errors[0].starts_with("llms/guide.md:")
            && outcome.errors[0].contains("/gone/ names no file"),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn a_page_zola_didnt_build_fails() {
    let fixture = Fixture::new("unbuilt");
    fs::remove_file(fixture.public.join("learn/guide/tips/index.html")).unwrap();
    let outcome = fixture.run();
    // And the map's link to it, in its topic.
    assert_eq!(outcome.errors.len(), 2, "{:?}", outcome.errors);
    assert!(has(&outcome.errors, "llms/guide.md:"));
    assert!(
        outcome.errors[0].starts_with(
            "site/content/learn/guide/tips.md:1: Zola built no /learn/guide/tips/index.html"
        ),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn an_unknown_shortcode_in_a_page_fails_the_command() {
    let fixture = Fixture::new("unknown");
    put(
        &fixture.root,
        "site/content/learn/guide/tips.md",
        "+++\ntitle = \"Tips\"\n+++\n\nWatch:\n\n{{ video(id=\"x\") }}\n",
    );
    let outcome = fixture.run();
    assert!(
        has(
            &outcome.errors,
            "site/content/learn/guide/tips.md:7: the shortcode `video`"
        ),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn a_page_with_a_slug_fails_the_command() {
    let fixture = Fixture::new("slug");
    put(
        &fixture.root,
        "site/content/learn/guide/tips.md",
        "+++\ntitle = \"Tips\"\nslug = \"hints\"\n+++\n",
    );
    let outcome = fixture.run();
    assert!(
        has(
            &outcome.errors,
            "site/content/learn/guide/tips.md:3: sets `slug`"
        ),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn a_broken_llms_txt_link_fails_on_its_line() {
    let fixture = Fixture::new("links");
    let facts = Facts {
        version: "0.3.0".to_owned(),
        commit: COMMIT.to_owned(),
        date: "2026-10-28".to_owned(),
        base: BASE.to_owned(),
    };
    let llms = format!(
        "# A\n\n- [built]({BASE}learn/#top)\n- [gone]({BASE}learn/gone/index.md)\n\
         - [api]({BASE}api/shuyi/index.html)\n\
         - [here](https://raw.githubusercontent.com/{REPO}/{COMMIT}/docs/contract.md)\n\
         - [not here](https://github.com/{REPO}/blob/{COMMIT}/docs/gone.md)\n\
         - [elsewhere](https://example.com/gone)\n"
    );
    let unbuilt = Unbuilt {
        dirs: &["api/"],
        api_libs: &["shuyi"],
    };
    let errors = check_links(
        "llms.txt",
        &llms,
        &facts,
        &fixture.root,
        &fixture.public,
        &unbuilt,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors[0].starts_with(&format!(
            "llms.txt:4: {BASE}learn/gone/index.md names no file"
        )),
        "{errors:?}"
    );
    assert!(
        errors[1].starts_with("llms.txt:7: ")
            && errors[1].contains("names docs/gone.md, which isn't in the checkout"),
        "{errors:?}"
    );
    let built = Unbuilt {
        dirs: &[],
        api_libs: &["shuyi"],
    };
    let errors = check_links(
        "llms.txt",
        &llms,
        &facts,
        &fixture.root,
        &fixture.public,
        &built,
    );
    assert!(has(&errors, "llms.txt:5: "), "{errors:?}");
}

/// With `api/` unbuilt (CI's `site` job), an API link is still held to the
/// crates of `api.toml`: one to a crate of no row fails, as pages.yml would
/// fail it after the merge (ticket 3955).
#[test]
fn an_api_link_to_a_crate_of_no_row_fails_without_the_api_folder() {
    let fixture = Fixture::new("api-shape");
    let facts = Facts {
        version: "0.3.0".to_owned(),
        commit: COMMIT.to_owned(),
        date: "2026-10-28".to_owned(),
        base: BASE.to_owned(),
    };
    let llms = format!(
        "# A\n\n- [html]({BASE}api/shuyi_core/index.html)\n- [text]({BASE}api/shuyi_core.txt)\n\
         - [guard]({BASE}api/shuyi_guard.txt)\n- [guard]({BASE}api/shuyi_guard/index.html)\n\
         - [deep]({BASE}api/shuyi_core/struct.Rng.html)\n"
    );
    let unbuilt = Unbuilt {
        dirs: &["api/", "changes/"],
        api_libs: &["shuyi", "shuyi_core"],
    };
    let errors = check_links(
        "llms.txt",
        &llms,
        &facts,
        &fixture.root,
        &fixture.public,
        &unbuilt,
    );
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(
        errors[0].starts_with(&format!(
            "llms.txt:5: {BASE}api/shuyi_guard.txt names no crate of site/data/api.toml"
        )),
        "{errors:?}"
    );
    assert!(errors[1].starts_with("llms.txt:6: "), "{errors:?}");
    // Only the two links pages.yml writes per crate have a shape.
    assert!(errors[2].starts_with("llms.txt:7: "), "{errors:?}");
}

/// `cargo xtask llms` holds `api.toml` to the packages under `crates/`,
/// with and without `--full-only` (ticket 3955, from site/check-build.sh).
#[test]
fn a_published_crate_with_no_row_fails_and_an_unpublished_one_passes() {
    let fixture = Fixture::new("rows");
    // The fixture's shuyi-guard says `publish = false`, and has no row.
    fixture.passes();
    put(
        &fixture.root,
        "crates/guard/Cargo.toml",
        "[package]\nname = \"shuyi-guard\"\n",
    );
    let missing = "site/data/api.toml has no row for shuyi-guard (its API docs, /api/shuyi_guard/)";
    let outcome = fixture.run();
    assert_eq!(outcome.errors, [missing]);
    let options = Options {
        dir: fixture.root.join("out"),
        full_only: true,
        ..fixture.options()
    };
    let outcome = fixture.run_with(&options);
    assert_eq!(outcome.errors, [missing]);

    // A row naming no package is named, by `llms` and its list alike.
    fs::remove_file(fixture.root.join("crates/guard/Cargo.toml")).unwrap();
    put(
        &fixture.root,
        "site/data/api.toml",
        &format!("{API_TOML_ROWS}\n[[crate]]\nname = \"shuyi_gone\"\ntext = \"d\"\n"),
    );
    let stray = "site/data/api.toml: the row shuyi_gone names no shuyi package under crates/";
    let outcome = fixture.run();
    assert_eq!(outcome.errors, [stray, stray]);
}

#[test]
fn full_only_writes_llms_full_txt_alone() {
    let fixture = Fixture::new("full-only");
    let out = fixture.root.join("out");
    let options = Options {
        dir: out.clone(),
        full_only: true,
        ..fixture.options()
    };
    // No Zola output: nothing reads it.
    fs::remove_dir_all(&fixture.public).unwrap();
    let outcome = fixture.run_with(&options);
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    let written: Vec<String> = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(written, ["llms-full.txt"]);
    assert!(
        fs::read_to_string(out.join("llms-full.txt"))
            .unwrap()
            .contains("# Start")
    );
}

#[test]
fn a_commit_with_no_date_fails() {
    let fixture = Fixture::new("no-date");
    let outcome = run(
        &fixture.root,
        &fixture.options(),
        &Env {
            date: &|commit: &str| Err(format!("no commit {commit}")),
            learn_before: None,
        },
    );
    assert_eq!(outcome.errors, [format!("no commit {COMMIT}")]);
}

#[test]
fn git_dates_a_commit_of_this_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let date = git_date(&root)("HEAD").unwrap();
    assert_eq!(date.len(), 10, "{date}");
    assert!(git_date(&root)("not-a-commit").is_err());
}

// -- the tutorial's pictures (ticket 2818) --

/// A site with the list of tries, `tries`, and the pictures in `pictures`.
fn tries_site(name: &str, tries: &str, pictures: &[&str]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("llms-tries-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "tutorial/tries.toml", tries);
    for picture in pictures {
        put(&root, &format!("static/tutorial-tries/{picture}"), "png");
    }
    root
}

const BLUE: &str = "[blue]\nstep = \"01-new\"\nalt = \"Yellow\"\nafter = \"Blue\"\n\
    [[blue.edits]]\nfile = \"files/palette.ron\"\nfind = \"one\\ntwo\"\nreplace = \"three\"\n";

#[test]
fn a_try_is_its_edits_as_a_diff_and_its_pictures_as_images() {
    let root = tries_site("both", BLUE, &["blue/before.png", "blue/after.png"]);
    let text = try_it("name=\"blue\"", &root.join("snippets")).unwrap();
    assert_eq!(
        text,
        "In `files/palette.ron`:\n\n```diff\n- one\n- two\n+ three\n```\n\n\
         ![Yellow](/tutorial-tries/blue/before.png)\n\n![Blue](/tutorial-tries/blue/after.png)"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_try_of_the_rust_code_says_it_needs_a_build() {
    let list = BLUE.replace("files/palette.ron", "src/title.rs");
    let root = tries_site("rust", &list, &["blue/before.png", "blue/after.png"]);
    let text = try_it("name=\"blue\"", &root.join("snippets")).unwrap();
    assert!(
        text.ends_with(&format!("after.png)\n\n{TRY_RUST}")),
        "{text}"
    );
    assert!(TRY_RUST.contains("on your own machine"), "{TRY_RUST}");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_try_with_no_edits_is_one_picture() {
    let list = "[title]\nstep = \"01-new\"\nalt = \"The title\"\n";
    let root = tries_site("one", list, &["title/before.png"]);
    let text = try_it("name=\"title\"", &root.join("snippets")).unwrap();
    assert_eq!(text, "![The title](/tutorial-tries/title/before.png)");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_try_s_missing_picture_unknown_name_or_argument_fails() {
    let root = tries_site("missing", BLUE, &["blue/before.png"]);
    let snippets = root.join("snippets");
    let picture = try_it("name=\"blue\"", &snippets).unwrap_err();
    assert!(picture.contains("blue/after.png"), "{picture}");
    assert!(
        picture.contains("cargo xtask tutorial-tries blue"),
        "{picture}"
    );
    let name = try_it("name=\"red\"", &snippets).unwrap_err();
    assert!(name.contains("no try `red`"), "{name}");
    let argument = try_it("color=\"red\"", &snippets).unwrap_err();
    assert!(argument.contains("no argument `color`"), "{argument}");
    fs::remove_dir_all(&root).unwrap();
}
// -- the examples' shots (ticket 2813) --

/// A site with the shots `shots` copied into its `static/shots/`.
fn shots_site(name: &str, shots: &[&str]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("llms-shots-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    for shot in shots {
        put(&root, &format!("static/shots/{shot}"), "png");
    }
    root
}

#[test]
fn a_shot_is_its_image_and_its_caption_in_italics() {
    let root = shots_site("both", &["hello-grid/menu.png"]);
    let snippets = root.join("snippets");
    let plain = shot(
        r#"example="hello-grid", name="menu", alt="The stage, and a question over it""#,
        &snippets,
    );
    assert_eq!(
        plain.unwrap(),
        "![The stage, and a question over it](/shots/hello-grid/menu.png)"
    );
    let captioned = shot(
        r#"example="hello-grid", name="menu", alt="A menu", caption="Two screens on the stack""#,
        &snippets,
    );
    assert_eq!(
        captioned.unwrap(),
        "![A menu](/shots/hello-grid/menu.png)\n\n*Two screens on the stack*"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_shot_s_missing_file_alt_or_unknown_argument_fails() {
    let root = shots_site("missing", &["hello-grid/menu.png"]);
    let snippets = root.join("snippets");
    let file = shot(r#"example="hello-grid", name="stage", alt="A""#, &snippets).unwrap_err();
    assert!(
        file.starts_with("shot: site/static/shots/hello-grid/stage.png isn't there"),
        "{file}"
    );
    assert!(file.contains("frame-png --shot stage"), "{file}");
    let alt = shot(r#"example="hello-grid", name="menu""#, &snippets).unwrap_err();
    assert_eq!(alt, "shot: `hello-grid/menu` has no `alt`");
    let empty = shot(r#"example="hello-grid", name="menu", alt="""#, &snippets).unwrap_err();
    assert_eq!(empty, alt);
    let argument = shot(
        r#"example="hello-grid", name="menu", alt="A", size="2""#,
        &snippets,
    );
    assert!(argument.unwrap_err().contains("no argument `size`"));
    fs::remove_dir_all(&root).unwrap();
}

/// A page of the fixture with a shot: its twin has the image at the site's
/// address, and a shot the site lacks fails with the page and its line.
#[test]
fn the_fixture_s_twin_of_a_page_with_a_shot() {
    let fixture = Fixture::new("shot");
    put(&fixture.root, "site/static/style.css", "");
    let page = "site/content/learn/book/later.md";
    let text = fs::read_to_string(fixture.root.join(page)).unwrap();
    let call = "{{ shot(example=\"hello-grid\", name=\"stage\", alt=\"The stage\", \
                caption=\"Your piece and the foe\") }}";
    put(&fixture.root, page, &format!("{text}\n{call}\n"));
    let line = text.lines().count() + 2;
    let errors = fixture.run().errors;
    assert!(
        has(
            &errors,
            &format!("later.md:{line}: shot: site/static/shots/hello-grid/stage.png isn't there")
        ),
        "{errors:#?}"
    );
    put(
        &fixture.root,
        "site/static/shots/hello-grid/stage.png",
        "png",
    );
    fixture.passes();
    let twin = fixture.read("learn/book/later/index.md");
    assert!(
        twin.contains(&format!(
            "![The stage]({BASE}shots/hello-grid/stage.png)\n\n*Your piece and the foe*"
        )),
        "{twin}"
    );
}

// -- the book's projects, and the pages for newcomers (ADR-0090 §3, §5) --

/// The fixture with a project of the book, `book/box-pusher/`, its landing
/// page and a step that keeps its old address as an alias.
fn with_project(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    put(
        &fixture.root,
        "site/content/learn/book/box-pusher/_index.md",
        "+++\ntitle = \"Project: a box-pushing puzzle\"\naliases = [\"learn/tutorial/\"]\n\n[extra]\nproject = true\ncode = \"tutorial\"\n+++\n\nFrom nothing.\n",
    );
    put(
        &fixture.root,
        "site/content/learn/book/box-pusher/01-new.md",
        "+++\ntitle = \"A new game\"\nweight = 1\naliases = [\"learn/tutorial/01-new/\"]\n\n[extra]\nstep = 1\nfollows = \"start\"\n+++\n\nFirst steps.\n",
    );
    put(&fixture.public, "learn/book/box-pusher/index.html", "");
    put(
        &fixture.public,
        "learn/book/box-pusher/01-new/index.html",
        "",
    );
    fixture
}

#[test]
fn a_project_has_its_twins_and_lines_but_stays_out_of_the_full_file() {
    let fixture = with_project("project");
    fixture.passes();
    let llms = fixture.read("llms.txt");
    assert!(
        llms.contains("learn/book/box-pusher/index.md), the list of its 1 pages\n"),
        "{llms}"
    );
    assert!(!llms.contains("01-new"), "{llms}");
    let project = fixture.read("learn/book/box-pusher/index.md");
    assert!(
        project.ends_with(&format!(
            "From nothing.\n\n## Its pages\n\n- [A new game]({BASE}learn/book/box-pusher/01-new/index.md)\n"
        )),
        "{project}"
    );
    let full = fixture.read("llms-full.txt");
    assert!(!full.contains("First steps."), "{full}");
    assert!(!full.contains("From nothing."), "{full}");
    assert!(full.contains("leaves out the book's projects"), "{full}");
}

/// A how-to page (ticket 2843), as `cargo xtask site-data` writes the
/// skill pack's: its twin and its line in `llms.txt`, and nothing of it in
/// the full file, as an agent has the skills themselves.
#[test]
fn a_how_to_page_keeps_its_twin_and_is_out_of_the_full_file() {
    let fixture = Fixture::new("how-to");
    put(
        &fixture.root,
        "site/content/learn/how-to/_index.md",
        "+++\ntitle = \"How-to\"\nsort_by = \"weight\"\n\n[extra]\nskills = true\n+++\n\nEach task.\n",
    );
    put(
        &fixture.root,
        "site/content/learn/how-to/shuyi-input.md",
        "+++\ntitle = \"Input: actions, never keys\"\nweight = 10\n+++\n\nRebinding, step by step.\n",
    );
    put(&fixture.public, "learn/how-to/index.html", "");
    put(&fixture.public, "learn/how-to/shuyi-input/index.html", "");
    fixture.passes();
    let list = fixture.read("learn/how-to/index.md");
    assert!(
        list.contains(&format!("{BASE}learn/how-to/shuyi-input/index.md")),
        "{list}"
    );
    assert!(
        fixture
            .read("learn/how-to/shuyi-input/index.md")
            .contains("Rebinding, step by step.")
    );
    let full = fixture.read("llms-full.txt");
    assert!(!full.contains("Rebinding, step by step."), "{full}");
    assert!(!full.contains("Each task."), "{full}");
}

/// The fixture with a section read by name, `guide/codes/`
/// (`extra.lookup`, as `site/errors.sh` writes the problem codes'), and two
/// of its pages.
fn with_lookup(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    put(
        &fixture.root,
        "site/content/learn/guide/codes/_index.md",
        "+++\ntitle = \"Codes\"\ndescription = \"By name.\"\nweight = 30\nsort_by = \"weight\"\n\n[extra]\nlookup = true\n+++\n\nEach code's page.\n",
    );
    put(
        &fixture.root,
        "site/content/learn/guide/codes/sh0002.md",
        "+++\ntitle = \"SH0002: the second\"\nweight = 2\n+++\n\nWhat the second means.\n",
    );
    put(
        &fixture.root,
        "site/content/learn/guide/codes/sh0001.md",
        "+++\ntitle = \"SH0001: the first\"\ndescription = \"It comes first.\"\nweight = 1\n+++\n\nWhat the first means.\n",
    );
    for url in ["codes/", "codes/sh0001/", "codes/sh0002/"] {
        put(&fixture.public, &format!("learn/guide/{url}index.html"), "");
    }
    fixture
}

#[test]
fn a_lookup_sections_pages_are_listed_in_the_full_file_not_held() {
    let fixture = with_lookup("lookup");
    fixture.passes();
    // Each page keeps its twin, and its line in its section's.
    insta::assert_snapshot!("list-codes", fixture.read("learn/guide/codes/index.md"));
    let llms = fixture.read("llms.txt");
    assert!(
        llms.contains("learn/guide/codes/index.md), the list of its 2 pages: By name.\n"),
        "{llms}"
    );
    assert!(!llms.contains("sh0001"), "{llms}");
    assert!(
        fixture
            .read("learn/guide/codes/sh0001/index.md")
            .contains("What the first means.")
    );
    // The full file holds the section's own page and a line for each of its
    // pages, in their order, but not the pages.
    let full = fixture.read("llms-full.txt");
    assert!(full.contains("Each code's page."), "{full}");
    assert!(!full.contains("What the first means."), "{full}");
    assert!(!full.contains("What the second means."), "{full}");
    let first = format!("- [SH0001: the first]({BASE}learn/guide/codes/sh0001/index.md)\n");
    let second = format!("- [SH0002: the second]({BASE}learn/guide/codes/sh0002/index.md)\n");
    let (at_first, at_second) = (full.find(&first), full.find(&second));
    assert!(at_first.is_some() && at_first < at_second, "{full}");
    assert!(full.contains("as the problem codes are"), "{full}");
    // The rest of Learn is whole, as before.
    assert!(full.contains("Keep each page short."), "{full}");
}

#[test]
fn the_problem_codes_section_is_a_lookup() {
    let script =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/errors.sh"))
            .unwrap();
    let front = script
        .split("+++")
        .nth(1)
        .expect("site/errors.sh writes the section's front matter");
    let front = front_matter("site/errors.sh", &format!("+++{front}+++\n")).unwrap();
    assert_eq!(
        front.kind,
        Kind::Lookup,
        "site/errors.sh's section has no `extra.lookup = true`"
    );
}

#[test]
fn a_step_twin_names_the_books_codespace_and_its_folder() {
    let fixture = with_project("codespace");
    fixture.passes();
    let step = fixture.read("learn/book/box-pusher/01-new/index.md");
    assert!(
        step.contains(&format!("Open this book in a Codespace: <{CODESPACE}>.")),
        "{step}"
    );
    assert!(
        step.contains("your own build of this step, the folder `01-new/`"),
        "{step}"
    );
    assert!(step.contains("built again each time you save"), "{step}");
    assert!(
        step.find("Codespace:") < step.find("First steps."),
        "{step}"
    );
    // The project's own page isn't a step.
    let project = fixture.read("learn/book/box-pusher/index.md");
    assert!(!project.contains("Open this book"), "{project}");
    // A step with no Rust tabs names none.
    assert!(!step.contains("edits its Rust too"), "{step}");
}

#[test]
fn a_step_twin_names_the_rust_files_its_playground_edits_in_the_codespace() {
    let fixture = with_project("rust-tabs");
    put(
        &fixture.root,
        "site/content/learn/book/box-pusher/01-new.md",
        "+++\ntitle = \"A new game\"\nweight = 1\naliases = [\"learn/tutorial/01-new/\"]\n\n[extra]\nstep = 1\n\
         files = [\"en.ron\"]\nrust = [\"crates/game/src/title.rs\", \"crates/game/src/lib.rs\"]\nfollows = \"start\"\n+++\n\nFirst steps.\n",
    );
    fixture.passes();
    let step = fixture.read("learn/book/box-pusher/01-new/index.md");
    assert!(
        step.contains(
            "In the Codespace, this step's playground edits its Rust too, a tab for each of \
             `01-new/crates/game/src/title.rs`, `01-new/crates/game/src/lib.rs`: **Run** saves"
        ),
        "{step}"
    );
    assert!(
        step.find("edits its Rust too") < step.find("First steps."),
        "{step}"
    );
}

#[test]
fn the_codespace_is_the_sites() {
    let config =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/config.toml"))
            .unwrap();
    assert!(
        config.contains(&format!("codespace = \"{CODESPACE}\"")),
        "site/config.toml's extra.codespace isn't {CODESPACE}"
    );
}

#[test]
fn an_aliased_page_gets_one_twin_at_its_new_address() {
    let fixture = with_project("aliased");
    fixture.passes();
    assert!(
        fixture
            .read("learn/book/box-pusher/01-new/index.md")
            .contains("First steps.")
    );
    assert!(
        !fixture
            .public
            .join("learn/tutorial/01-new/index.md")
            .exists()
    );
    assert!(!fixture.public.join("learn/tutorial/index.md").exists());
}

#[test]
fn a_page_for_a_newcomer_to_programming_stays_out_of_the_full_file() {
    let fixture = Fixture::new("newcomer");
    for (file, to, text) in [
        ("before.md", "programming", "What a program is."),
        ("engine.md", "shuyi", "What a screen is."),
    ] {
        put(
            &fixture.root,
            &format!("site/content/learn/book/{file}"),
            &format!("+++\ntitle = \"{file}\"\n\n[extra]\nnewcomer = \"{to}\"\n+++\n\n{text}\n"),
        );
        put(
            &fixture.public,
            &format!("learn/book/{}/index.html", file.trim_end_matches(".md")),
            "",
        );
    }
    fixture.add_part("engine", &["book/engine.md"]);
    fixture.passes();
    // In no topic and no list, it keeps its line in llms.txt.
    let llms = fixture.read("llms.txt");
    assert!(
        llms.contains(&format!(
            "- [before.md]({BASE}learn/book/before/index.md)\n"
        )),
        "{llms}"
    );
    assert!(!llms.contains("book/engine/index.md"), "{llms}");
    assert!(
        fixture
            .read("learn/book/before/index.md")
            .contains("What a program is.")
    );
    let full = fixture.read("llms-full.txt");
    assert!(!full.contains("What a program is."), "{full}");
    assert!(full.contains("What a screen is."), "{full}");
}

/// The fixture with a page whose passages are marked for each newcomer, a
/// snippet inside the `rust` one (ADR-0090 §5).
fn with_marks(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    put(
        &fixture.root,
        "site/content/learn/book/marked.md",
        "+++\ntitle = \"Marked\"\n+++\n\nFor everyone.\n\n{% newcomer(to=\"programming\", topic=\"a file\") %}\nA file holds text.\n{% end %}\n\n{% newcomer(to=\"rust\", topic=\"`struct`\") %}\nA `struct` holds fields:\n\n{{ snippet(file=\"src/garden.rs\", anchor=\"rows\") }}\n{% end %}\n\n{% newcomer(to=\"games\", topic=\"a frame\") %}\nA game draws a frame many times a second.\n{% end %}\n\n{% newcomer(to=\"shuyi\", topic=\"a screen\") %}\nA screen draws the game.\n{% end %}\n\nThe end.\n",
    );
    put(&fixture.public, "learn/book/marked/index.html", "");
    fixture.add_part("marked", &["book/marked.md"]);
    fixture
}

#[test]
fn a_marked_passage_is_a_blockquote_under_its_label_in_the_twin() {
    let fixture = with_marks("marks-twin");
    fixture.passes();
    let twin = fixture.read("learn/book/marked/index.md");
    assert!(
        twin.contains(
            "For everyone.\n\n> **New to programming?** a file\n>\n> A file holds text.\n\n\
             > **New to Rust?** `struct`\n>\n> A `struct` holds fields:\n>\n> ```rust\n>     pub rows: u8,\n> ```\n\n\
             > **New to making games?** a frame\n>\n> A game draws a frame many times a second.\n\n\
             > **New to Shuyi?** a screen\n>\n> A screen draws the game.\n\nThe end.\n"
        ),
        "{twin}"
    );
}

#[test]
fn the_full_file_leaves_out_the_programming_games_and_rust_passages() {
    let fixture = with_marks("marks-full");
    fixture.passes();
    let full = fixture.read("llms-full.txt");
    assert!(
        full.contains(
            "For everyone.\n\n> **New to Shuyi?** a screen\n>\n> A screen draws the game.\n\nThe end.\n"
        ),
        "{full}"
    );
    for gone in ["A file holds text.", "holds fields", "A game draws a frame"] {
        assert!(!full.contains(gone), "{gone}: {full}");
    }
}

/// The fixture with a glossary whose rows say in a `New to` column which
/// newcomer needs each word (ticket 2886): a section for newcomers only, a
/// section with a row for each, and a cell `extra` names.
fn with_new_to(name: &str, extra: &str) -> Fixture {
    let fixture = Fixture::new(name);
    put(
        &fixture.root,
        "site/content/learn/book/words.md",
        &format!(
            "+++\ntitle = \"Words\"\n+++\n\nEvery word.\n\n\
             ## Making games\n\n\
             | Word | New to | What it means |\n| ---- | ------ | ------------- |\n\
             | Frame | Making games | One trip round the loop |\n\
             | Gate | Programming | A check |\n\n\
             ## Shuyi\n\n\
             | Word | New to | What it means |\n| ---- | ------ | ------------- |\n\
             | Screen | Shuyi | One thing the game shows |\n\
             | Linker | Programming, Rust | Joins code |\n\
             | `a \\| b` | Rust, Shuyi | Either |\n\
             | Odd | {extra} | Kept |\n\n\
             The end.\n"
        ),
    );
    put(&fixture.public, "learn/book/words/index.html", "");
    fixture.add_part("words", &["book/words.md"]);
    fixture
}

#[test]
fn the_full_file_leaves_out_the_rows_new_to_programming_games_or_rust() {
    let fixture = with_new_to("new-to-full", "Shuyi");
    fixture.passes();
    let full = fixture.read("llms-full.txt");
    assert!(
        full.contains(
            "Every word.\n\n## Shuyi\n\n\
             | Word | New to | What it means |\n| ---- | ------ | ------------- |\n\
             | Screen | Shuyi | One thing the game shows |\n\
             | `a \\| b` | Rust, Shuyi | Either |\n\
             | Odd | Shuyi | Kept |\n\nThe end.\n"
        ),
        "{full}"
    );
    for gone in ["## Making games", "Frame", "Gate", "Linker"] {
        assert!(!full.contains(gone), "{gone}: {full}");
    }
}

#[test]
fn a_twin_keeps_every_row_new_to_anyone() {
    let fixture = with_new_to("new-to-twin", "Shuyi");
    fixture.passes();
    let twin = fixture.read("learn/book/words/index.md");
    for kept in [
        "## Making games",
        "| Frame |",
        "| Gate |",
        "| Linker |",
        "| Screen |",
    ] {
        assert!(twin.contains(kept), "{kept}: {twin}");
    }
}

#[test]
fn a_new_to_cell_naming_no_newcomer_fails() {
    let fixture = with_new_to("new-to-unknown", "Lua");
    let outcome = fixture.run();
    assert!(
        has(
            &outcome.errors,
            "learn/book/words.md: a `New to` cell says \"Lua\", which is none of Programming, Making games, Rust, Shuyi"
        ),
        "{:#?}",
        outcome.errors
    );
}

/// `text` through [`super::new_to::without_rows_for`] for the full file.
fn for_agents_rows(text: &str) -> (String, Vec<String>) {
    super::new_to::without_rows_for("w.md", text, &NOT_FOR_AGENTS)
}

#[test]
fn a_new_to_table_without_edge_pipes_is_filtered_as_a_table() {
    let (out, errors) =
        for_agents_rows("## A\n\nWord | New to\n--- | :---:\nx | Shuyi\ny | Rust\n\nAfter.\n");
    assert!(errors.is_empty(), "{errors:#?}");
    assert_eq!(
        out,
        "## A\n\nWord | New to\n--- | :---:\nx | Shuyi\n\nAfter.\n"
    );
}

#[test]
fn a_new_to_table_in_code_stays_as_it_is() {
    let fenced = "````md\n```\n| Word | New to |\n| --- | --- |\n| y | Lua |\n````\n";
    let indented = "Text.\n\n    | Word | New to |\n    | --- | --- |\n    | y | Rust |\n";
    for text in [fenced, indented] {
        let (out, errors) = for_agents_rows(text);
        assert!(errors.is_empty(), "{errors:#?}");
        assert_eq!(out, text);
    }
}

#[test]
fn a_new_to_table_written_with_no_rows_stays_with_its_heading() {
    let text = "## A\n\n| Word | New to |\n| --- | --- |\n\n## B\n\n| Word | New to |\n| --- | --- |\n| y | Rust |\n";
    let (out, _) = for_agents_rows(text);
    assert_eq!(out, "## A\n\n| Word | New to |\n| --- | --- |\n\n");
    let (twin, _) = super::new_to::without_rows_for("w.md", text, &[]);
    assert_eq!(twin, text);
}

#[test]
fn a_new_to_table_in_a_marked_passage_is_filtered_before_it_is_quoted() {
    let fixture = Fixture::new("new-to-marked");
    put(
        &fixture.root,
        "site/content/learn/book/words.md",
        "+++\ntitle = \"Words\"\n+++\n\nEvery word.\n\n{% newcomer(to=\"shuyi\", topic=\"words\") %}\n| Word | New to |\n| ---- | ------ |\n| Screen | Shuyi |\n| Linker | Rust |\n{% end %}\n\nThe end.\n",
    );
    put(&fixture.public, "learn/book/words/index.html", "");
    fixture.add_part("words", &["book/words.md"]);
    fixture.passes();
    let full = fixture.read("llms-full.txt");
    assert!(full.contains("> | Screen | Shuyi |"), "{full}");
    assert!(!full.contains("Linker"), "{full}");
    assert!(
        fixture
            .read("learn/book/words/index.md")
            .contains("> | Linker | Rust |")
    );
}

/// The fixture with a page holding a quick check for everyone and one for
/// a newcomer to Rust (ticket 2827).
fn with_checks(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    put(
        &fixture.root,
        "site/content/learn/book/checked.md",
        "+++\ntitle = \"Checked\"\n+++\n\nText.\n\n## Check yourself\n\n{% check() %}\nWhat does `apply` do with a refused command?\n\n- [ ] It panics. — Nothing stops ([refusals](#refusals)).\n- [x] It returns the refusal. — The state is untouched.\n{% end %}\n\n{% check(to=\"rust\") %}\nWhat does `?` do?\n\n- [x] It returns an `Err` early. — That is its job.\n- [ ] It ignores the error. — `let _ =` does that.\n{% end %}\n",
    );
    put(&fixture.public, "learn/book/checked/index.html", "");
    fixture.add_part("checked", &["book/checked.md"]);
    fixture
}

#[test]
fn a_check_is_its_question_and_answers_as_text_in_the_twin() {
    let fixture = with_checks("checks-twin");
    fixture.passes();
    let twin = fixture.read("learn/book/checked/index.md");
    assert!(
        twin.contains(
            "## Check yourself\n\n**Quick check.** What does `apply` do with a refused command?\n\n\
             - Wrong: It panics. — Nothing stops ([refusals](#refusals)).\n\
             - Right: It returns the refusal. — The state is untouched.\n\n\
             > **New to Rust?** a quick check\n>\n> **Quick check.** What does `?` do?\n>\n\
             > - Right: It returns an `Err` early. — That is its job.\n\
             > - Wrong: It ignores the error. — `let _ =` does that.\n"
        ),
        "{twin}"
    );
}

#[test]
fn the_full_file_leaves_out_a_check_for_a_newcomer_to_rust() {
    let fixture = with_checks("checks-full");
    fixture.passes();
    let full = fixture.read("llms-full.txt");
    assert!(full.contains("- Right: It returns the refusal."), "{full}");
    assert!(!full.contains("What does `?` do?"), "{full}");
}

#[test]
fn an_exercise_is_its_task_where_it_is_done_and_its_hint_in_the_twin() {
    let fixture = Fixture::new("exercise-twin");
    put(
        &fixture.root,
        "site/content/learn/book/exercised.md",
        "+++\ntitle = \"Exercised\"\n\n[extra]\nfiles = [\"levels/1.map\"]\n+++\n\nText.\n\n\
         {% exercise(check=\"second-box\", file=\"levels/1.map\") %}\nAdd a second box.\n\n\
         Hint: A box is a feature.\n{% end %}\n\n\
         {% exercise(check=\"red\", file=\"levels/1.map\", to=\"games\") %}\nMake it red.\n\n\
         Hint: Red is `#ff0000`.\n{% end %}\n",
    );
    put(&fixture.public, "learn/book/exercised/index.html", "");
    fixture.add_part("exercised", &["book/exercised.md"]);
    fixture.passes();
    let twin = fixture.read("learn/book/exercised/index.md");
    assert!(
        twin.contains(
            "Text.\n\n**Exercise.** Add a second box.\n\n\
             Do it in this step's playground, in `files/levels/1.map`: **Check my work** there runs \
             the game on your files, and says whether the exercise is done, and why.\n\n\
             Hint: A box is a feature.\n\n\
             > **New to making games?** an exercise\n>\n> **Exercise.** Make it red.\n"
        ),
        "{twin}"
    );
}

#[test]
fn a_page_marked_whole_has_its_label_under_its_source_line() {
    let fixture = Fixture::new("whole");
    put(
        &fixture.root,
        "site/content/learn/book/before.md",
        "+++\ntitle = \"Before\"\n\n[extra]\nnewcomer = \"programming\"\n+++\n\nWhat a program is.\n",
    );
    put(&fixture.public, "learn/book/before/index.html", "");
    fixture.passes();
    let twin = fixture.read("learn/book/before/index.md");
    assert!(
        twin.contains("\n\n> **New to programming?** This whole page.\n\nWhat a program is.\n"),
        "{twin}"
    );
}

#[test]
fn a_mark_that_doesn_t_close_fails_the_twin() {
    let fixture = Fixture::new("unclosed");
    put(
        &fixture.root,
        "site/content/learn/book/open.md",
        "+++\ntitle = \"Open\"\n+++\n\n{% newcomer(to=\"rust\", topic=\"x\") %}\nText.\n",
    );
    put(&fixture.public, "learn/book/open/index.html", "");
    let outcome = fixture.run();
    assert!(
        has(&outcome.errors, "open.md:5: a mark with no `{% end %}`"),
        "{:?}",
        outcome.errors
    );
}

// -- the docs search's chunker against the twins (ticket 3412) --

/// The `##` and `###` headings of `text` outside fenced code, and its
/// fenced blocks but `diff`'s (a try's edits, which the search leaves
/// out), each with its language line; a blockquote's lines read without
/// their `>`.
#[cfg(feature = "engine")]
fn headings_and_code(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut headings, mut blocks) = (Vec::new(), Vec::new());
    let mut open: Option<(String, Vec<String>)> = None;
    for line in text.lines() {
        let line = line
            .strip_prefix("> ")
            .or_else(|| line.strip_prefix('>'))
            .unwrap_or(line);
        let fence = line.trim_start().starts_with("```");
        match open.take() {
            Some((language, lines)) if fence => {
                if language != "diff" {
                    blocks.push(lines.join("\n"));
                }
            }
            Some((language, mut lines)) => {
                lines.push(line.to_owned());
                open = Some((language, lines));
            }
            None if fence => {
                let language = line.trim_start().trim_start_matches('`').trim().to_owned();
                open = Some((language, Vec::new()));
            }
            None => {
                if let Some(heading) = line
                    .strip_prefix("### ")
                    .or_else(|| line.strip_prefix("## "))
                {
                    headings.push(heading.trim().to_owned());
                }
            }
        }
    }
    (headings, blocks)
}

// The docs search is `shuyi-cli`'s: the full build's alone (ticket 3963).
#[cfg(feature = "engine")]
#[test]
fn the_docs_search_reads_each_learn_page_as_its_twin_does() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (pages, errors) = read_pages(&root);
    assert!(errors.is_empty(), "{errors:?}");
    // The pages the site's build generates, which the search leaves out
    // (`crates/cli/build.rs`), are there only once the site was built.
    let generated = ["learn/book/guides/", "learn/errors/"];
    let pages: Vec<Page> = pages
        .into_iter()
        .filter(|page| !generated.iter().any(|g| page.source.starts_with(g)))
        .collect();
    let twins: BTreeMap<String, String> = pages
        .iter()
        .map(|page| (page.source.clone(), page.url.clone()))
        .collect();
    // At the site's own address, which the docs search's install lines
    // name (`shuyi_cli`'s `ENGINE_SITE`).
    let site = Site {
        base: crate::install_lines::SITE,
        twins: &twins,
    };
    let searched: BTreeMap<String, shuyi_cli::contract::docs::corpus::Page> =
        shuyi_cli::contract::docs::corpus::learn_pages()
            .into_iter()
            .map(|page| (format!("{LEARN}{}", page.path), page))
            .collect();
    assert_eq!(
        searched.keys().collect::<Vec<_>>(),
        twins.keys().collect::<Vec<_>>(),
        "the docs search embeds other Learn pages than the twins read"
    );
    let mut blocks = 0;
    for page in &pages {
        let (twin, _) = twin(page, &site, &root.join(SNIPPETS), &[]);
        let (twin_headings, code) = headings_and_code(&twin);
        let found = &searched[&page.source];
        let headings: Vec<String> = shuyi_cli::contract::docs::corpus::headings(&found.text)
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert_eq!(
            headings, twin_headings,
            "{}: the docs search cuts it at other headings than its twin has",
            page.source
        );
        for block in code {
            blocks += 1;
            assert!(
                found.text.contains(&block),
                "{}: the docs search's text lacks code its twin shows:\n{block}",
                page.source
            );
        }
    }
    // The book shows its code in some 200 snippets.
    assert!(blocks > 200, "{blocks} blocks");
}

/// `gh` as `site/fetch-released-docs.sh` calls it: `api` answers from
/// `$STUB_DIR/releases.json` through the caller's `--jq`, `release download`
/// writes a file saying which release it is of, and `attestation verify`
/// refuses the ones of v6 made by hand.
#[cfg(unix)]
const STUB_GH: &str = r#"#!/usr/bin/env bash
set -euo pipefail
case "$1" in
  api) jq -r "${@: -1}" "$STUB_DIR/releases.json" ;;
  release)
    [ "$2" = download ] || exit 2
    tag="$3"
    while [ "$1" != --dir ]; do shift; done
    echo "the docs of $tag" >"$2/llms-full.txt"
    ;;
  attestation)
    [ "$2" = verify ] && [ -f "$3" ] || exit 2
    [[ "$*" == *"--signer-workflow owner/engine/.github/workflows/release.yml"* ]] || exit 2
    [[ "$*" == *"--source-ref refs/tags/v"* && "$*" != *"refs/tags/v6."* ]]
    ;;
  *) exit 2 ;;
esac
"#;

/// Runs `site/fetch-released-docs.sh` over `releases`: its exit code, what
/// it printed, and the folder it wrote in.
#[cfg(unix)]
fn fetch_released(name: &str, releases: &str) -> (bool, String, PathBuf) {
    let dir = std::env::temp_dir().join(format!("shuyi-released-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let public = dir.join("public");
    put(&dir, "releases.json", releases);
    fs::create_dir_all(&public).unwrap();
    fs::create_dir_all(dir.join("bin")).unwrap();
    // Written by a child process, so no fork of this one holds it open when
    // bash runs it (ticket 3931).
    crate::test_exe::write_executable(&dir.join("bin/gh"), STUB_GH.as_bytes(), 0o700);
    let path = std::env::var("PATH").unwrap_or_default();
    let out = std::process::Command::new("bash")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/fetch-released-docs.sh"))
        .arg(&public)
        .env("PATH", format!("{}:{path}", dir.join("bin").display()))
        .env("STUB_DIR", &dir)
        .env("GITHUB_REPOSITORY", "owner/engine")
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), said, public)
}

/// The newest release of each minor version that has the file gives it; one
/// without it is skipped with a notice (ticket 4250).
///
/// Only the stub needs `jq`, which CI's images have; a machine without it
/// skips the test and says so.
#[cfg(unix)]
#[test]
fn released_docs_are_each_minors_newest_and_a_release_without_them_is_skipped() {
    let jq = std::process::Command::new("jq").arg("--version").output();
    if !jq.is_ok_and(|out| out.status.success()) {
        assert!(
            std::env::var_os("CI").is_none(),
            "the released docs' test needs jq on PATH"
        );
        eprintln!("skipped: the released docs' test needs jq on PATH");
        return;
    }
    let release = |tag: &str, draft: bool, file: &str| {
        serde_json::json!({
            "tag_name": tag, "draft": draft, "prerelease": false, "assets": [{"name": file}],
        })
    };
    let releases = serde_json::json!([
        release("v0.1.2", false, "SHA256SUMS"),
        release("v0.1.9", true, "llms-full.txt"),
        release("v0.1.0", false, "llms-full.txt"),
        release("v0.1.1", false, "llms-full.txt"),
        release("v0.10.0", false, "llms-full.txt"),
        release("v0.2.0", false, "SHA256SUMS"),
        release("trails-server-v3", false, "llms-full.txt"),
        release("v0.3.0-pre.0123abcd", false, "llms-full.txt"),
    ]);
    let (ok, said, public) = fetch_released("minors", &releases.to_string());
    assert!(ok, "{said}");
    assert_eq!(released(&public), ["0.10", "0.1"], "{said}");
    let docs = fs::read_to_string(public.join("v0.1/llms-full.txt")).unwrap();
    assert_eq!(docs, "the docs of v0.1.1\n", "{said}");
    for skipped in ["v0.1.2", "v0.2.0"] {
        let notice = format!("::notice::the release {skipped} has no llms-full.txt: skipped");
        assert!(said.contains(&notice), "{said}");
    }

    let (ok, said, public) = fetch_released("none", "[]");
    assert!(ok, "{said}");
    assert_eq!(released(&public), Vec::<String>::new());

    // A file release.yml didn't attest for the tag is never served.
    let by_hand = serde_json::json!([release("v6.0.0", false, "llms-full.txt")]);
    let (ok, said, _) = fetch_released("by-hand", &by_hand.to_string());
    assert!(!ok, "{said}");
    assert!(said.contains("isn't the one release.yml built"), "{said}");

    // An answer that can't be read fails, and never writes an empty list.
    let (ok, said, _) = fetch_released("broken", "{");
    assert!(!ok, "{said}");
}
