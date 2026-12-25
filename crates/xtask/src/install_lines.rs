//! `cargo xtask check-install`: every page that says how to install
//! `shuyi` says it with the same lines (ticket 3562). The install script's
//! one-liner for Linux and macOS, PowerShell's for Windows, then `shuyi
//! setup --yes`, as [`LINES`] holds them, in each of [`DOCS`]. A page of the
//! site names no host (`site/check-build.sh`), so it gives the one-liners
//! through the `install_line` shortcode ([`SITE_LINES`]), whose template
//! must build the same lines from the base URL, and which `cargo xtask
//! llms` expands with [`sh_at`] and [`ps_at`]. A line that runs one of the
//! scripts some other way (another address, another shell) is an error
//! too, so the pages can't drift apart one at a time.
//!
//! It also holds `.github/workflows/binaries.yml`, which makes the archives
//! the scripts download, to the rules of a release workflow: no permission
//! at the top, `contents: write` on its upload job alone, called by
//! `release.yml` or started by hand, and never on a push: a tag would build
//! the archives twice.
//!
//! `cargo xtask check-install --release` ([`release`]) is what a tag asks
//! beside that (ticket 4724): crates.io's pages, the Learn pages and skills
//! inside `shuyi`, and `llms-full.txt` are fixed at the tag, so none may say
//! that the engine isn't released, or install `shuyi-cli` from the
//! repository outside the quick start's section on it.

use std::fs;
use std::path::Path;

/// The site's address, where `site/static/` is served, with its `/`.
pub const SITE: &str = "https://shuyi.dev/";

/// The one-liner for Linux and macOS.
pub const SH: &str = "curl -fsSL https://shuyi.dev/install.sh | sh";

/// The one-liner for Windows' PowerShell.
pub const PS: &str = "irm https://shuyi.dev/install.ps1 | iex";

/// What installs the rest, once `shuyi` is there.
pub const NEXT: &str = "shuyi setup --yes";

/// The install lines, in order.
pub const LINES: [&str; 3] = [SH, PS, NEXT];

/// The one-liner for Linux and macOS on the site at `base` (with its `/`).
pub fn sh_at(base: &str) -> String {
    SH.replace(SITE, base)
}

/// PowerShell's one-liner on the site at `base` (with its `/`).
pub fn ps_at(base: &str) -> String {
    PS.replace(SITE, base)
}

/// The shortcode that gives the one-liners on the site's pages.
pub const SHORTCODE: &str = "site/templates/shortcodes/install_line.md";

/// The install lines as a page of the site gives them.
pub const SITE_LINES: [&str; 3] = [
    "{{ install_line(shell=\"sh\") }}",
    "{{ install_line(shell=\"powershell\") }}",
    NEXT,
];

/// The pages that give the install lines, from the root, and whether each
/// is the site's (and so gives [`SITE_LINES`]).
pub const DOCS: [(&str, bool); 5] = [
    ("site/content/learn/book/quick-start.md", true),
    ("site/content/learn/book/before-you-start.md", true),
    ("site/llms-header.md", true),
    ("README.md", false),
    ("skills/shuyi-new-game/SKILL.md", false),
];

/// The workflow that makes the archives.
pub const WORKFLOW: &str = ".github/workflows/binaries.yml";

/// Checks the files under `root`: one error per missing or different line.
pub fn run(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let read = |file: &str, errors: &mut Vec<String>| match fs::read_to_string(root.join(file)) {
        Ok(text) => Some(text),
        Err(e) => {
            errors.push(format!("{file}: {e}"));
            None
        }
    };
    for (file, site) in DOCS {
        if let Some(text) = read(file, &mut errors) {
            let lines = if site { SITE_LINES } else { LINES };
            errors.extend(check(file, &text, &lines));
        }
    }
    if let Some(text) = read(SHORTCODE, &mut errors) {
        errors.extend(shortcode(&text));
    }
    if let Some(text) = read(WORKFLOW, &mut errors) {
        errors.extend(workflow(&text));
    }
    errors
}

/// The errors of the `install_line` shortcode's template, `text`: it must
/// build each one-liner from the base URL (Zola's `get_url`).
pub fn shortcode(text: &str) -> Vec<String> {
    let lines = [
        sh_at("{{ get_url(path=\"install.sh\") }}").replace("}}install.sh", "}}"),
        ps_at("{{ get_url(path=\"install.ps1\") }}").replace("}}install.ps1", "}}"),
    ];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    check(SHORTCODE, text, &lines)
}

