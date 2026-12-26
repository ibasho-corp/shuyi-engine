# Kept fuzz inputs of lockstep's messages

Bytes the fuzz job's `net_messages` target (`.github/workflows/fuzz.yml`,
ticket 1140, ADR-0172) once crashed lockstep with, kept after the fix so
the crash can't come back. Each is decoded as a message of two commands
and read by a session of tic-tac-toe as its peer sent it, through
`shuyi_net::fuzz::messages`, twice.

`cargo test -p shuyi-net --test fuzz` replays every file here on stable,
everywhere `cargo test --workspace` runs; the fuzz job also starts from
them.

A file is the input as the job uploaded it, minimized with `cargo fuzz
tmin` when that works. Name it in lowercase words joined by `-`, after the
bug ticket that fixed it (`2391-a-panic-in-a-map-index`), with no
extension. The folder started with three: `hello`, a handshake that
passes; `turn-out-of-turn`, a turn of the seat whose turn it isn't; and
`deep-nesting`, a command nested past the form's limit of 128 levels.
All three were written again in the binary form when it replaced RON
(ticket 2644, ADR-0218), and `the_first_kept_inputs_are_what_the_folder_says`
holds them to what this says.
