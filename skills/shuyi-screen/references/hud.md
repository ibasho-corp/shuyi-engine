# The HUD over the play

`use shuyi::prelude::hud::*;` has the elements a stage shows over its
play. The stage's screen keeps them as fields, tells them what changed,
and paints their views after the map, each pinned to a corner or an edge:

```rust
// In the screen: `health: HudBar`, `coins: Counter`, `toasts: Toasts`.
self.health.set(state.hp, self.steps);
self.coins.set(state.coins, self.steps);
// When something happens:
self.toasts.push(Toast::new(Label::key("toast.saved")), self.steps);

// In `draw`, after the play:
let now = self.steps;
hud::paint(ctx, buf, Anchor::TopLeft, (1, 1), &self.health.view(ctx, now));
hud::paint(ctx, buf, Anchor::TopRight, (1, 1), &self.coins.view(ctx, now));
hud::paint(ctx, buf, Anchor::Right, (1, 0), &self.toasts.view(ctx, now));
let open = Prompt::new(Action::Confirm, Label::key("prompt.open"));
hud::paint(ctx, buf, Anchor::Bottom, (0, 2), &open.view(ctx));
```

| Element | What it shows |
| ------- | ------------- |
| `HudBar::new(max)` | A value: `with_width`, `with_segments` (pieces), `colored(role)`. What `set` takes off stays a moment, then drains |
| `BossBar::new(name, bar)` | A bar in a box, with a name on it |
| `Counter::new(HudIcon::new('♥'), 3)` | An icon and a number, lit for a moment when `set` changes it |
| `SlotStrip::new(slots).with_selected(i)` | A box a `Slot`; `slot.cooling(left, of)` shades it, `Slot::EMPTY` is a gap |
| `ObjectiveLine::new(text)` | What to do now; `done` changes its mark |
| `Prompt::new(action, text)` | The player's own key for the action, then the text. Never write the key |
| `Toasts::new()` | Messages that go by themselves: `with_most(3)` at once, the rest wait their turn. `Toast::new(text)`, `.with_icon`, `.lasting(steps)` |

- **Time is steps:** a `u32` the screen adds one to in each fixed step,
  the same one for `set`, `push` and `view`. Call
  `toasts.drop_finished(now)` in the step too. With reduced motion on,
  nothing slides or fades.
- **An offset counts inward** from the anchor: `(1, 1)` at
  `Anchor::BottomRight` is one cell left and one up.
- **In the scene:** each view serializes. `BasicTools::with_scene` gets
  the screen alone, so make the views in `update`, keep them in a field
  that `draw` paints, and give that field as scene data: a test or
  `cargo shuyi scene` then reads `health.value`, not the cells.
- **In the game's pictures:** have `GameData::nine_slice` answer
  `"hud_track"` and `"hud_fill"` (drawn white: the bar's color tints it)
  for the bars, and `"panel"` and `"focus"` for the boxes. An icon's is
  `HudIcon::new('♥').with_picture(picture)`, its letter kept for a black
  and white screen, which shows no picture.
