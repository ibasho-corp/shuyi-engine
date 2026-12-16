# Setting up a machine

`SKILL.md`'s *Environment facts* say what Nick's machine is; this file
says how to set one up.

- Install MSYS2 with `winget install -e --id MSYS2.MSYS2`, then its
  compiler and linker with `pacman -S mingw-w64-x86_64-gcc
  mingw-w64-x86_64-lld`: the engine links the Windows GNU target with lld
  (`.cargo/config.toml`, ticket 3980), and `shuyi doctor` says when it is
  missing.
- `cargo-binstall` doesn't build there, hence `cargo install --locked`.
- On Linux, in a dev container or in a cloud agent's container, `bash
  scripts/setup-linux.sh` installs the C linker, `pkg-config`, the system
  libraries and the pinned Rust, and sets the hooks, unless the clone has
  its own, which it keeps and names (with a warning that its pre-push guard
  then doesn't run); `shuyi doctor` checks the same list.
- Set git's hooks once per clone, and build the pinned Shuyi Crew with
  `cargo xtask crew` ([`hooks.md`](hooks.md),
  [`docs/crew-pins.md`](../../../../docs/crew-pins.md)).