/// What a tag freezes or sends readers to, from the root: files, and
/// folders (ending in `/`) whose every tracked file is read. The install
/// scripts are left out: they keep a `--git` line for when GitHub names no
/// latest release.
pub const RELEASED: [&str; 9] = [
    "README.md",
    "SECURITY.md",
    "site/content/learn/",
    "site/content/_index.md",
    "site/llms-header.md",
    "site/templates/",
    "site/tutorial/",
    "skills/",
    "templates/",
];

/// What none of [`RELEASED`] says at a tag, in lower case: that the engine
/// isn't released yet.
pub const UNRELEASED: [&str; 4] = [
    "not yet released",
    "isn't on crates.io",
    "hold the names",
    "first release",
];

/// Where a "first release" is a game's own: the file, and the words around
/// it, as [`prose`] gives them.
pub const GAMES_OWN: [(&str, &str); 2] = [
    (
        "site/content/learn/book/targets-and-export.md",
        "before the first release, since the save folder follows it",
    ),
    ("skills/shuyi-ship/SKILL.md", "-m \"the first release\""),
];

/// The one section that may install `shuyi-cli` with `--git`, which the
/// `release-smoke-test` skill names: its file and its heading.
pub const FROM_SOURCE: (&str, &str) = (
    "site/content/learn/book/quick-start.md",
    "### Build the tools from source",
);

/// Checks [`RELEASED`] under `root` as a tag needs it: one error per phrase
/// of [`UNRELEASED`] and per `--git` install, with its line.
pub fn release(root: &Path) -> Vec<String> {
    let tracked = match crate::adrs::tracked(root) {
        Ok(tracked) => tracked,
        Err(e) => return vec![e],
    };
    let mut errors = Vec::new();
    for part in RELEASED {
        let files: Vec<&String> = tracked
            .iter()
            .filter(|file| {
                if part.ends_with('/') {
                    file.starts_with(part)
                } else {
                    *file == part
                }
            })
            .collect();
        if files.is_empty() {
            errors.push(format!(
                "{part}: no tracked file (RELEASED, crates/xtask/src/install_lines.rs)"
            ));
        }
        for file in files {
            match fs::read(root.join(file)) {
                // A picture or a font says nothing.
                Ok(bytes) => {
                    if let Ok(text) = String::from_utf8(bytes) {
                        errors.extend(released(file, &text));
                    }
                }
                Err(e) => errors.push(format!("{file}: {e}")),
            }
        }
    }
    errors
}

/// `text` as one line of lower-case prose, so that a phrase broken over two
/// lines is found: comment and quote marks and emphasis off, each run of
/// spaces one space. With it, each source line's start in the prose.
fn prose(text: &str) -> (String, Vec<usize>) {
    let mut prose = String::new();
    let mut starts = Vec::new();
    for line in text.lines() {
        starts.push(prose.len());
        let line = line
            .trim_start()
            .trim_start_matches(['#', '>', '/', '!', ' '])
            .replace(['*', '_', '`'], "")
            .replace('\u{2019}', "'")
            .to_lowercase();
        for word in line.split_whitespace() {
            prose.push_str(word);
            prose.push(' ');
        }
    }
    (prose, starts)
}

/// The errors of the file `file`, whose text is `text`, at a tag.
pub fn released(file: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let (prose, starts) = prose(text);
    for phrase in UNRELEASED {
        for (at, _) in prose.match_indices(phrase) {
            let own = GAMES_OWN.iter().any(|(own_file, words)| {
                *own_file == file
                    && prose
                        .match_indices(words)
                        .any(|(start, _)| (start..start + words.len()).contains(&at))
            });
            if !own {
                errors.push(format!(
                    "{file}:{}: says \"{phrase}\", which a release fixes in place: write what \
                     holds before and after the tag",
                    starts.partition_point(|start| *start <= at)
                ));
            }
        }
    }
    for number in git_installs(file, text) {
        errors.push(format!(
            "{file}:{number}: installs shuyi-cli with `--git`: a released page gives `cargo \
             install --locked shuyi-cli`, and the repository's line stands only under `{}` of {}",
            FROM_SOURCE.1, FROM_SOURCE.0
        ));
    }
    errors
}

