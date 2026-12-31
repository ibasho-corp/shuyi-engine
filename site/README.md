# The website

Shuyi Engine's website: a [Zola](https://www.getzola.org/) project, built
by Zola **0.21.0** and published on GitHub Pages by
[`pages.yml`](../.github/workflows/pages.yml)
([ADR-0048](../docs/adr/0048-the-website-zola-0-21-pinned-in-site-sections-of-our-own-templates-and-the-base-url-passed-by-the-build.md)).
Nothing in the engine's build needs Zola.

## Preview it

Install Zola 0.21.0, the version the site is built with. Later releases
are under the EUPL-1.2, which this repository doesn't use (ADR-0048).

```bash
winget install -e --id getzola.zola --version 0.21.0
```

On Linux or macOS, take `zola-v0.21.0-*` from
[its release](https://github.com/getzola/zola/releases/tag/v0.21.0); on
Linux on x86_64, [`scripts/setup-zola.sh`](../scripts/setup-zola.sh) does,
and checks its SHA-256: the one place the version is written, which CI's
action (`.github/actions/setup-zola/`) and the book's dev container run.
Then, in this folder, write the problem codes' pages and the feature
cards' statuses, and serve the site:

```bash
bash errors.sh
cargo xtask site-data --site .
bash copy-shots.sh
zola serve --drafts
```

and open <http://127.0.0.1:1111>. `copy-shots.sh` copies the examples'
shots the book's chapters show ([The rules](#the-rules)): without them,
the build fails on the first. `--drafts` shows the posts marked
`draft = true`. An example's page shows how to build it: the Pages build
copies each example's web build there.

The [playgrounds](#the-playground) need two more things. `bash copy-playground.sh`
copies the files their editors hold; without them, Problems says they didn't
load. And under `zola serve` Hello, Grid's frame shows its page, which says how to
build the game, and a step's frame finds no `play/`: to play them there, build the
site, copy the games' web builds where the Pages build puts them, and serve the
folder:

```bash
bash copy-playground.sh
(cd ../examples/hello-grid && cargo shuyi web --release)
(cd tutorial/02-board && cargo shuyi web --release)
zola build --output-dir public --force
cp -r ../examples/hello-grid/dist/web/. public/examples/hello-grid/
mkdir -p public/learn/book/box-pusher/02-board/play
cp -r tutorial/02-board/dist/web/. public/learn/book/box-pusher/02-board/play/
python -m http.server --directory public 1111
```

## What is where

| Path | What |
| ---- | ---- |
| `config.toml` | The site's settings. `base_url` is for `zola serve`; the build passes `--base-url`. `build_search_index` has Zola write the search's index ([The search](#the-search)) |
| `content/` | The pages: `_index.md` (the home page's text), `learn/`, `community.md`, `sponsor.md`, `news/` (one Markdown file a post) and `examples/` (one page an example, named as its folder in `examples/`) |
| `content/changelog.md`, `content/news/generated/` | **Never committed**: `cargo xtask changelog --site site/content` writes the Changelog page and a News post for each release (`release-vX-Y-Z.md`), and one for each month before the first tag (`changes-YYYY-MM.md`), with the `_index.md` that puts them on News and in its feed, and `pages.yml` runs it before `zola build`. `site/check-build.sh posts` fails a build whose News or feed lacks one. It needs the tags and the whole history (`git clone` in full, not shallow) |
| `content/news/` | News's posts (ticket 2805, [Posts](#posts)): one `YYYY-MM-DD-slug.md` a post, or a folder `YYYY-MM-DD-slug/` with `index.md` and its pictures; `_template.md`, the file a post is copied from, which `config.toml`'s `ignored_content` keeps from being a page; and `2026-11-27-an-example-post/`, the draft that shows every field |
| `content/community/how-to-post.md` | How to post, for Nick: in the browser, or with the agent |
| `data/authors.toml` | The posts' authors, by the key a post names in `extra.author` |
| `content/news/intro/` | An optional introduction for a release post, `vX.Y.Z.md`, which goes above the generated notes and opens the GitHub Release's text. Start it with `+++` / `draft = true` / `+++`, so Zola leaves the file out of the site and the tool drops the front matter. It also opens the GitHub Release's text, where the tool writes its `@/` links as whole addresses |
| `content/learn/` | Learn: `_index.md`, the one way in; `book/`, the book ([The book's order](#the-book-s-order)); `errors/`, which `errors.sh` writes; `how-to/`, a page for each skill of the pack, which `cargo xtask site-data` writes from `skills/` ([The how-to pages](#the-how-to-pages)); and `playground.md`, the playground ([The playground](#the-playground)) |
| `content/learn/book/` | The book ([ADR-0090](../docs/adr/0090-one-book-the-project-folded-into-the-chapters-a-newcomer-mark-around-a-passage-and-a-readers-filter-kept-in-the-browser.md)): `_index.md`, its front page, whose `extra.parts` gives its order; its flat pages, each naming its part in `extra.part` (`before-you-start.md`; the chapters, numbered by `extra.chapter`; the appendices, lettered by `extra.appendix`, the glossary the last); `box-pusher/`, its project; and `guides/`, the guides |
| `content/learn/book/guides/` | **Never committed**: the guides, which `cargo xtask site-data` copies from `docs/guides/` before each build ([The book's order](#the-book-s-order)) |
| `content/learn/book/box-pusher/` | The book's project: `_index.md`, its landing page (`extra.project = true`, its code's folder in `extra.code`, its game's name in `extra.game` and its files' folder in a step in `extra.game_files`), and a page per step, named as its folder in `tutorial/`, its number in `extra.step`, the chapter it comes after in `extra.follows` and the files its playground edits in `extra.files` ([The playground](#the-playground)) |
| `tutorial/` | The project's code: one folder per step, a whole game project and no member of the workspace, with its own `Cargo.lock` and a path dependency on the engine's crates. CI's `tutorial` job builds and tests each with `--locked`, so a lock `cargo test` would rewrite fails there (ticket 2062). `shuyi new`'s files for agents and CI, and the pinned Rust (the root's applies), are left out. It keeps its name while the book has one project (ADR-0090 §2). Only `01-new` is written by hand: the later steps are made from `tutorial-steps/` |
| `tutorial-steps/` | The source of the project's steps after the first (ticket 2858, ADR-0168): `patches/<step>.patch`, the diff from the step before, lock files left out, and `locks/<step>/Cargo.lock`, the lock of each group of steps that `LOCK_GROUPS` (`crates/xtask/src/tutorial_steps.rs`) lists. `cargo xtask tutorial-steps --write` makes the folders of `tutorial/` from them, `--check` (CI's `tickets` job) fails on one that differs, `--record NN` writes a step's patch from its edited folder, and `--locks` keeps the locks after a refresh (the `run-gates` skill, [`reference/tutorial.md`](../.claude/skills/run-gates/reference/tutorial.md)) |
| `tutorial/tries.toml`, `static/tutorial-tries/` | The pictures of the book's project and its chapters: each try names a step, or `book` for Moon Garden (`snippets/`), its keys and, for a before-and-after, the edits a page asks of the reader. `cargo xtask tutorial-tries` renders them into `static/tutorial-tries/<name>/`, where they are checked in. CI's `tutorial-tries` job renders them again and compares |
| `exercises/` | The checks of the project's exercises, one file a step, the binary each step's copy runs and their shared helpers: `cargo xtask exercises` compiles each step's into a copy of it, and CI's `exercises` job tests them ([Exercises](#exercises)) |
| `snippets/` | The book's code: a crate of the workspace, `book-snippets`, which CI builds and tests with the rest |
| `data/features.toml` | The home page's feature cards, the first rows from `docs/ROADMAP.md`, *Bevy's homepage*. A card names its `tickets`, and its status is made from them; a card with none has its own `status` ([What follows the tickets](#what-follows-the-tickets)) |
| `data/tickets.toml` | **Never committed**: `cargo xtask site-data --site site` writes each card's status and link text made from its tickets, and `pages.yml` and CI run it before `zola build`. Without it, each card shows its own `status`, or "Planned" |
| `fetch-eval.sh`, `data/eval-summary.json`, `content/agent-eval.md`, `templates/agent-eval.html` | The agent eval's page (ticket 2884), linked from Examples: `fetch-eval.sh` copies `summary.json` from the data branch `eval-results` ([`evals/README.md`](../evals/README.md), *The scheduled runs*) to `data/eval-summary.json`, **never committed**, and `pages.yml` runs it before `zola build`. Without the branch it copies nothing, and the page says there are no runs yet. Only the summary is copied, never `results.json`, a transcript or a report. `fetch-eval.sh FILE` copies a summary of your own: `check-build.sh` builds the page with `tests/eval-summary.json`, a made-up one, and without any |
| `data/api.toml` | The crates whose API docs Learn links, at `/api/`, where `pages.yml` puts `cargo doc`'s output |
| `templates/` | The HTML, our own (no theme): `base.html` has the menu, the footer and a Learn page's link to its twin; `book.html` the book's front page and contents, `chapter.html` every page of the book, a step's too, `project.html` a project's landing page, `guides.html` the guides' landing page, and `book-macros.html` the book's order, the pager through it, the reader's filter's bar, popup and order as JSON ([The reader's filter](#the-reader-s-filter)), and the book's contents and the page's headings beside each page ([Beside each page](#beside-each-page)); `shortcodes/snippet.md` shows the book's code, `shortcodes/newcomer.md` marks a passage for a newcomer ([Marking a passage](#marking-a-passage)), `shortcodes/check.html` is a quick check ([Quick checks](#quick-checks)), and `shortcodes/exercise.html` an exercise ([Exercises](#exercises)), and `shortcodes/install_line.md` the install script's one-liner ([The install line](#the-install-line)) |
| `static/book-filter.js` | The reader's filter: plain JavaScript with no build step ([The reader's filter](#the-reader-s-filter)) |
| `static/book-side.js` | The folds of the book's contents and of the page's headings beside each page of the book, and the heading being read: plain JavaScript ([Beside each page](#beside-each-page)) |
| `static/book-check.js` | The quick checks' answers as buttons, plain JavaScript too ([Quick checks](#quick-checks)) |
| `static/book-pad.js` | A step's page served from the book's Codespace following the step's builds there; nothing on the public site ([The code pad](#the-code-pad)) |
| `templates/playground.html`, `templates/playground-macros.html`, `static/playground.js` | Hello, Grid's playground page, the playground every page shows (a step's too), and its script, which runs the exercises' checks too ([The playground](#the-playground), [Exercises](#exercises)) |
| `static/ron-paint.js`, `tests/ron-paint.mjs` | The playground's RON colors: a tokenizer by `syntaxes/ron.sublime-syntax`'s rules, and its test against Zola's own output, which CI's `site` job runs with Node ([The playground](#the-playground)) |
| `static/search.js`, `tests/search.mjs`, `static/elasticlunr-LICENSE.txt` | The site's search: the script of the box in `base.html`'s menu, plain JavaScript, its test over a built site's index, which CI's `site` job runs with Node, and the license of the engine Zola writes beside the index ([The search](#the-search)) |
| `copy-previews.sh`, `static/previews/` | `copy-previews.sh` copies each example's `preview.png` to `static/previews/<name>.png`, which its Examples card plays, **never committed**; `pages.yml` and CI run it before `zola build` |
| `copy-shots.sh`, `static/shots/` | `copy-shots.sh` copies each example's `shots/*.png` to `static/shots/<name>/`, which the `shot` shortcode shows, **never committed**; `pages.yml` and CI run it before `zola build` |
| `copy-playground.sh`, `static/playground/`, `static/learn/` | `copy-playground.sh` copies the playgrounds' files: Hello, Grid's from `examples/hello-grid/files/` into `static/playground/files/`, and each step's from its project into `static/learn/book/box-pusher/<step>/files/`, **never committed**; `pages.yml` and CI run it before `zola build` |
| `static/style.css` | The one stylesheet: system fonts, light and dark, the newcomer's mark (`.newcomer`), the quick checks (`.check`), the exercises (`.exercise`), the reader's filter (`.book-bar`, `.book-welcome`, `.newcomer-stub`) and the lists beside a page of the book (`.book-layout`, `.book-side`, `.book-toc`). A `<button>` that acts on the page wears a button's box, never a link's underline: the reader's filter's small actions share one small-button rule, at least 24 px tall (ticket 2831), and an `<a>` drawn as a button (`.button`) goes to another page. It also has the code's colors: `--code-*` tokens, in light and dark, each at least 4.5:1 on its background, for inline code and for the `z-*` classes Zola writes for a code block (`highlight_theme = "css"`, so no theme file) |
| `syntaxes/` | Our own grammars for code blocks, read through `extra_syntaxes_and_themes`: `ron` (the rows after a `.map` file's `---` stay plain) and `text` (plain, and known, so it gives no warning). A fence in a language the build doesn't know fails the build checks: add its grammar here |
| `errors.sh` | Writes `content/learn/errors/`, a page per problem code from `crates/cli/errors/`, never kept in git |
| `check-build.sh` | The build checks CI runs |
| `templates/news.html`, `post.html`, `atom.xml`, `taxonomy_*.html` | News (ten posts a page), a post (its cover, author, tags, and the older and newer post), the feeds (all of News, and one per tag, each post's author from `data/authors.toml`) and the tags' pages; `macros.html`'s `post_list` and `post_meta` are shared |
| `llms-header.md` | The start of `llms.txt`: its title, its summary and what Shuyi is ([The docs for agents](#the-docs-for-agents)) |

## Posts

A post is Markdown with the front matter of
[`content/news/_template.md`](content/news/_template.md), which explains
each field. `draft = true` keeps it off the live site (`zola build` leaves
drafts out; `zola serve --drafts` shows them). Its PR is titled `Post: …`
and changes only `content/news/` (and `THIRD_PARTY_ASSETS.md`), so CI asks
for no ticket. Nick's steps, by hand or with the agent's `write-post`
skill, are [How to post](content/community/how-to-post.md). A release
post is never written by hand: `cargo xtask changelog` writes it (with
no author, and the `release` tag).

## The rules

- Link to a page of the site with Zola's `@/` links (`[News](@/news/_index.md)`)
  in Markdown and `get_url` in templates, never with an address:
  changing `base_url` alone must move every link.
- Load nothing from another host: no fonts, scripts, stylesheets or
  images. The scripts are our own, `static/book-filter.js` and
  `static/playground.js`, with no framework and no build step, and every
  page reads in full without them.
- A new example gets its page in `content/examples/`, or the Pages build
  fails.
- An example's card plays its preview, if it has one: an animated
  `preview.png` in its folder (`examples/<name>/preview.png`), which
  `cargo shuyi frame-png --preview` makes from a `preview` part in its
  `shuyi.ron` (Hello, Grid's is the model), and a test line of the example
  keeps current (`frame_png::preview::check`). `copy-previews.sh` copies
  each to `static/previews/<name>.png`, and the card shows it with no
  setting here. Under `zola serve`, run `bash copy-previews.sh` first to
  see them. A reader who asks for less motion sees no preview.
- The book's code comes from `snippets/`, never written in a page: CI
  builds and tests that crate, so a change to the engine that breaks the
  book fails. In the crate, mark the lines with `// ANCHOR: <name>` and
  `// ANCHOR_END: <name>` around whole items, and show them with

  ```text
  {{ snippet(file="src/rules.rs", anchor="rules") }}
  ```

  `file` is from `snippets/`; `language` names the fence's language
  when it isn't Rust (`language="ron"` for a RON file of the game's).
  `step` reads the file from that step of the project instead
  (`step="04-push"`, `file` from `tutorial/04-push/`), and with no
  `anchor` it shows the whole file.
  The lines are shown as written, without the lines of other anchors
  inside them. A file or an anchor that isn't there fails the build.
- A page of a project writes no code of its own: its only code blocks
  written in the page are `bash`, the commands to type, and the build
  checks fail any other. A step's page links its web build at `play/`,
  which `pages.yml` puts there (`templates/chapter.html`), and CI's
  `web-tutorial` job boots each.
- The book is for a reader new to programming: each word of Rust or of the
  engine is explained the first time a page uses it, or links the page that
  did, and its row goes in the one glossary, `book/glossary.md`, with the
  newcomer who needs it (*New to*), linking the step that first uses it and
  the chapter that says more.
- In a page of the book (a chapter, an appendix, a step of the project),
  **bold is for a term**: write a word in bold where the page explains it,
  and it is a word of a glossary row (one of the words of its first cell,
  case and a plural aside, so `Update, draw` covers **draws**). A bold that
  ends with `.`, `:`, `?` or `!` is a run-in heading (`**A bad key.**`),
  not a term. Anything else stressed, a button's name or a list's label,
  is in *italics*. `cargo xtask check-book` fails a term with no row,
  naming the page, the line and the word.
- A passage that only a newcomer needs is marked with who it is for
  ([Marking a passage](#marking-a-passage)), a new one too.
- Every chapter and every step of a project ends with two or more quick
  checks on what it taught ([Quick checks](#quick-checks)), a new one too.
- Each chapter and step holds at most its cap of words in
  [`tools/book-budget.ron`](../tools/book-budget.ron) (ticket 2890), counted
  outside its newcomer marks, checks and exercises: `cargo xtask check-book`
  fails the branch that grew a page past its cap and warns any other
  ([ADR-0291](../docs/adr/0291-a-text-budget-fails-only-the-branch-that-grew-the-text.md)),
  notes the lower cap of one 10 % under, and fails a raise with no new
  comment line saying why the words can't go to another page.
- Each chapter stands on its own: it says what an idea is for before its
  name, explains each word of Rust or of the engine its code uses, or links
  where a step does, and has a section *When it goes wrong* with real
  messages, from running the mistake. Its code stays on Moon Garden, and the
  project is the one that builds a game in order.
- Name a chapter by its title and link it. Its number is its place in the
  book's order, which a new chapter or project can change.
- A picture of the project or a chapter is a try in `tutorial/tries.toml`,
  never a file made by hand. A book's try has `step = "book"`, and its edits'
  files are from `snippets/`. Add it, run `cargo xtask tutorial-tries <name>`,
  look at the picture, and show it with

  ```text
  {{ try_it(name="box-blue") }}
  ```

  A try's edit must be in its file exactly once and build, and every try
  must be shown by a page, or the `tutorial-tries` job fails. A code anchor
  that a page adds to a step changes nothing else in the step. On its own
  step's page, a try whose edits are all of files that step's playground
  holds gets a **Try this here** button; a try of the Rust code says it
  needs a build on the reader's own machine
  ([The playground](#the-playground)).
- A picture of an example (its screens, its skins, a target's display)
  is one of its shots, never a file made by hand: a still frame in
  `examples/<name>/shots/<shot>.png`, which `cargo shuyi frame-png --shots`
  makes from the `shots` part of its `shuyi.ron` (Hello, Grid's is the
  model), each shot named and holding `frame-png`'s arguments. An example
  gets shots with that part, the files it makes and a test line,
  `frame_png::kept::check_shots(&project, &tools)`, which fails when a
  file is stale or `shots/` holds one no shot names. `copy-shots.sh`
  copies them to `static/shots/<name>/`; under `zola serve`, run it first.
  Show one with

  ```text
  {{ shot(example="hello-grid", name="stage", alt="Hello, Grid's stage: …") }}
  ```

  `alt` says what is on screen, and a shot without it, or whose file
  isn't there, fails the build; `caption`, if given, goes under it. Two
  shots side by side are two in a row inside `<div
  class="figure-pair">`, a blank line around each, and stand one above
  the other on a narrow screen.
- A new engine crate gets its row in `data/api.toml`, under its
  rustdoc name, or `cargo xtask llms` fails (ticket 3955). A crate
  whose own `Cargo.toml` says `publish = false` is a tool of this
  repository and gets none.

## Marking a passage

Every passage of the book says who it is for (ticket 2825,
[ADR-0090](../docs/adr/0090-one-book-the-project-folded-into-the-chapters-a-newcomer-mark-around-a-passage-and-a-readers-filter-kept-in-the-browser.md)
§4 and §5). An unmarked passage is for everyone. A passage that only a
newcomer needs is marked for one of four:

| `to` | Its label | For a reader who | Such as |
| ---- | --------- | ---------------- | ------- |
| `programming` | New to programming? | has never programmed | what a program, a terminal, a file or a variable is |
| `games` | New to making games? | has never made a game | how games are made whatever the engine: the game loop and frames, state, tiles, data kept apart from code |
| `rust` | New to Rust? | programs, but not in Rust | a feature of the language, on the line that first uses it |
| `shuyi` | New to Shuyi? | hasn't made a game with this engine | an idea of the engine the first time a reader meets it: the stack of screens, what `ctx` holds |

Mark it with the `newcomer` shortcode, and a few words saying what it
explains, which name the line a folded passage leaves (2826):

```text
{% newcomer(to="rust", topic="`match`") %}
`match` compares a value with each pattern in turn…

{{ snippet(step="05-undo", file="crates/game/src/game.rs", anchor="match") }}
{% end %}
```

- The opener and `{% end %}` each stand on a line of their own, at its
  start, with a blank line before and after. A mark holds whole blocks:
  paragraphs, lists, code, `snippet`s, `try_it`s, headings with their
  sections. Never inside a list, a table or a blockquote.
- Marks don't nest. `topic` is required, and can't hold a `"`.
- A sentence for a newcomer inside a paragraph everyone needs is split
  into a paragraph of its own first. The part everyone needs stays
  unmarked.
- **Leave unmarked** what a reader who knows the audience still needs. A
  `games` passage says how games are made, not how Shuyi makes them. A
  `shuyi` passage only introduces an idea a Shuyi veteran already has: a
  line to type, a rule the engine checks, a gotcha, or what an operation
  does that the page relies on stays unmarked, and so does a chapter's own
  text about its idea.
- **Read the page once with each audience left out.** What is left must
  read as whole sentences, and its code must still be explained for that
  reader.
- A page written whole for one newcomer says so in its front matter,
  `[extra] newcomer = "programming"`, and its top line says "For readers
  new to programming".

With no JavaScript every passage shows, under its label and a rule at its
side. `cargo xtask check-book` fails a mark of an audience not among the
four, one with no `topic`, one not closed, one inside another or not on
lines of its own, and a callout of the old hand-made form
(`> **Rust:**`, `> **Shuyi:**`, `> **Game idea:**`).

## Quick checks

Every concept chapter (`[extra] chapter`) and every step of a project
(`[extra] step`) ends with a section `## Check yourself` holding two or
more quick checks (ticket 2827, ADR-0090 §8): a question, its answers, and
why each is right or wrong. A chapter's line naming its steps comes after
it, from the template. *Before you start* and the appendices have none.

```text
{% check(to="rust") %}
What does the `?` at the end of `garden.apply(command)?` do when the rules refuse?

- [ ] It stops the game. — Nothing stops: the refusal is a value ([refusals](#refusals)).
- [x] It returns the refusal at once. — `?` hands an `Err` back to the caller.
{% end %}
```

- The opener and `{% end %}` stand as a mark's do, and a check is never
  inside a mark, nor a mark inside a check.
- The lines before the list are the question. Then two to four answers,
  one line each: `- [x] ` a right one, `- [ ] ` a wrong one, at least one
  right, then ` — ` and why. Nothing comes after them.
- Why says why without "Yes" or "No" (the page says "Right." or "Not
  quite."), and links the passage that explains it. An answer holds no
  link: it becomes a button. A check holds no shortcode.
- Ask what a line of code does, quoted in `code`, never to recall a name.
- `to` is optional, an audience as a mark's is. Give it only to a check on
  what a passage for that newcomer taught: the reader's filter leaves the
  check out, and its hide folds it to a stub, as it does a passage. The
  bar counts it as a check, not a note.
- Don't put the right answer first by habit (ticket 2833). Across the
  book, no one place may hold the right answer of more than half of the
  checks with one right answer.

In the page `static/book-check.js` shows the answers as buttons, shuffled
at each load, so a reader can't learn to pick the first. Choosing one says
whether it is right, and why, in the check's `role="status"` line. With
no JavaScript the answers and why are in a `<details>`, in the written
order, as the twins have them. Nothing is kept or sent anywhere. `cargo
xtask check-book` fails a check with no question, no right answer, an
answer with no reason, fewer than two or more than four answers, an
audience not among the four, a chapter or step without its section, and
a book whose right answers are mostly in one place, saying how many are
where; the shortcode fails the build on the same mistakes but the last. `cargo xtask llms` writes each check in the twins as text, its
answers marked Right or Wrong.

## Exercises

Every step of a project with a playground (`extra.files`) has one or two
exercises in its `## Check yourself` section, after its quick checks
(ticket 2828, ADR-0117): a task done in the step's playground, which the
step's game checks.

```text
{% exercise(check="second-box", file="levels/1.map") %}
Add a second box to level 1, and a target for it to go on.

Hint: a box is a feature, like the one there: `(3, 2): Box`.
{% end %}
```

- The opener and `{% end %}` stand as a check's do. The paragraphs before
  the one starting `Hint: ` are the task; that one and any after it are
  the hint. Both are needed, and neither holds a shortcode.
- `check` is the name of the check the game makes, lowercase letters,
  digits and `-`, once a page. `file` is the playground's file it is done
  in, one of the page's `extra.files`. `to` is optional, an audience as a
  check's is: the filter folds the exercise, and the bar counts it as an
  exercise.
- The task is a change to a data file, never to Rust: the playground can't
  build Rust.

The checks are Rust, in [`exercises/`](exercises/), never in a step's own
project, which stays as its page tells the reader to make it:

- `exercises/<step>.rs`, one file a step: functions taking what the step's
  game loaded (its `BasicData`) and answering `Ok` with why the exercise is
  done or `Err` with why not, in words the reader can act on; then `pub
  const CHECKS`, each check's name and function; then tests, each check
  passing on the step's files with its exercise's edit and failing without.
- `exercises/main.rs`, the step's `main.rs` but for
  `run_game_checked(game::game(), checks::CHECKS)`.
- The helpers the steps share, each a module a step names with `#[path]`
  and uses whole (Clippy fails dead code): `solve.rs` plays a level through
  the step's rules and finds its shortest win, `color.rs` names a palette's
  colors, and `edits.rs` loads the step's game with an exercise's edit for
  the tests.

`cargo xtask exercises` copies each step to `target/exercises/<step>/`,
with `main.rs` in place of the step's and the folder's files in
`crates/game/src/exercises/` (the step's as `checks.rs`), and checks that
each page's exercises and its step's `CHECKS` name the same checks, and
in each copy `cargo fmt --check`, Clippy and the tests. `--copy` only makes
the copies: `pages.yml` builds each step's `play/` from its copy, and CI's
`web-tutorial` job boots them.

In the page, `static/playground.js` shows each exercise's two buttons once
the game's files are fetched: **Open `files/<file>`**, which opens the
playground on the file, and **Check my work**, which writes the check's
name to `sessionStorage`'s `shuyi-page-check` and runs. The game answers
`{ kind: "shuyi-check", name, passed, text }`, taken only from the
playground's frame at the page's own origin, and the exercise's
`role="status"` line says *Done.* or *Not yet.* and why. A report of
problems means no check ran: the line says to fix them, and Problems shows
them. The key goes when the answer or the problems come, on a run that
checks nothing, and as the page goes. With no JavaScript the task and the
hint show, and the buttons stay hidden. `cargo xtask llms` writes each
exercise in the twins as text: the task, where it is done, and the hint.

## The reader's filter

Every page of the book has a bar at its top, and a first visit to any of
them opens a popup with three questions (ticket 2826, ADR-0090 §6). The
answers leave out the passages of an audience the reader knows ([Marking a
passage](#marking-a-passage)), with nothing in their place, and the bar
changes them and shows them all for a visit
([ADR-0098](../docs/adr/0098-the-readers-filter-leaves-a-known-audiences-notes-out-whole-and-show-and-hide-are-for-the-notes-a-reader-sees.md)).
Every passage shown has **hide**, which folds it to a one-line stub that
shows it again. A page marked whole for an audience the reader knows
says at its top that it can be skipped, the pager passes over it, and the
book's contents tag it.

- `book-macros.html`'s `filter()` writes the bar, the popup and the
  book's order as JSON (each page's URL, title and `extra.newcomer`);
  `script()` loads `static/book-filter.js` in the `<head>`. `book.html`,
  `chapter.html` and `project.html` call both. The words are in the
  templates; the script writes only its counts, the stubs and the tags.
- The script runs before the page is drawn: it sets `data-book` on
  `<html>`, which shows the bar, and `data-book-fold` to the audiences the
  reader knows, by which `style.css` leaves their passages out.
- The answers stay in the reader's browser, in `localStorage` under
  `shuyi-book`, as `{"v": 1, "knows": [...], "engine": true}`. When storage
  throws, the popup opens on every page and the page still works.
- With no JavaScript there is no bar and no popup, and every passage
  shows.
- An audience is in three places: the `newcomer` and `check` shortcodes and
  `cargo xtask check-book`, `book-filter.js`'s `AUDIENCES`, and `style.css`'s
  `data-book-fold` rules. The build checks fail a page's mark that the
  last two don't have.

## Beside each page

Every page of the book but its front page has the book's contents on its
left and its own headings on its right (ticket 2834). Both fold, and stay
folded from page to page.

- `book-macros.html`'s `contents(current)` writes the book's contents:
  every page in the book's order, chapters numbered, each project's
  landing page and steps under the chapter they follow, appendices
  lettered, and the page being read marked `aria-current="page"`. It walks
  `order()`, as the pager does, so no page of the order can be missing
  from it. `page_toc(toc)` writes a page's `##` and `###` headings from
  Zola's `toc`. `book_open` and `book_close` lay them out around the text,
  with the fold buttons; `chapter.html` and `project.html` call both.
- `static/book-side.js`, loaded in the `<head>` by `script()`, sets
  `data-book-nav` on `<html>`, which shows the buttons, and
  `data-book-side-shut` and `data-book-toc-shut` from `localStorage`
  (`shuyi-book-side` and `shuyi-book-toc`, `"shut"` or `"open"`), before
  the page is drawn. It marks the heading being read
  `aria-current="location"` as the reader scrolls.
- From 960 px the contents is a column on the left, and from 1240 px the
  headings are one on the right; both stay in sight as the text scrolls.
  Below 960 px the contents opens over the text from its button, and
  closes with Close, Escape or a click beside it, the focus going back to
  the button; below 1240 px the headings are a `<details>` above the text.
- With no JavaScript the buttons stay hidden and both lists show; below
  960 px the contents comes after the text.
- The reader's filter tags the contents' links as it tags the front
  page's.

## The book's order

The book's `_index.md` lists its parts in `[extra] parts`, in order
(ADR-0090 §2):

```toml
parts = [
  { part = "start" },             # the flat pages with extra.part = "start"
  { chapters = "box-pusher" },    # the chapters, each followed by that project's steps
  { part = "appendices", title = "Appendices" },
]
```

- A `part` entry holds the flat pages that name it, by `weight`.
- The `chapters` entry holds the chapters by `weight` (10–100 by tens).
  After each come the project's steps whose `follows` names the chapter's
  file, by `weight`, and the project's landing page before its first step.
- A `section` entry holds that folder's landing page, then its pages, by
  `weight`. The guides, `{ section = "guides" }`, come after the chapters.

The guides' folder, `content/learn/book/guides/`, is never committed:
`cargo xtask site-data` makes it again from `docs/guides/` before each
build (ticket 2004). The README becomes its `_index.md` (template
`guides.html`), and each guide a page, weighted in the order the README
links them, with its title and the first sentence after its facts as its
front matter. A link between guides becomes an `@/` link, and any other
relative link one to the file on GitHub. Edit `docs/guides/`, never the
copies. Their Rust is the `shuyi` crate's doc test, so `check-build.sh`
lets the guides, alone in the book, have fenced Rust.

The contents (`book.html`, and beside each page), the pager
(`book-macros.html`, through the whole book) and each page's top line
follow it. Zola's `lower` and
`higher` stay inside one section, so they aren't used. An old address goes
in the page's `aliases`, and the build checks that it sends a reader on.

## What follows the tickets

`pages.yml` builds the whole site again on every push to `main`. What it
shows is made from the repository at each build, but for the book's words
and the feature cards' text:

| Part | Made at each build from | Follows the tickets |
| ---- | ----------------------- | ------------------- |
| The Changelog and the release posts | `tickets/done/` and the merges | yes |
| The API docs at `/api/` | `cargo doc`, with every crate's docs.rs features (`cargo xtask docs-rs --features-flag`, ticket 2872), so an item behind a feature off by default is there too | yes |
| The problem codes' pages | `crates/cli/errors/` | yes |
| The Examples | each example's web build | yes |
| The feature cards' statuses | the `tickets` each card names (`cargo xtask site-data`, ticket 2815) | yes: **Ready** when all are in `tickets/done/`, **In progress** when some are, **Planned** when none is |
| The book's code | `snippets/`, built and tested in CI | yes: a change that breaks it fails |
| The project's code and its playable steps | `tutorial/`, built and tested in CI, built for the web by `pages.yml` | yes: a change that breaks a step fails |
| The book's words | written by hand | when a PR changes them: CI's `api` job fails a change to the public API that changes no file of the book and has no `Book:` line in its ticket's notes saying why not |
| `llms.txt`, `llms-full.txt` and the twins | the Learn pages | as the book does |
| The feature cards' text | `data/features.toml`, written by hand | no |

A card that names a ticket in neither `tickets/open/` nor
`tickets/done/`, or has both `tickets` and `status`, fails the command,
and the build checks (`check-build.sh`) fail a home page that doesn't
show a card's made status. Name a done ticket that shipped the part a
card has today, so the card says it's partly there.

## The playground

A playground plays a game's web build in a frame beside an editor for each
of its data files. The game lays the files the page holds in
`sessionStorage` over its own, and sends the page its problems
([`page-files.js`](../crates/cli/web/page-files.js), ticket 3069): Hello,
Grid in its `main.rs`, and every game on the short path in
`shuyi_app::run_game`. The page and the frame are one origin, so they share
the tab's storage. On the public site it edits data, never Rust: a page
can't build Rust. In the book served from its Codespace, a step's
playground edits the step's Rust too (ticket 2841, below).

- `/learn/playground/` (ticket 2814) plays Hello, Grid, framing
  `/examples/hello-grid/`. `content/learn/playground.md` is its text: before
  `<!-- more -->` above the playground, the rest below. Its `extra.files`
  lists the files, in their tabs' order, from `examples/hello-grid/files/`;
  the build checks fail a list of other than five.
- Each step of the book's project (ticket 2820) whose page has
  `extra.files` has one, folded under *Play this step* until the reader
  opens it: the step's `play/` beside the files its page lists, from its
  folder's `crates/game/files/` (the project's `extra.game_files`). The
  frame loads only once the fold is open. In the book served from its
  Codespace ([The code pad](#the-code-pad)), the frame plays the reader's
  own build of the step, loaded again on each new good build, and the
  files are the step's own as they are on its disk. A step's try of those files has
  a **Try this here** button, which makes the try's edits to the game's own
  text of its files, opens the playground on the first, and runs it.
- `templates/playground-macros.html` is the playground both show, and
  `static/playground.js` its script, one playground a page. It fetches the
  game's own text from the folder the page names (`/playground/files/`, a
  step's `files/`). Each editor shows the reader's text, kept under
  `shuyi-playground-draft:<page's path>:files/<name>` as it is typed. **Run**
  keeps each file whose text differs from the game's under
  `shuyi-playground-run:<page's path>:files/<name>` and writes it to the
  game's `shuyi-page-file:files/<name>`, removes the rest, and reloads the
  frame. **Reset this file** and **Reset all** put the game's text back and
  run.
- Every page of the site is one origin, so every playground, and every game
  played in the tab, reads the same `shuyi-page-file:` keys. A page with a
  playground empties them and writes its own run files there as its script
  loads, before its frame, and empties them as the reader leaves it: a game
  on its own page, `play/` or `/examples/hello-grid/`, plays its own files.
- Problems shows each `shuyi-report` message from the frame at the page's
  own origin, and "Loaded with your files." for an empty one. A game that
  got no file reports nothing.
- With no JavaScript, the game plays its own files and the editors and the
  buttons are hidden.
- Each editor is a `<textarea>` over an `aria-hidden` `<pre>` holding the
  same text (ticket 2832), in one grid cell with the same box, font and
  spacing, its scrolling mirrored. Once `playground.js` has painted it, the
  textarea's text is transparent and the reader sees the copy, a `.ron`
  file's (`data-lang="ron"`) colored by `static/ron-paint.js` with the
  classes Zola writes for a `ron` code block, so `style.css` colors both
  alike. A `.map` or `.dlg` file stays plain, as its `text` block is. The
  tokenizer follows `syntaxes/ron.sublime-syntax`: change one and change
  the other, and `node tests/ron-paint.mjs [<a built site>]` (Zola on
  `PATH`) checks they agree, on Hello, Grid's and the project's `.ron`
  files, its own cases, and each `ron` block of a build. Whatever sets an
  editor's text calls `set`, which paints it.
- **A step's Rust tabs** (ticket 2841): a step's page lists in
  `extra.rust` the Rust files its playground edits in the book's
  Codespace, from the step's folder, in their tabs' order: the files its
  table names as new or changed, each under `crates/game/src/` (steps 2
  to 9; step 1's table names the folder, step 10's page has no table).
  `cargo xtask check-book` fails a path that isn't a `.rs` file under
  `crates/game/src/`, isn't there, or is listed twice, and a page with
  `extra.rust` and no `extra.step` or `extra.files`. The playground's
  markup holds a hidden tab and editor of each (`data-rust`, plain: no
  painting) after the data files'; `playground.js` asks the pad's
  `status`, and only where it says `rust` (the Codespace) shows them,
  each read from `pad/file/<step>/<path>`, its draft kept under
  `shuyi-playground-draft:<page's path>:rust/<path>`. Anywhere else it
  removes them, and the fold's line says the Rust can be changed in the
  book's Codespace. **Run** posts each Rust tab whose text differs from its
  file's to `pad/file/…`, says *Building…* in Problems, and leaves the
  frame to `book-pad.js`, which loads it again on the step's next good
  build or shows a failed build's output in Problems, the frame playing
  the last good one; the data files run as before, read as the frame
  loads again. **Reset this file** on a Rust tab posts to
  `pad/reset/…`, which puts the file back as `HEAD` has it; **Reset
  all** does that for each Rust tab too.

`copy-playground.sh` copies each list's files, and fails one that isn't
there. `check-build.sh` checks that each page with a playground loads
`playground.js`, frames its game, and has an editor of each file, and that
the build holds each file beside it, the same as the game's own; and that
a step's page has a Rust tab (`data-rust`) of each file its `extra.rust`
names, there in the step's folder.

## The code pad

On the public site the playground edits data; a step's Rust is changed in
the book's Codespace (ticket 2837, [ADR-0126](../docs/adr/0126-the-code-pad-a-codespace-of-the-book-not-a-build-server.md)):
a Codespace of this repository made from the book's dev container,
[`.devcontainer/book/devcontainer.json`](../.devcontainer/book/devcontainer.json),
on the reader's own GitHub account. It serves this book (ticket 2840), so
the reader follows it in the editor's preview beside the project, and each
step's game there is the reader's own build of the step, built again when
its files change, and its playground edits the step's Rust too (ticket
2841, [The playground](#the-playground)). Each step's page links it beside *Play this step*
(**Open this book in a Codespace**, `templates/chapter.html`, from
`config.toml`'s `extra.codespace`), on the smallest machine
(`machine=basicLinux32gb`, 2 cores: a step's rebuild is no faster on more),
and names the step's folder; the step's twin says the same (`cargo xtask
llms`, its `CODESPACE`). The quick start and the project's front page say
how to use it.

- **The container** is the root's image and setup
  (`scripts/setup-linux.sh`), opened at `site/tutorial/`, with no MCP
  server.
  [`.devcontainer/book/build.sh`](../.devcontainer/book/build.sh) makes
  each step's web build it is given (`cargo shuyi web`, `dev`) into one
  target folder, `CARGO_TARGET_DIR=/home/vscode/book-target`. The steps
  resolve one set of features of every crate they build (ticket 2839: a
  step asks for `serde` and `ron` with the features the engine turns on,
  not their `default`), so the engine is built once and each other step
  builds only its own crate. The `onCreateCommand` sets up, adds Zola
  ([`scripts/setup-zola.sh`](../scripts/setup-zola.sh), CI's version and
  checksum, from the one place both read), builds the ten steps and builds
  `xtask`, into the same target folder. A prebuild runs it, so a Codespace
  made from it opens with every step built; one made without it opens once
  they are.
- **The server** is `cargo xtask book-pad`
  ([`crates/xtask/src/book_pad.rs`](../crates/xtask/src/book_pad.rs),
  `std::net` alone). The `postAttachCommand` starts it in the background
  with [`.devcontainer/book/pad.sh`](../.devcontainer/book/pad.sh); its log
  is `~/.book-pad.log`. A second start (another window) finds port 4000
  taken and says the book is served already. As it starts, it builds the
  site as CI does (`site-data`, `errors.sh`, `copy-playground.sh`,
  `copy-previews.sh`, `zola build`) into `~/book-site`, outside the
  repository, at the forwarded address
  (`https://${CODESPACE_NAME}-4000.${GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN}/`,
  read then: a prebuild's name isn't the reader's), or at
  `http://127.0.0.1:4000/` outside a Codespace (`--out <dir>` builds it
  elsewhere, `--no-build` serves what is there). The port is forwarded,
  private to the reader. VS Code, attached by then, sees it open and shows
  the book in a preview (it opens none for a port already open as it
  attaches, which is why the server isn't started before it); the Ports
  tab opens it too.
- **Its routes**, `GET` and two `POST`s, on `127.0.0.1:4000`, uncached,
  and refused (403) to a request whose `Host` is not `127.0.0.1:4000`,
  `localhost:4000` or the forwarded host:
  - `/learn/book/box-pusher/<step>/play/…`: the step's own web build,
    `site/tutorial/<step>/dist/web/…`, not CI's; and its `files/…`, the
    playground's own text, from the step's `crates/game/files/`;
  - `/`: a redirect to the last step page served (step 2's at first);
  - `/pad/status`: `{"pad":true,"rust":true}`, which the public site
    answers with a 404 (`rust`: the playground's Rust tabs are on);
  - `/pad/file/<step>/<path>`: one of the step's Rust files its page lists
    (`extra.rust`, read from `content/learn/book/box-pusher/<step>.md` as
    the server starts), as it is on disk; another file is a 404;
  - `POST /pad/file/<step>/<path>`, its body the file's text (UTF-8, at
    most 256 KiB, else a 413): writes it, which the rebuilding below then
    builds, and answers the text; `POST /pad/reset/<step>/<path>`: puts the
    file back as `HEAD` has it (`git cat-file --filters`, so with the
    checkout's line ends), and answers that text. A file whose text is
    already that isn't written, so it makes no build. A `POST` is refused
    (403) unless its `Origin` is the served origin (the forwarded address,
    or `http://127.0.0.1:4000` or `http://localhost:4000`) and its path is
    one its step's page lists: no other file of the repository can be
    written from a page. Any other method or path is a 405;
  - `/pad/build/<step>`: the step's build as JSON, `number` (builds since
    the server started), `good` (the last good one's number, 0 for the one
    there at the start), `state` (`none` before its first, `building`,
    `ok`, `failed`) and a failed build's `output`, cargo's;
  - anything else: the built site's file, a folder's `index.html`, its
    `404.html`; a path with a `..` or `.` segment, a `\`, a `:` or a bad
    escape is a 400.
- **The rebuilding:** once a second the server reads the modification
  times under each step's `crates/` and its `Cargo.toml`, and queues a step
  that changed, once, when two reads in a row agree (an editor's safe save,
  or `sed -i`, writes a file of a moment beside the one it replaces, which
  would otherwise make a build of its own); it builds one at a time (`cargo shuyi web` in the
  step's folder), and a change saved during a build queues one more. A
  failed build leaves the last good one in `dist/web/` (the web build
  replaces it only whole), which `play/` keeps serving. A new
  `dist/web/index.html` it didn't make (the container's `build.sh`, or the
  reader's own `cargo shuyi web`) counts as a good build.
- **The page follows it:** each step's page loads
  [`static/book-pad.js`](static/book-pad.js), which asks `pad/status` at
  the site's base. Served from the Codespace, it shows the page's
  `pad-here` line in place of the Codespace's button and line
  (`pad-away`), and polls `pad/build/<step>` each second while the page is
  shown: *Building…* beside *Play this step*, the playground's frame loaded
  again on each new good build, and a failed build's output in the
  playground's Problems (in `pad-output`, under the line, on a step with
  no playground). On the public site the 404 leaves the page as it is.
- **Measured** on a 2-core Codespace (ticket 2839's notes; 2837's had
  the first, with three sets of features): the first step's build 357 s
  from nothing, each of the other nine 7 to 11 s; all ten 440 s, into
  1.7 GB of target folder; the Codespace open 9 minutes after it was
  made. With the server (ticket 2840's notes, before 2839): `xtask` 125
  s from nothing and about 1.7 GB more, the site seconds, an edit to a
  step's Rust in its page's frame 5 to 8 s.
- **The prebuild** is Nick's, in the repository's settings: this
  container, on `main`, one region, one version, made when the container
  changes. A Codespace made from it opens with every step built.
- `cargo xtask check-devcontainers` (CI's `tickets` job) fails when the
  book's container builds a step that isn't in `site/tutorial/` (a folder
  with a `shuyi.ron`), leaves one out, names one twice or out of order, or
  differs from the root's in its image, its setup (the root's
  `postCreateCommand` up to reading cargo's environment, each script read
  from its container's folder) or its `remoteEnv`; and when two steps
  resolve a crate they build with different features, for Linux or the
  web (`cargo tree` of each step: `cargo metadata`'s `resolve` mixes the
  targets and misses it). A new step goes in `build.sh`'s list there; a
  change to the root's setup goes in both.
  `check-build.sh` fails a step's page that doesn't link the Codespace or
  name its folder. `book-pad`'s tests (its routes, the Rust tabs' reads,
  writes and resets on a fixture repository, the refusals, the watcher and
  the build states, with a fake builder) are `xtask`'s.

## The docs for agents

After `zola build`, and once the API docs are in, `cargo xtask llms`
(`crates/xtask/src/llms.rs`, ticket 2808) writes into the built site, in
the shape of <https://llmstxt.org/>:

- a Markdown twin of each Learn page that isn't a draft, at its URL with
  `index.md` on the end (`/learn/book/quick-start/index.md`): its title,
  a `Source:` line, and its text, each `snippet` shortcode replaced by the
  code it shows, each `install_line` by the install script's one-liner on
  the build's base URL, each `try_it` and `shot` by its pictures as Markdown
  images (a `shot`'s caption a line in italics under it, and a shot not in
  `static/shots/` an error naming the page and the line), each passage marked for a newcomer a blockquote under its
  label and topic (`` > **New to Rust?** `match` ``), and each link made absolute (a `@/` link to a Learn page
  goes to that page's twin). The page's HTML links its twin
  (`templates/base.html`);
- `llms.txt`: [`llms-header.md`](llms-header.md), written by hand, with
  its `install_line` shortcodes expanded the same way, the version and the
  commit, then a line per topic, a line per section whose pages are read
  one at a time, the contract, the change feed, the API, the released
  versions' copies (`fetch-released-docs.sh` takes them from the GitHub
  Releases) and the optional reading. An agent reads it first and whole, so
  its cap is `INDEX_BUDGET_BYTES`, 10 000 bytes;
- `llms/<id>.md`: Learn by topic (ticket 4413,
  [ADR-0292](../docs/adr/0292-the-docs-by-topic.md)), a file for each part
  of [`data/doc-parts.toml`](data/doc-parts.toml), whose header says how a
  part names a page or a page's sections. **A new page of Learn joins a part
  there**, unless `llms-full.txt` leaves it out or only lists it (a step of a
  project, a guide, a how-to page, a problem code, a page for a newcomer), or the tool fails, naming the file. A PR that grows a part, or
  `llms.txt`, past its cap fails, naming what it grew; any other PR and
  `main` are warned (ADR-0291). Shorten its pages, or move a page or a
  section to another part;
- the lists: the twin of a project's own page, the guides', the how-to
  pages' and the problem codes' ends with a line for each of its pages,
  which are in no topic, as each is read on its own;
- `llms/api.md`: each crate's API docs, a line a crate;
- `llms-full.txt`, to download and search, with no cap: every twin but a
  project's (a section whose `_index.md`
  has `extra.project = true`), which teaches people from nothing, a how-to
  page's (`extra.skills = true`), as an agent has the skills themselves,
  and a page
  written whole for a newcomer to programming, to making games or to Rust
  (`extra.newcomer`), nor the passages marked for one: an agent has the
  chapters, the API docs and the steps' sources. It keeps the passages for a
  newcomer to Shuyi. A table with a `New to` column, the glossary's, loses
  the rows whose cell names only those newcomers, and a heading whose
  table lost them all (ticket 2886); a row can't carry a mark, so the
  column is the mark, and a word in it that names no newcomer fails. A section whose `_index.md` has `extra.lookup =
  true`, the problem codes' (`errors.sh` sets it) and the guides'
  (`cargo xtask site-data` sets it, ticket 2895), keeps its own page and
  lists its pages under it, each title linked to its twin, since each is
  read on its own, by name (ADR-0197). Each release attaches its own;
- the contract's schemas, `crates/cli/schemas/`, at
  `/contract/schemas/v<N>/`, with an `index.md`.

Before it, `cargo xtask api-text --out public/api` (`crates/xtask/src/api_text.rs`,
ticket 3413) writes each crate's API as text beside its HTML,
`/api/<crate>.txt`, which `llms/api.md` links: a line per item of its
`cargo-public-api` listing, with its first doc sentence, its doc aliases
and its deprecation from rustdoc's JSON. It needs the `api` job's nightly
and `cargo-public-api` (the consts in `crates/xtask/src/api.rs`), which
pages.yml installs.

After it, `cargo xtask changes` writes the change feed into
`public/changes/` from the live site's feed and the listings
`api-text --plain` wrote (ticket 3455); `llms.txt` links it under
*Changes*, and News links its `atom.xml` (ticket 3460), which pages.yml
checks parses as XML. What it holds:
[`docs/change-feed.md`](../docs/change-feed.md).

Appendix A's table, *Coming from another engine*, is drawn from
[`data/engine-terms.toml`](data/engine-terms.toml) by the `engine_terms`
shortcode: a row per term, and beside the rows the names agents guess
from other engines. Each name it gives an item is that item's
`#[doc(alias)]`, so rustdoc's search finds it. Change the file, never the
page's table; `cargo xtask api-text --check` (CI's `api` job) fails a path
that names no public item, an alias missing from its item or from the
file, and a "none yet" row whose ticket is done.

Change Learn, never a twin: they are written at each build. The twins
follow Zola's URL rule only for names already in slug form, so a Learn
page that sets `slug` or `path`, or a file or folder named other than
lowercase letters, digits and `-`, fails the tool. A shortcode added to
Learn needs its expansion in `llms.rs` in the same PR, or the tool fails
on it. To try it on a local build:

```bash
zola build --output-dir public
cargo xtask llms --public public --base-url http://127.0.0.1:1111/ --commit HEAD
```

## The how-to pages

`cargo xtask site-data` (`crates/xtask/src/how_to.rs`, ticket 2843)
writes `content/learn/how-to/` before Zola runs, never committed: an
`_index.md`, and for each `skills/<name>/SKILL.md` a page `<name>.md`.
Its title is the skill's first `# ` heading, its description the skill's
`description`, and its order the pack's `README.md` list. Its first line
says it is written for a coding agent, and links its source on GitHub; a
link to another skill's `SKILL.md` goes to that skill's page, a link to a
file of the skill (`example.ron`, `references/…`) to the file on GitHub,
and a `{{` or `{%` that opens a shortcode's call (a name, then `(`) is
escaped as Zola escapes one (`{{/*` … `*/}}`); Zola shows any other, a
workflow's `${{ … }}`, as written. The skill is the page's one home: a page
that reads badly is fixed in its skill. The README and `skills/` name the
site's host, so the host check below leaves `content/learn/how-to/` out.

## The search

The box at the end of the menu searches every page of the site: the book,
the problem codes, the how-to pages, and the few pages outside Learn
(ticket 2893). There is no service and no build step.

- **The index.** `config.toml`'s `build_search_index = true` has Zola
  write two files into the build's root: `search_index.en.js`, each
  page's title and whole text with the index over them, and
  `elasticlunr.min.js`, the engine that reads it
  ([elasticlunr.js](http://elasticlunr.com/), MIT, compiled into Zola;
  its license is `static/elasticlunr-LICENSE.txt`, and its row is in
  [`THIRD_PARTY_ASSETS.md`](../THIRD_PARTY_ASSETS.md)). Neither is
  committed. A section or a page is left out of the index with
  `in_search_index = false` in its front matter; none is today.
- **The box.** `base.html` holds it, a `form#site-search` with the
  `hidden` attribute, and every text it shows, as the form's `data-*`.
  `static/search.js` unhides it, so with no JavaScript there is no box.
  No page loads the index: the script loads the engine and the index the
  first time the box is focused, and says so under the box meanwhile.
- **The results.** Every word typed must be in a page, a word in the
  title counts three times a word in the text, and the start of a word
  finds the word. The list shows the best eight, and always the best
  page of each kind: where the best eight leave a kind out, its best
  page takes the place of the last page of a kind listed more than once,
  so a how-to isn't lost under chapters that say the word more often.
  Each has its kind by
  its address (`KINDS` in the script: *Book* under `learn/book/`,
  *Problem code* under `learn/errors/`, *How-to* under `learn/how-to/`,
  *News* under `news/`, *Site* for the rest), and ends with *Search the
  API docs for …*, a link to `/api/shuyi/?search=<the words>`, rustdoc's
  own search, which is there before the index has loaded and when no page
  is found. A new section that should have its own kind adds a line to
  `KINDS` and a `data-kind-<kind>` to the form; `tests/search.mjs` fails a
  kind with no page or no name.
- **The keyboard.** Down and Up move a mark through the list, round its
  ends; Enter opens the marked result, or the first when none is marked;
  Escape shuts the list. The focus stays in the box
  (`aria-activedescendant` names the marked result), and the list shuts
  when the focus leaves the box.
- **The budget.** The box loads the index whole, so `check-build.sh`
  fails a `search_index.en.js` over **4,854,000 bytes**: 1.5 times the
  3,236,113 bytes it measured when the search was added (152 pages, built
  at `https://one.invalid/first/`; about 400 kB as the host sends it,
  gzipped). Every address in the index is whole, so a longer base URL
  makes it bigger. Past the budget, leave a section out, or raise the
  number there and here, saying why.
- **The test.** `node tests/search.mjs <a built site>` loads the built
  index with the built engine and calls the script's own `find`: "quick
  start" lists the quick start first, "SH0001" that problem code's page,
  and "rebinding" the input how-to page, each under its kind.

## The install line

`static/install.sh` and `static/install.ps1` install the prebuilt `shuyi`
of a GitHub Release (ticket 3562), served at the site's root. A page gives
the line that runs them with the `install_line` shortcode,
`{{/* install_line(shell="sh") */}}` or
`{{/* install_line(shell="powershell") */}}`, never with the address: the
shortcode builds it with `get_url`, so a new base URL moves it too. `cargo
xtask llms` and the docs search (`shuyi docs`) expand it, and `cargo xtask
check-install` (`crates/xtask/src/install_lines.rs`) holds it, and every
page that gives the line, to the same lines as the README and the skills.

## The checks

CI's `site` job, on every pull request:

```bash
bash errors.sh
bash copy-playground.sh
bash copy-previews.sh
bash copy-shots.sh
cargo xtask check-book
zola check --skip-external-links
zola check --skip-external-links --drafts
bash check-build.sh
```

then builds the site once more and runs `cargo xtask llms` over it, so a
shortcode left unexpanded, a broken link of the docs for agents, a page in
no topic or a PR that grows a topic past its cap fails before the merge, and runs `node tests/ron-paint.mjs` and
`node tests/search.mjs` over that build ([The playground](#the-playground),
[The search](#the-search)). The API docs aren't built there, so
their files are checked by `pages.yml`; the CI build holds each API link
to a crate of `data/api.toml`, the one list `llms/api.md` and `api-text`
both read, and fails a published `shuyi*` crate with no row there, or a
row naming no crate (ticket 3955).

`cargo xtask check-book` checks the newcomers' marks ([Marking a
passage](#marking-a-passage)), and that each term the book bolds has its
row in the glossary ([The rules](#the-rules)). `zola check` checks the
`@/` links and their anchors. `check-build.sh` fails on a fenced Rust block in the book, on a code block of a project's
that isn't `bash`;
then it builds the site with two base URLs, fails if either output names
the other's or lacks a page, if a step's page doesn't link its `play/` or
follows no chapter, if an old address (`aliases`) doesn't send the reader
on, or if the chapters aren't numbered 1 to the last and the appendices
lettered from A, if a page of the book doesn't load `book-filter.js`, or
one but the front page has no book's contents beside it marking it, or
a passage is marked for an audience the filter's `AUDIENCES` or
`style.css` doesn't have, and fails if
a page loads anything from another host, if a code block's language is
unknown, or if a page with a Rust block has no `z-keyword`, which is
highlighting turned off, or if an example's preview isn't in the build as
the example has it, or isn't in its card, or if an example's shot isn't
in the build as the example has it, or a page that shows one has no
picture of it with alt text, or if the draft example post is in the
build or the template post is a page, or if the search's index is
missing or over its budget, or a page doesn't load `search.js` or has no
hidden search box ([The search](#the-search)); built once more with `--drafts`, it
fails unless the example is on News, in the feed, on its tag's page and in
its tag's feed. The `test` job builds and
tests `snippets/`.
`cargo xtask check-links` reads `content/` like the rest of the
repository's Markdown, and leaves the `@/` links to Zola.
