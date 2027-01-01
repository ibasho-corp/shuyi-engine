# A profile's file, in `ProfilesScreen`

One case of `shuyi-screen`'s *A file the player keeps*.

`ProfilesScreen` does this for a profile, each part opt-in:
`.exporting("my-game")` (a file `my-game-<name>-<n>.ron`; `.stamped_by`
for the game's `Made`), `.importing(open)` (pushes the game's own import
screen, which names the new profile with `storage::export::name_in` and
`unique_name`) and `.with_place()` (the saves' folder, and opening it).
Map actions of your `ActionSet` to `UiAction::Export`, `Import` and
`OpenFolder` (by hand: `action_set!` gives your own actions no `ui`), add
the `profile.help.export`, `.import`, `.open_folder`, `profile.place` and
`profile.message.{downloaded,written,export_failed}` texts, and in the
system hook hand `SystemEvent::FileOffered`'s answer to
`game.screen_mut::<ProfilesScreen<_>>()`'s `heard`.
