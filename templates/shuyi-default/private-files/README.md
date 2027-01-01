## The private files

The game's writing, art and sounds are in a private repository,
{{private_url}}, and never in this one. With access to it:

```
cargo shuyi private-assets       # check it out into private/, at the pinned commits
cargo shuyi private-assets --add # pin the private branch you pushed, in private.d/<branch>.rev
```

The build lays `private/files/` over `crates/game/files/` whenever the
checkout is there; without it, the game builds and runs on its public
files. A release ships the private files inside the program, or in its
pack: so a tag's release is a draft unless you publish it (README's
*Releasing*), and the packages pass between its jobs sealed with
`PRIVATE_ASSETS_KEY`, so this public repository's artifacts never hold
them readable.