/// The lines of `text` where a command starts that installs `shuyi-cli` with
/// `--git`, a command broken by `\` read whole, but for those in the section
/// [`FROM_SOURCE`].
fn git_installs(file: &str, text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let (mut fenced, mut kept) = (false, false);
    let mut command = String::new();
    let mut start = 0;
    for (number, line) in (1..).zip(text.lines()) {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.starts_with('#') {
            kept = file == FROM_SOURCE.0 && line.trim_end() == FROM_SOURCE.1;
        }
        if command.is_empty() {
            start = number;
        }
        if let Some(part) = line.trim_end().strip_suffix('\\') {
            command.push_str(part);
            command.push(' ');
            continue;
        }
        command.push_str(line);
        if !kept
            && ["install", "--git", "shuyi-cli"]
                .iter()
                .all(|w| command.contains(w))
        {
            found.push(start);
        }
        command.clear();
    }
    found
}

/// A line of `text` with its leading spaces, comment marks (`#`) and
/// prompts (`$`, `>`, `PS>`) taken off.
fn bare(line: &str) -> &str {
    line.trim_start()
        .trim_start_matches(['#', '>', '$', ' '])
        .trim_start_matches("PS> ")
        .trim_end()
}

/// The errors of the file `file`, whose text is `text`, that must give
/// each of `lines`: one per line it lacks, and one per line that runs an
/// install script any other way than they do.
pub fn check(file: &str, text: &str, lines: &[&str]) -> Vec<String> {
    let mut errors = Vec::new();
    for want in lines {
        if !text.lines().any(|line| bare(line) == *want) {
            errors.push(format!(
                "{file}: no line `{want}` (crates/xtask/src/install_lines.rs)"
            ));
        }
    }
    let scripts = [
        (format!("{SITE}install.sh"), SH),
        (format!("{SITE}install.ps1"), PS),
    ];
    for (number, line) in text.lines().enumerate() {
        let line = bare(line);
        let runs = |name: &str| {
            line.contains(&format!("/{name} |")) || line.contains(&format!("/{name}|"))
        };
        for (name, want) in [("install.sh", SH), ("install.ps1", PS)] {
            if runs(name) && !line.starts_with(want) {
                errors.push(format!(
                    "{file}:{}: `{line}` runs the install script otherwise than `{want}`",
                    number + 1
                ));
            }
        }
        // A link to a script at another address than the site's.
        for (address, want) in &scripts {
            let name = address.rsplit('/').next().unwrap_or_default();
            if line.contains(&format!("/{name}"))
                && line.contains("://")
                && !line.contains(address.as_str())
                && (line.starts_with("curl") || line.starts_with("irm") || line.starts_with("iwr"))
            {
                errors.push(format!(
                    "{file}:{}: `{line}` downloads {name} from elsewhere than `{want}`",
                    number + 1
                ));
            }
        }
    }
    errors
}

/// The errors of the binaries workflow's text: its triggers, and its
/// permissions (none at the top, `contents: write` on one job).
pub fn workflow(text: &str) -> Vec<String> {
    let yaml: serde_norway::Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{WORKFLOW}: {e}")],
    };
    let mut errors = Vec::new();
    let on = yaml.get("on");
    for trigger in ["workflow_call", "workflow_dispatch"] {
        if on.and_then(|on| on.get(trigger)).is_none() {
            errors.push(format!("{WORKFLOW}: no `{trigger}` trigger"));
        }
    }
    if on.and_then(|on| on.get("push")).is_some() {
        errors.push(format!(
            "{WORKFLOW}: a `push` trigger: release.yml calls it on a tag, which would build \
             the archives twice"
        ));
    }
    let top = yaml.get("permissions");
    if !top
        .and_then(serde_norway::Value::as_mapping)
        .is_some_and(serde_norway::Mapping::is_empty)
    {
        errors.push(format!("{WORKFLOW}: the top's permissions are not `{{}}`"));
    }
    let jobs = yaml
        .get("jobs")
        .and_then(serde_norway::Value::as_mapping)
        .map_or_default(|jobs| jobs.iter().collect::<Vec<_>>());
    let writers: Vec<&str> = jobs
        .iter()
        .filter(|(_, job)| {
            job.get("permissions")
                .and_then(|p| p.get("contents"))
                .and_then(serde_norway::Value::as_str)
                == Some("write")
        })
        .filter_map(|(name, _)| name.as_str())
        .collect();
    if writers != ["release"] {
        errors.push(format!(
            "{WORKFLOW}: `contents: write` is on the jobs {writers:?}, not on `release` alone"
        ));
    }
    for (name, job) in &jobs {
        let name = name.as_str().unwrap_or_default();
        if job.get("permissions").is_none() {
            errors.push(format!("{WORKFLOW}: the job `{name}` names no permissions"));
        }
        errors.extend(checkouts(name, job));
    }
    errors
}

