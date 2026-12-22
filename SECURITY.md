# Security

## Supported versions

Only the latest 0.x release gets security fixes. Older releases get none:
move to the latest one. Until the first release, that means `main`.

## Reporting a vulnerability

Report it privately: open this repository's
[Security tab](https://github.com/ibasho-corp/shuyi-engine/security) and
choose **Report a vulnerability**. Please don't open a public issue or
pull request for it.

Say which version or commit you used, what a hostile file or message can
do, and how to make it happen. A small file that shows it helps most.

Answers are best effort, with no promised time.

## What counts, and what happens next

The engine treats some files as hostile and makes promises about them:
[Untrusted files](docs/formats.md#untrusted-files) lists both. A file that
breaks one of those promises is a vulnerability.

A fix is made in private, then released as a new version of every crate
with a public advisory
([ADR-0244](docs/adr/0244-security-releases.md)).
