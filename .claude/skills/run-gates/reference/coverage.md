# Coverage and SonarCloud

Not a local gate. CI's `coverage` job runs `cargo llvm-cov` without
`shuyi-app` and the SonarCloud scan (ADR-0017). Findings come back as
`sonar` GitHub issues (the `sonar-fix` skill), not as a failing check.

xtask's tests run in `xtask-tests` on every push, never in `coverage`'s
run (ADR-0243), so that job's Linux leg measures them itself, with `cargo
llvm-cov nextest -p xtask`, and uploads `xtask.lcov`; the scan reads it
beside `lcov.info` (ticket 4240). A failed or missing leg leaves the scan
without xtask's coverage, as a failed `web-render` leaves it without the
JS's.

The web shell's own JS (`crates/cli/web/*.js`) is measured too (ticket
3598): the `web-render` job runs its tests in headless Chromium,
`check.py js-tests crates/cli/web`, and boots the examples with
`--coverage`, and the `coverage` job's scan reads the lcov file they write
(`target/web-check/js-coverage.lcov`). A change to a plugin gets cases in
`tools/web-check/js-tests/index.html`, or Sonar counts its new lines as
uncovered. To run them by hand, with the checker's venv
(`crates/cli/web/README.md`, *Checked in CI*):

```bash
.venv/bin/python tools/web-check/check.py js-tests crates/cli/web
```

Never leave a file of ours out with `sonar.coverage.exclusions`: only the
vendored `mq_js_bundle.js` and `sapp_jsutils.js` are.

## Scanners

CI also measures coverage, scans with SonarCloud, audits the workflows
with zizmor (in `lint`) and the code with CodeQL. A zizmor finding wrong
here goes in `.github/zizmor.yml`, with why. A Sonar finding is argued
with in `tools/sonar-triage/policy.jsonc`, never with `// NOSONAR` or
`#[allow]` (the `sonar-triage` skill).