/// The `ref` every checkout takes: the caller's tag as a tag, since a
/// branch of the same name is taken first otherwise, else the run's own.
/// Never a job's output: one choosing the code a job runs is what `CodeQL`'s
/// cache poisoning query refuses.
pub const CHECKOUT_REF: &str = "${{ inputs.tag && format('refs/tags/{0}', inputs.tag) || '' }}";

/// What a job after `plan` compares its checkout's commit with, so that
/// every job builds and tests the one commit (a tag moved since fails).
pub const PLANNED: &str = "${{ needs.plan.outputs.sha }}";

/// The errors of the job `name`'s checkouts: each at [`CHECKOUT_REF`],
/// and in a job other than `plan`, a step that holds it to [`PLANNED`].
fn checkouts(name: &str, job: &serde_norway::Value) -> Vec<String> {
    let steps: Vec<&serde_norway::Value> = job
        .get("steps")
        .and_then(serde_norway::Value::as_sequence)
        .into_iter()
        .flatten()
        .collect();
    let checkouts: Vec<&&serde_norway::Value> = steps
        .iter()
        .filter(|step| {
            step.get("uses")
                .and_then(serde_norway::Value::as_str)
                .is_some_and(|uses| uses.starts_with("actions/checkout@"))
        })
        .collect();
    let mut errors: Vec<String> = checkouts
        .iter()
        .filter_map(|step| {
            let found = step
                .get("with")
                .and_then(|with| with.get("ref"))
                .and_then(serde_norway::Value::as_str);
            (found != Some(CHECKOUT_REF)).then(|| {
                format!(
                    "{WORKFLOW}: the job `{name}` checks out `{}`, not `{CHECKOUT_REF}`",
                    found.unwrap_or("its default ref")
                )
            })
        })
        .collect();
    let held = steps.iter().any(|step| {
        step.get("env")
            .and_then(serde_norway::Value::as_mapping)
            .is_some_and(|env| env.values().any(|v| v.as_str() == Some(PLANNED)))
    });
    if name != "plan" && !checkouts.is_empty() && !held {
        errors.push(format!(
            "{WORKFLOW}: the job `{name}` checks out without comparing its commit with `{PLANNED}`"
        ));
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page that gives the lines as the docs do.
    fn page() -> String {
        format!(
            "# Install\n\n```bash\n{SH}\n```\n\n```powershell\n{PS}\n```\n\nThen:\n\n```bash\n{NEXT}\n```\n"
        )
    }

    #[test]
    fn the_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }

    #[test]
    fn the_repository_could_be_tagged() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(release(&root), Vec::<String>::new());
    }

    #[test]
    fn a_tag_refuses_each_phrase_of_an_unreleased_engine() {
        for (text, phrase) in [
            ("# A\n\nEarly, and Not yet released.\n", "not yet released"),
            (
                "a\n\nThe engine isn't on crates.io yet.\n",
                "isn't on crates.io",
            ),
            (
                "a\n\nThe engine isn\u{2019}t on `crates.io` yet.\n",
                "isn't on crates.io",
            ),
            ("a\n\nThe crates hold the names.\n", "hold the names"),
            ("a\n\nUntil the engine's first release.\n", "first release"),
        ] {
            let errors = released("README.md", text);
            assert_eq!(errors.len(), 1, "{text}: {errors:?}");
            assert!(
                errors[0].starts_with(&format!("README.md:3: says \"{phrase}\"")),
                "{errors:?}"
            );
        }
    }

    #[test]
    fn a_phrase_broken_over_two_lines_is_found_where_it_starts() {
        for text in [
            "a\n**early and not yet\nreleased**: b\n",
            "a\n> The crates hold\n> the names.\n",
            "a\n# Until its first\n# release on crates.io\n",
        ] {
            let errors = released("templates/a", text);
            assert_eq!(errors.len(), 1, "{text}: {errors:?}");
            assert!(errors[0].starts_with("templates/a:2: "), "{errors:?}");
        }
    }

    #[test]
    fn a_games_own_first_release_stays_where_it_is_listed() {
        let tag = "git tag -a v0.1.0 -m \"The first release\"\n";
        assert_eq!(
            released("skills/shuyi-ship/SKILL.md", tag),
            Vec::<String>::new()
        );
        assert_eq!(released("skills/shuyi-net/SKILL.md", tag).len(), 1);
        // The listed words alone, not the whole file.
        let more = format!("{tag}Until the engine's first release, wait.\n");
        assert_eq!(released("skills/shuyi-ship/SKILL.md", &more).len(), 1);
    }

    #[test]
    fn a_tag_refuses_an_install_from_the_repository_outside_its_section() {
        let line =
            "cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine shuyi-cli";
        let page = |heading: &str| format!("{heading}\n\n```bash\n# a comment\n{line}\n```\n");
        let kept = page(FROM_SOURCE.1);
        assert_eq!(released(FROM_SOURCE.0, &kept), Vec::<String>::new());
        assert_eq!(released("README.md", &kept).len(), 1);
        let errors = released(FROM_SOURCE.0, &page("## Install the tools"));
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("quick-start.md:5: installs"),
            "{errors:?}"
        );
        // After the section's end, and broken over two lines.
        let after = format!(
            "{kept}\n## Next\n\n{}\n",
            line.replace("--git", "\\\n  --git")
        );
        let errors = released(FROM_SOURCE.0, &after);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("quick-start.md:10: installs"),
            "{errors:?}"
        );
        // What a released page gives, and another crate's repository.
        let good = "cargo install --locked shuyi-cli\ncargo install --git https://x.org/y other\n";
        assert_eq!(released("README.md", good), Vec::<String>::new());
    }

    #[test]
    fn the_release_workflow_runs_the_check() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
        let yaml: serde_norway::Value = serde_norway::from_str(&text).unwrap();
        let steps = yaml["jobs"]["plan"]["steps"].as_sequence().unwrap();
        assert!(
            steps
                .iter()
                .filter_map(|step| step.get("run").and_then(serde_norway::Value::as_str))
                .any(|run| run.contains("cargo xtask check-install --release")),
            "the `plan` job doesn't run it"
        );
    }

    #[test]
    fn a_page_with_the_lines_passes() {
        assert_eq!(check("a.md", &page(), &LINES), Vec::<String>::new());
        // As a comment, or with the version's arguments after it.
        let script = format!("#   {SH}\n#   {SH} -s -- --version 0.1.0\n");
        assert_eq!(check("install.sh", &script, &[SH]), Vec::<String>::new());
    }

    #[test]
    fn the_lines_follow_the_base_url() {
        // The address `shuyi new` and the docs search name too, which the
        // full build alone has (ticket 3963).
        #[cfg(feature = "engine")]
        assert_eq!(SITE, format!("{}/", shuyi_cli::contract::new::ENGINE_SITE));
        assert_eq!(sh_at(SITE), SH);
        assert_eq!(
            sh_at("https://example.org/"),
            "curl -fsSL https://example.org/install.sh | sh"
        );
        assert_eq!(
            ps_at("https://example.org/"),
            "irm https://example.org/install.ps1 | iex"
        );
    }

    #[test]
    fn the_shortcode_must_build_the_lines_from_the_base_url() {
        let good = "```bash\ncurl -fsSL {{ get_url(path=\"install.sh\") }} | sh\n```\n\
                    ```powershell\nirm {{ get_url(path=\"install.ps1\") }} | iex\n```\n";
        assert_eq!(shortcode(good), Vec::<String>::new());
        let errors = shortcode(&good.replace("| sh", "| bash"));
        assert_eq!(
            errors,
            [format!(
                "{SHORTCODE}: no line `curl -fsSL {{{{ get_url(path=\"install.sh\") }}}} | sh` \
                 (crates/xtask/src/install_lines.rs)"
            )]
        );
    }

    #[test]
    fn a_page_without_a_line_fails() {
        let text = page().replace(NEXT, "shuyi doctor");
        assert_eq!(
            check("a.md", &text, &LINES),
            ["a.md: no line `shuyi setup --yes` (crates/xtask/src/install_lines.rs)"]
        );
    }

    #[test]
    fn a_page_whose_line_differs_fails() {
        let text = page().replace("| sh", "| bash");
        let errors = check("a.md", &text, &LINES);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(
            errors[0].starts_with("a.md: no line `curl -fsSL"),
            "{errors:?}"
        );
        assert!(errors[1].contains("a.md:4: `curl -fsSL https://shuyi.dev/install.sh | bash` runs the install script otherwise"), "{errors:?}");
        let elsewhere = format!(
            "{}\ncurl -fsSL https://example.com/install.sh -o i.sh\n",
            page()
        );
        let errors = check("a.md", &elsewhere, &LINES);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("downloads install.sh from elsewhere"),
            "{errors:?}"
        );
        let ps = page().replace("| iex", "| Invoke-Expression");
        assert_eq!(check("a.md", &ps, &LINES).len(), 2);
    }

    #[test]
    fn the_workflows_rules() {
        let good = "on:\n  workflow_call:\n  workflow_dispatch:\n\
                    permissions: {}\njobs:\n  build:\n    permissions:\n      contents: read\n\
                    \x20 release:\n    permissions:\n      contents: write\n";
        assert_eq!(workflow(good), Vec::<String>::new());
        let wide = good.replace("permissions: {}", "permissions:\n  contents: write");
        assert_eq!(
            workflow(&wide),
            [format!("{WORKFLOW}: the top's permissions are not `{{}}`")]
        );
        let two = good.replace("contents: read", "contents: write");
        assert_eq!(workflow(&two).len(), 1, "{:?}", workflow(&two));
        let pushed = good.replace("on:\n", "on:\n  push:\n    tags: [\"v*\"]\n");
        let errors = workflow(&pushed);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("a `push` trigger"), "{errors:?}");
        let uncalled = good.replace("  workflow_call:\n", "");
        assert_eq!(
            workflow(&uncalled),
            [format!("{WORKFLOW}: no `workflow_call` trigger")]
        );
    }

    #[test]
    fn every_job_checks_out_the_tag_and_holds_it_to_plans_commit() {
        let job = |name: &str, reference: &str, held: bool| {
            let hold = if held {
                format!("      - run: test\n        env:\n          PLANNED: \"{PLANNED}\"\n")
            } else {
                String::new()
            };
            format!(
                "  {name}:\n    permissions:\n      contents: read\n    steps:\n      \
                 - uses: actions/checkout@abc\n        with:\n          ref: \"{reference}\"\n{hold}"
            )
        };
        let with = |plan: &str, build: &str| {
            format!(
                "on:\n  workflow_call:\n  workflow_dispatch:\n\
                 permissions: {{}}\njobs:\n{plan}{build}\
                 \x20 release:\n    permissions:\n      contents: write\n"
            )
        };
        let good = with(
            &job("plan", CHECKOUT_REF, false),
            &job("build", CHECKOUT_REF, true),
        );
        assert_eq!(workflow(&good), Vec::<String>::new());
        // The bare tag: a branch of the same name would be checked out.
        let bare = with(
            &job("plan", "${{ inputs.tag }}", false),
            &job("build", CHECKOUT_REF, true),
        );
        assert_eq!(
            workflow(&bare),
            [format!(
                "{WORKFLOW}: the job `plan` checks out `${{{{ inputs.tag }}}}`, not `{CHECKOUT_REF}`"
            )]
        );
        // A job's output choosing the code: refused.
        let output = with(
            &job("plan", CHECKOUT_REF, false),
            &job("build", PLANNED, true),
        );
        assert_eq!(workflow(&output).len(), 1, "{:?}", workflow(&output));
        // A later job that never compares its commit with plan's.
        let loose = with(
            &job("plan", CHECKOUT_REF, false),
            &job("build", CHECKOUT_REF, false),
        );
        assert_eq!(
            workflow(&loose),
            [format!(
                "{WORKFLOW}: the job `build` checks out without comparing its commit with `{PLANNED}`"
            )]
        );
    }
}
