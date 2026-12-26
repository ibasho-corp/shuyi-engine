---
id: "2807"
title: "A custom domain for the website, shuyi.dev, and the links follow the repositories to ibasho-corp"
type: infra
milestone: "Engine: public"
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["2801", "2808", "2812"]
nick_input: setup
completed: 2026-11-30
---

# 2807 — A custom domain for the website, and the links follow the repositories

> Was **Parked** (Nick, 2026-10-20: "probably hosted on github pages to
> start and can use custom domain later"). Unparked by Nick's decision of
> 2026-11-30 (`docs/decisions.md`, *the engine moves to Ibasho's
> organization and stays Nick's*): the website moves to `shuyi.dev`, his
> own domain.

## Context

2801 builds the site with `base_url` passed in by the build, so the
site itself moves by changing one value. A few places outside the site
name its address too: the README, CI's site check, the install lines
(`crates/xtask/src/install_lines.rs`), the book notes in `crates/ui`'s
diagnostics, the skill pack, and 2812's `ENGINE_SITE`, which new games'
`AGENTS.md` links.

On 2026-11-30 Nick moved this repository, the game's and the research
repository from his account `Zafnok` into Ibasho Corp.'s organization
`ibasho-corp`, for Actions' concurrency (same decision). The Pages
address `zafnok.github.io/shuyi-engine` stopped serving with the move,
because Pages addresses don't redirect, so the domain could no longer
wait. The repositories' own links redirect, but the SonarCloud project
moved to a new organization and key, and a link that names the old
owner breaks as soon as anyone makes a repository of that name there.
Both changes touch the same lines, so they are one PR.

## Nick input

**Setup** (done by Nick on 2026-11-30, in the org move walkthrough):

1. `shuyi.dev` is his, at Namecheap.
2. Its four apex `A` records point at GitHub Pages
   (185.199.108.153, .109, .110 and .111).
3. The repository's Pages settings have the custom domain, with
   "Enforce HTTPS".
4. Still his, after this PR: verify `shuyi.dev` on the `ibasho-corp`
   organization (org Settings, Pages, Add a domain, then the TXT record
   at Namecheap), and if he wants `www`, a `CNAME` for `www` to
   `ibasho-corp.github.io`.
5. SonarCloud: the organization `ibasho-corp` with the project
   `ibasho-corp_shuyi-engine`, Automatic Analysis off.

## Scope

**In:**
- `ci.yml`'s site check passes `https://shuyi.dev/` as `BASE_URL`.
  `pages.yml` already reads the address from the Pages API, so it
  needs no change.
- `ENGINE_SITE` (`crates/cli/src/contract/new.rs`), the install lines
  (`crates/xtask/src/install_lines.rs`: `SITE`, `SH`, `PS`), the book
  notes of `crates/ui`'s diagnostics, the README, the skill pack and the
  book name `https://shuyi.dev`.
- Every link to `github.com/Zafnok/<repo>` for `shuyi-engine`,
  `shuyi-engine-research`, `visions-of-shuyi` and `shuyi-doom` names
  `ibasho-corp` instead: `Cargo.toml`'s `repository`,
  `.claude-plugin/marketplace.json`, `crates/xtask` (`tickets.rs`,
  `llms.rs`, `guides.rs`, `changelog.rs`, `pins.rs`), the template's
  workflows, the docs, the skills and the open tickets; their snapshots
  follow.
- SonarCloud: `sonar-project.properties` and
  `tools/sonar-triage/sonar-triage.ps1` use organization `ibasho-corp`
  and key `ibasho-corp_shuyi-engine`; ADR-0017 says so.
- `site/check-build.sh`'s host check fails on `shuyi.dev` as well as the
  Pages addresses, and ADR-0048 §4 says so.

**Out (do not do):**
- touching Nick's registrar account, or email on the domain;
- the README's *Who owns it* (3588);
- `Zafnok` where it names Nick's own account, not a repository's owner:
  the crates' owner on crates.io, the marketplace's owner, the site's
  author, GitHub Sponsors, the old SonarCloud organization;
- the example apps' ids (`io.github.zafnok.shuyi-engine.*`): they are
  ids, not addresses, and changing them changes the examples' records;
- `tickets/done/` and `docs/decisions.md`, which record what was true
  when they were written (their links redirect).

## Implementation steps

1. Replace `zafnok.github.io/shuyi-engine` with `shuyi.dev`, and
   `Zafnok/<repo>` with `ibasho-corp/<repo>`, outside the Out list.
2. Move SonarCloud's organization and key.
3. Point the site's host check and ADR-0048 at the new host.
4. Update the snapshots and the tests that name the old addresses.

## Acceptance criteria

- [x] No file outside the Out list names `zafnok.github.io` or a
      repository under `Zafnok`.
- [x] `ci.yml`'s `BASE_URL`, `ENGINE_SITE` and the install lines name
      `https://shuyi.dev`.
- [x] A game made by `shuyi new` on the engine's `main` links
      `https://shuyi.dev/llms.txt` in its `AGENTS.md` (2812's tests).
- [x] SonarCloud's organization is `ibasho-corp`, key
      `ibasho-corp_shuyi-engine`.
- [ ] The site loads over HTTPS at the domain (not done: dropped,
      Pages deploys it from `main`, so it shows only after the merge).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The 2801 base-URL test, with the domain.
- 2812's `new.rs` unit tests of `{{engine.docs}}`, with the domain.

## Completion notes

Done as one PR with the repositories' move to `ibasho-corp`, which
Nick made the same day, because both change the same lines. The scope
above was rewritten from the parked ticket's to say so (deviation).

- `pages.yml` was left alone: it reads the address from the Pages API,
  as ADR-0048 planned, so the custom domain changed it already.
- `docs/continuity.md` doesn't exist yet; 2849 or 2016 writes its row
  for the domain, as the old scope said.
- The old Pages address does not redirect: GitHub serves a user's Pages
  site at `zafnok.github.io`, and the repository is no longer his. Old
  links to it 404 (this is why the PR couldn't wait).

Behaviour: shuyi-cli: a new game's `AGENTS.md` links the engine's docs at `https://shuyi.dev` (`ENGINE_SITE`), and the template's workflows call `ibasho-corp/shuyi-engine/.github/workflows/…`.
Behaviour: shuyi-ui: the diagnostics' notes link the book at `https://shuyi.dev/learn/book/…`.
Game: nothing to adopt, the game's own rename PR `ibasho-corp/visions-of-shuyi#948` moved its links to `ibasho-corp`.
Book: none, the book's links are made from the base URL.
Skills: none, only addresses changed: the skill pack and the template name the new site and owner, and no schema, format or problem code changed.
Site: none, `site/README.md` names no address: the build takes it from the Pages API, and `llms.rs` changed only its repository links.
Follow-ups: none
