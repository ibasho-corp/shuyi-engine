+++
title = "The frame and skins"
description = "A screen says what it shows as plain data, and a skin paints it; tests read the data."
weight = 20

[extra]
part = "chapters"
chapter = 2
+++

{% newcomer(to="shuyi", topic="why the look is kept apart") %}
What's on the screen and how it looks are two different questions. "The second plot
has a sprout in it" is one. "A sprout is a green triangle" is another.

If one piece of code answers both, you can't change the look without risking the game,
and a test of the game breaks whenever a color changes.
{% end %}

**Graphics are a skin.** A screen says *what* it shows, as plain data called its
**view**, and a **skin** says *how* that looks. Glyph art, pixel art and bought sprite
packs swap without touching the rules, and a test of what happened never breaks over a
color.

The rules' **state** (everything that's true now) gives the **view**, and the **skin**
paints the view into the **frame**.

{{ try_it(name="book-garden") }}

## The view

The garden's view is built from the rules' state and the game's text, and nothing else:

{{ snippet(file="src/frame.rs", anchor="view") }}

It names no glyph, no color and no position: those are the skin's.

{% newcomer(to="rust", topic="an enum and `usize`") %}
`enum Plot` is one of a fixed list, `Soil` or `Sprout`. `usize` is a whole
number, never negative, of the kind used to count a list's items.
{% end %}

{% newcomer(to="rust", topic="an iterator chain") %}
`plots.map(|&grows| ...).collect()` is an
[iterator chain](@/learn/book/box-pusher/03-walk.md#the-rules): go through each plot, turn
each into a `Plot`, and gather them into a list. `|&grows|` is a small nameless
function whose one argument is `grows`, and the `&` takes the value out of the
reference it comes as. In Rust, `if` gives back a value, so `if grows { Plot::Sprout }
else { Plot::Soil }` is one `Plot`.
{% end %}

{% newcomer(to="rust", topic="`match` on an `Option`") %}
`match garden.outcome()` opens an `Option`: `None` while the game goes on, or
`Some(...)` with how it ended. It picks which line of text to show.
{% end %}

## The frame

Every screen draws into one **frame**, the picture the player sees. Its first layer is
a **console**, a grid of **cells** like an old terminal, each holding one **glyph** (a
character) with its colors. That grid is a `GlyphBuffer`, 48 × 24 cells of 8 × 16
pixels on the short path (`BASIC_CONSOLE`), or what a game sets with
`BasicGame::console`. Over and under the cells go pictures from the game's images
(sprites, tiles, a backdrop), each with a layer that says what it covers. A backdrop
shows another frame through see-through cells, at a whole zoom or at
`BackdropScale::Half`, a whole frame in a window half its size.

A glyph skin paints cells: `fill_rect`, `draw_box`, `print` (which returns how many
cells it used), `set`, and the prelude's `print_centered`. Colors come from the palette
by name, never as numbers: `ctx.palette.engine(EngineColor::Text)` for the engine's own
roles, and `ctx.palette.lookup(name)` for one of the game's, from `files/palette.ron`:

{{ snippet(file="files/palette.ron", anchor="own", language="ron") }}

A box with a title in its top border is a **panel**: `buf.panel(rect, &look, Some("Shop"))`
clears the cells, draws the border and sets the title. Its `PanelLook` draws box-drawing
lines by default; `with_frame` draws the border from a picture cut in **nine slices**
(a nine-patch: corners kept, edges and middle stretched or repeated), and `with_plate` puts a picture
behind the title. With `PanelFrame::with_outset` the frame reaches a few pixels past the
panel, so wide corners keep off the text. A panel at the buffer's edge keeps its corners
whole, its outset cut there; one partly off the buffer (a window sliding in) keeps its
frame's full size, cut by the edge. `buf.nine_slice` lays the same slices over any
rectangle of pixels, and `buf.tiled` repeats a picture over one, from an origin that may
scroll, drawing only the tiles on the screen.

{{ snippet(file="src/frame.rs", anchor="tiles") }}

The engine's own boxes (the options, key bindings, profiles and layout picker screens,
the dialogue text box, the question and name entry widgets and the menu) ask the game
how to look: `GameData::panel_look(kind, look)` gets the box (a `PanelKind`) and the
look the engine built, and gives back the look to draw: `look.with_frame(..)` frames the
options in your picture, and a `TitlePlate` on `PanelKind::TextBox` puts the speaker's
name on a plate. To follow a setting, keep it in `apply_settings`. By default each box
is framed in a picture the game names: `GameData::nine_slice(name)` answers `"panel"`
for single-lined boxes and `"focus"` for double-lined ones (a question, the name boxes),
which wear `"panel"` when there is no `"focus"`; a game that names none keeps the lines.
A plate on the options' title stays on the screen: the panel, rising as its rows grow,
stops while the plate's top is still inside the buffer, and its rows scroll. For a frame
drawn at one and a half times its picture, use `NineSlice::with_half_step(true)`: each
picture pixel is a whole number of screen pixels at every window scale (3 at scale 2,
4 at scale 3), and the frame still meets its panel's edge.

The game may paint the focused row of those boxes too. Each engine skin paints it as a
bar of cells, then hands it to `GameData::focus_row(ctx, buf, row)`: a `FocusRow` with
its box's `kind`, its `cells`, the box's `bg` and whether it is `enabled`. Put a picture
behind it with `buf.nine_slice`, a pointer beside it with `buf.add_sprite`, or recolour
its cells; the hook gets the whole `Ctx`, so the look can follow settings, graphics tier
and clock. By default it paints nothing. A menu the game paints itself with
`menu::glyph::paint_with` is not handed over.

Three more helpers serve your skin. `Rect::centered_in(outer, w, h)` places a `w` by `h`
box in the middle of another (a question in `buf.bounds()`).
`buf.bar_label(x, y, label, fg, bar)` prints a focused list row as a bar, with a space
on each side. `widgets::list::window_for(heights, focus, room, scroll, 0)` gives the
rows a box can show with the focused one in view, with no `ListCursor` to keep.

{% newcomer(to="programming", topic="a hex color") %}
A color like `#7ad07a` is three pairs of digits in base 16, for how much red, green and
blue it has, from `00` to `ff`.
{% end %}

### What is drawn in front

Inside its layer, a sprite, rectangle or painted picture is drawn by its **sort key**
(`SortKey`): `z`, a band, then `y`, its foot's row, then `order`. Lower is behind; equal
keys keep the order added. The bands are `SortKey::GROUND` (0, the default), `UNITS`
(100), `EFFECTS` (200) and `UI` (300), with room between (`SortKey::band(150)`).

Key each unit `sprite.with_sort(SortKey::UNITS).sorted_by_foot()` (an `atlas::sprite` too)
and add them in any order: the lower on screen is in front. An `Over` bar beside units goes
in `EFFECTS`; the engine's cursor, threat tints and key caps' arrows are in `UI`. Debug
shapes stay on top, and on a one-bit screen a rectangle that flips pixels is drawn after
every `Over` item. A snapshot shows a key that isn't the default as ` sort=z,y,order`.

The game sorts the frame once, after your screens draw. A buffer you draw yourself calls
`buf.seal()` before `buf.items()`.

A unit's hit area takes its key, `Hit::new(rect, widget, n).drawn_as(layer, unit.sort)`
added with `buf.add_hit`, so a click picks the unit in front. Equal keys keep the order
recorded: record each hit just after its unit. An area of no sprite (a menu's row) is
over everything recorded before it.

### A picture that moves

A clip (`AnimationClip`, in `shuyi::prelude`) is frames of a picture, each shown for some
milliseconds. `frame_at(&clip, elapsed_ms)` gives the rectangle shown at a time, worked
out from that time alone: keep `ctx.clock_ms()`, the game's clock in whole milliseconds,
when the clip starts, and pass the difference. Every rectangle of a picture is an
`ImageRect` (a clip's frame, a tile, a font's glyph), and `Rect::from` makes it a
sprite's `src`: `Sprite::new(image, Rect::from(*shown), dest, Layer::Under)`. On a grid
map the sprite skin's `with_motion` gives the ground a `TileMotion`, still pictures that
play a clip instead, on the scene's `clock_ms`. The `shuyi-animate` skill has the file
of clips and the rest.

### Light and masks

`Blend::Add` lights what is under an item, `Blend::Multiply` darkens it, and
`Paint::Tinted(color)` colours a white picture:

{{ snippet(file="src/frame.rs", anchor="tint") }}

A buffer has four masks (`MaskId`): a sprite `masked(Masking::Marks(id))` sets
the mask wherever it shows, and a later one is drawn only `Inside(id)`, or only on its
`Edge(id, width)`, the mask's pixels with one `width` pixels away that it lacks. Water
made of many overlapping tiles keeps its glint inside and its foam on its shore:

{{ snippet(file="src/frame.rs", anchor="mask") }}

A one-bit screen draws nothing a mask holds.

## The skin

The garden's skin is one function of its view:

{{ snippet(file="src/frame.rs", anchor="skin") }}

{% newcomer(to="rust", topic="a tuple") %}
`fg` and `bg` are the cell's foreground and background colors. `let
(glyph, fg) = match plot { ... }` takes a pair apart: each arm gives back a glyph and
a color, side by side, as a **tuple**, and this names both.
{% end %}

{% newcomer(to="rust", topic="a range, `step_by` and `zip`") %}
`(left..).step_by(4)` counts up from `left` in fours, forever, and `.zip(&view.plots)`
pairs each number with a plot, stopping when the plots run out. So `x` and `plot` go
along together. `..` makes a **range**.
{% end %}

{% newcomer(to="rust", topic="`i32`, `usize` and `try_from`") %}
The cell positions are `i32`, which may go negative, as something can be drawn partly
off the screen. A list's length is a `usize`. Rust won't mix number types without
being told, so `i32::try_from(view.at)` converts, and `unwrap_or(0)` says what to use
if it can't.
{% end %}

There isn't a single fractional number here: cells are counted, and everything lands
on the same place on every machine.

A screen's `draw` builds the view and hands it to the skin. Since the view says nothing
of how it looks, changing the look changes one line of the skin:

{{ try_it(name="book-skin-glyph") }}

Nothing else in the game knows. And a color doesn't need code at all:

{{ try_it(name="book-sprout-blue") }}

A second skin of the same view (sprites, or a one-bit look for a handheld) is a second
function, picked by a setting. The grid kit's map (`shuyi::prelude::grid`) works this
way: a **scene** of the visible tiles, painted by a glyph skin or a sprite skin, with
the game's units by its own painter. Hello, Grid has both, switched in its options:

<div class="figure-pair">

{{ shot(example="hello-grid", name="stage", alt="Hello, Grid's stage in glyphs: walls drawn as shaded blocks, the floor as dots, the goal as square brackets in the top right, your piece as an at sign and the foe as an ampersand", caption="The glyph skin") }}

{{ shot(example="hello-grid", name="tiles", alt="The same stage in tiles: each wall and floor cell a square picture from the tileset, the goal, your piece and the foe in the same cells as in glyphs", caption="The sprite skin") }}

</div>

The kit's skins also mark what a map says without a painter of yours. When the map is
bigger than the view, set the scene's `more` (`MapEdges::of_view`): a `GlyphStyle`
with `with_edges` puts an arrow on the middle tile of each such side, steady, fading or
blinking, and a sprite skin's `with_edge_marks` paints your own pictures there. A style
with `with_outline` draws a line round the ranges you name, so what stands on them stays
readable; give the style `RangeLook::Fill` and list them in its `skip` to drop the fill.

Units whose pictures are taller than a tile are painted by `grid::pieces`. In your
`UnitPainter`, make a `PieceLook` of each (its tile, its picture, how far it has walked to
the next tile, an outline, a fall, a flash) and call `pieces::paint(grid, &looks, buf,
PieceOptions::new())`. Each stands with its feet on its tile, its head over the tile above
but never over a unit standing there (`with_clip(false)` lets it). Pieces are keyed in
`UNITS` by their feet's row, so give a health bar over them `SortKey::EFFECTS`.

The sprite skin paints the ground from a tileset's terrain tiles: a picture for each
terrain, and layers over them (a shore round a pond, a bridge that turns to cross the
water) picked from the tiles around, so a map names only its terrain. A game writes them
in a `terrain-tiles` file, reads it with `TerrainTilesRon`, and makes the skin's tiles
with `TerrainTilesDef::resolve` once its pictures and terrains are known. The formats
page lists [what the file is checked
for](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#the-built-in-formats).

A shore is 15 pictures, one for each way the four tiles round a point can be water or not.
A game may draw them, or make them from the water's one tile with a tool it opts into:
`shuyi-cli`'s `corners` feature, on in the game's tools. A recipe beside the tile,
`water.corners.ron`, says which tile and where the sheet goes, with an optional wobble
(a wavy edge from a seed) and rim (foam along it):

```ron
(
    make: Generated(
        tile: (image: "tiles/terrain.png", at: (24, 0), size: (24, 24)),
        wobble: Some((strength: 30, cells: 4, seed: 7)),
        rim: Some((colour: "#E8F4FF", width: 2, side: Outside)),
    ),
    out: "tiles/water-corners.png",
)
```

`cargo shuyi corners files-src/water.corners.ron` writes the sheet, a PNG of 8 × 2
pictures drawn as a hand-drawn one is. The corners sit round the point, so their edges
come out rounded and meet without a seam. The tileset's corner layer names the sheet as
its own image, `image: "tiles/water-corners.png"`, its 15 pictures the sheet's cells
(`shuyi::assets::corners::sheet_layer` in code), so nothing is pasted into the tileset's
picture. A test keeps the sheet equal to its recipe: `shuyi_cli::corners::check` fails
naming the file and the command that remakes it. Or make the sheet once, touch it up by
hand and drop the recipe.

A shore drawn by hand needs only 5 of the 15: one corner of water, two side by side, two
across, three, and all four. The other 10 are their quarter turns. A recipe of
`make: Rotated(image: "tiles/shore.png", size: (16, 16), pieces: [(0, 0), (16, 0), (32, 0),
(48, 0), (64, 0)])` names the 5 square pieces in that order, and the same command turns
them into the sheet (`shuyi::assets::corners::rotated` in code). The turns are baked into the
sheet, so the painter draws it as any other.

A bought kit has the 15 pictures already, laid out its own way, and a recipe cuts them into
the same sheet. A Tiled tileset whose terrains, or a Wang set of corners, tag each tile's
corners: `make: Tiled(tsx: "tiles/farm.tsx", terrain: "soil", outside: Some("grass"))`
takes each mix's tile of soil on grass (`pick: 1` the second, where a mix has more than one),
from older Tiled's `terrain` tags or newer Tiled's Wang tiles alike. `shuyi::assets::tiled_tileset::parse` reads their animations. A patch of 3 × 3 tiles,
the blob's outside corners, edges and middle, with its four inside corners as a hole of 2 × 2
tiles beside it: `make: Patch(image: "tiles/cliffs.png", origin: (0, 48), size: (16, 16))`
(`inside: Some([...])`, their four top-lefts, when they are elsewhere). A kit of quarter
tiles, each picture joined from four the RPG Maker way: `make: Quarters(image:
"tiles/water.png", origin: (0, 0), size: (32, 32), layout: RpgMaker)`, or `layout:
Cells(...)` for a kit laid out otherwise. A terrain, a mix or a tile the kit doesn't have
fails naming the recipe's line and the file.

What no terrain says, a lamp at a gate, a map places by hand in its file:
`look: (props: { (19, 5): "lamp" })`. The tileset's look says what each name is drawn as
(`Look::props`); a `terrain-tiles` file writes it in the look's `props`, a cell of the
image and a size in pixels: `props: { "lamp": (at: (4, 0), size: (16, 32)) }`. The sprite
skin stands it on its tile, a taller one reaching up. The rules never see it, and the
glyph skin draws none. `grid_map::check_looks` reports an unknown light or prop name at
its place in the map's header.

A person's faces in a talk, or a card's front and back, are a **picture set**: a file for
each id that names its pictures, `( id: "ana", pictures: { "happy": "ana/smile.png" } )`,
read with `PictureSetRon`. The game gives the format the names every set must have and the
largest a picture may be (`PictureRules`), and makes the set it draws from with
`PictureSetDef::resolve` once its images are known. Whether an id has a picture of a name,
which a dialogue check asks of each expression a script shows, is `name_problem`.

## A picture the skin paints

Some pictures can't be made before the game runs: a video's frames, an
old console's screen in an emulator, a minimap of what the player has
seen, a moving plasma. A skin paints the **pixels** (the dots) of such a
picture itself, as a `Painted` picture, and places it in the frame like
any other:

{{ snippet(file="src/frame.rs", anchor="plasma") }}

The frame keeps its pictures between frames, by name. Each has a *revision*, a count
that goes up whenever its pixels are written, and the window sends a picture to the
graphics card again only when its revision moved. `update` puts a picture in only if it differs,
so a plasma painted afresh every frame costs nothing when it didn't change.

{% newcomer(to="rust", topic="chunks, `zip` and `abs_diff`") %}
`as_chunks_mut::<4>()` cuts the pixels' bytes into groups of
four, red, green, blue and how solid the pixel is (255 is fully), and
`.0` takes the whole groups. `.chunks_mut(64)` cuts those into rows of
64 pixels, and `(0u32..).zip(rows)` numbers the rows, so `py` is a
pixel's row; the inner loop numbers each row's pixels, its column `px`.
`abs_diff` is how far apart two numbers are, never negative.
{% end %}

A picture comes in three kinds: `Painted::rgba` (four bytes a pixel, as
here), `Painted::indexed` (a byte a pixel and a palette of up to 256
colors, so changing a color changes every pixel of it at once) and
`Painted::one_bit` (black and white). It's drawn without smoothing, at any
size, and on a black-and-white display a colored picture is turned to a
pattern of black and white dots as it's drawn. The test reads the
picture's revision, not its pixels:

{{ snippet(file="src/frame.rs", anchor="test_plasma") }}

A picture that is costly to paint gets a *tag*, a few bytes that say what it was made
from. `tagged_or_insert_with` gives back the frame's picture when its tag is the one you
ask for, and only otherwise runs your code to paint a new one. A minimap's tag is the
level and the rooms seen:

{{ snippet(file="src/frame.rs", anchor="minimap") }}

The tag isn't drawn, a snapshot doesn't show it, and it goes with the
picture wherever a frame is copied. Put in it everything the picture
depends on, as bytes and not a hash of them: two inputs with one hash
would leave an old picture on screen. The test reads the revision and
the tag:

{{ snippet(file="src/frame.rs", anchor="test_minimap") }}

A **sprite atlas** is many small pictures packed onto a few big ones, its
*pages*, so the graphics card holds one picture for many sprites. A file
`atlas.ron` beside your sprites packs every picture of their folder as the
game loads (`(from: "sprites/", page_size: 1024, padding: 1)`). Its pages
go in the frame as painted pictures with `shuyi::ui::frame::atlas::show`,
and `atlas::sprite` places one of its sprites. A picture made while the
game runs (a player's avatar) goes in with `atlas::insert`: it finds free
space on a page, or starts a new one, and only that page is sent to the
graphics card again.

A game with many made-up people (villagers, monsters in colour variants) can build each
one's picture from **parts**: heads, eyes, hair and hats drawn once in grey, where each
grey that matters is a *key* (this one is skin, that one hair). It needs `shuyi-ui`'s
`parts` feature. A **part set** file says the slots in drawing order, the keys, the
colours each may take, the parts and the *kinds* (a people, a species) that roll them; a
kind with a `base` changes only what it names. The rules keep a person's seed and kind,
never their picture: the skin calls `set.appearance(kind, seed, worn)` and paints it
with `frame::parts::paint` into a `Painted` picture of the set's size, again only when
the person changes. The same seed always gives the same face on every machine, and each
slot rolls on its own, so a mod that adds earrings leaves a saved game's other faces
alone. The formats page has [the whole
file](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#part-sets-the-parts-feature).

## Text off the grid

Cells hold one glyph each, all the same width. A title, a speech
bubble or a button's label often wants more: letters of their own
widths, placed anywhere in pixels. That is
a **text run**: a string in a *proportional font*, drawn into the frame
with `GlyphBuffer::add_text`. A `TextStyle` says how, its font and
colour, its alignment in a width, where it wraps, an outline and a
shadow:

{{ snippet(file="src/frame.rs", anchor="text_run") }}

A font is named by its **id**, as a picture is by its path. The game
loads its fonts once into a `FontTable` (chapter 3 says from which
files) and hands it to its screens with `GameData::fonts`, and a style
holds the id, never the font. `FontTable::insert_cells` makes the cell font a
text font too.

A title font without accents draws the `é` of `Café` from another after
`fonts.set_fallbacks(title, &[accents])`. A character none of them has is
a `?`, listed in the run's `missing` and logged by a debug build.

The run's glyphs go into the frame as sprites: the shadow, the outline,
then the glyphs, so no outline covers a neighbour. The frame keeps a
record of each run, `texts()`, with what it says, what it covers and
whether some was cut off, and its snapshot prints it as a line. A test
reads that record:

{{ snippet(file="src/frame.rs", anchor="test_text_run") }}

A label in a box is `widgets::TextLabel`: its `paint` draws a label in
the player's language inside a rectangle of pixels, wrapped to its
width, cut to the lines that fit, and clipped to its edges.

A menu has a text look too: `menu::text::paint` draws the same
`MenuView` off the cell grid, a panel rectangle with each item a run in
the font a `TextStyle` names, the focused one on a bar, and the focused
item's note under them. `menu::text::size` says how big it is, in
pixels. The pointer finds its rows in either look.

## Writing a widget

The engine's menu, question, name boxes and pop-up are **widgets**. Each implements one
trait, `Widget`, and so can yours. Here is a farming game's ring of seed bags:

{{ snippet(file="src/frame.rs", anchor="widget") }}

`handle` answers `Used`, `Unused` (the input is the screen's, as Up and Down are here) or
an `Event`: `Chosen` with an item's index, `Cancelled`, `Changed` or `Done`. `keeps` names
the directions it uses itself. A click finds it by the hit areas `paint` records under its
`key`.

A screen can hold its widgets as `Box<dyn Widget<G>>`. `update` gives one a whole frame's
input, the pointer first, and stops at a choice. A widget registered by name is built from
a file's arguments:

{{ snippet(file="src/frame.rs", anchor="widget_kinds") }}

{{ snippet(file="src/frame.rs", anchor="test_widget") }}

## Rows and columns

`paint_row` adds up where each widget goes, which gets long on a full screen and changes
with the console's size. A **layout** does it for you, from boxes in boxes:

{{ snippet(file="src/frame.rs", anchor="layout") }}

A `Node` is a box, and its `Style` says how it places its children (a row or a column,
`gap`, `padding`, `align`, `justify`, `wrap`) and how long it is itself:

- `Length::Fit`, the default: as big as what it holds, a widget by its `measure`;
- `Length::Fixed(12)`: 12 units, cells for menus or pixels for `TextLabel`s;
- `Length::Percent(50)`: half of its parent;
- `Length::Fill`: a share of what the others leave, two with `with_grow(2)`.

The skin paints each widget in its rectangle, `places.rect(GOODS)`. Nothing shrinks to
fit: a box too big is cut at its parent's edge, and `overflows` lists it for a test:

{{ snippet(file="src/frame.rs", anchor="test_layout") }}

## Why tests read the view

A test of what happened reads the view, or the state behind it:

{{ snippet(file="src/frame.rs", anchor="test_view") }}

`h.screen::<GardenScreen>()` asks the stack for the screen of that type, and
gives back an `Option`, as it might not be there.

{% newcomer(to="rust", topic="`unwrap`") %}
`.unwrap()` opens it, and stops the test if it's `None`. That's fine in a test, and
in a game you'd handle the `None`.
{% end %}

Only a test of a look reads cells and colors. `h.snapshot()` is the frame as text, the
cells' glyphs and then their colors:

{{ snippet(file="src/frame.rs", anchor="test_look") }}

{% newcomer(to="rust", topic="`assert!` with a message") %}
`assert!` fails the test unless its first argument is true, and the rest is
what to print if so, with `{frame}` filled in by the value of `frame`.
{% end %}

Change bare soil's glyph from `·`, and the second test breaks, as it should, since the
look is what it's about. The first test doesn't notice.

For a picture, `cargo shuyi frame-png garden.png --keys "Enter"` paints the frame to a
PNG with no window. Every picture in this book is made that way. [Chapter
8](@/learn/book/testing.md#a-look) says how to keep a look in a test.

## Things that move

A sprout that pops up, a menu that slides in: the skin shows a change over time, and the
rules never wait for it. The engine draws such a motion from *the time alone*. A
**tween** is a value going from one end to another over a time, along an **ease curve**
that says how it speeds up and slows down. Nothing steps it from the frame before, so it
looks the same at any frame rate, and a test can ask for any moment:

{{ snippet(file="src/frame.rs", anchor="tween") }}

{% newcomer(to="rust", topic="`const` and `const fn`") %}
`const` makes a value the program has from the start, built by `const fn`s
such as `Tween::new`.
{% end %}

`Tween<i32>` is a tween of whole numbers; a tween of a pair, a color or a number of
your own type works the same way.

The curves have the names other engines and websites give them, after Robert Penner's
equations: `Ease::Out(Family::Back)` is `easeOutBack` on easings.net, and Godot's
`TRANS_BACK` with `EASE_OUT`. `Back` goes a little past its end and comes back; `Linear`
moves as the time does, `InOut(Sine)` starts and stops gently, `Out(Bounce)` bounces.
The API docs of `shuyi::core::ease` list them all, beside other engines' names. In a
RON file a tween is data, like everything else: `(from: 8, to: 0, duration: 300, ease:
Out(Back))`.

The time is a whole number in the unit you choose: a screen counts milliseconds, keeps
the moment its sprout was planted, and draws it at `sprout_offset(now - planted)`; the
rules count steps or turns. The curves are worked out in whole numbers, so they are the
same on every machine, and the rules may use them too.

A test reads the motion at any moment, and asks when it ended:

{{ snippet(file="src/frame.rs", anchor="test_tween") }}

{% newcomer(to="rust", topic="`windows`, `filter` and `count`") %}
`frames.windows(2)` goes through each pair of neighbors in the list, here
one frame's time and the next. `.filter(...)` keeps the pairs where the sprout landed,
and `.count()` counts them.
{% end %}

`finished_between` is how a screen hears "it landed": given the time of the frame
before and this one's, it is true once, so the screen plays its sound or moves on
without keeping a flag.

On a grid, `shuyi::prelude::grid::MovePlayback` plays a computer side's move: the camera
pans, the marked piece walks, and a held key hurries it.

## Seeing what the game sees

A debug build can draw what your logic works with over the running game: where the map's
cells are, which part of it is in view, where a box collides. This is the **debug view**.
Each thing it can show is a **channel**, turned on and off from the debug menu's **Debug
view**, which lists every channel the screens running offer; the choice is kept for the
next launch. A build for players draws none of it.

A screen offers a channel in `debug_draw`, a method of `Screen` that does nothing unless
you write it. It hands in **gizmos**: rectangles, lines, crosses, circles and labels, in
console pixels, each with a **role** that says what it shows (bounds, solid, trigger,
path, bone, note). The engine picks their colors from the role, so a gizmo never names a
color, and `debug_draw` only reads the screen (`&self`), so looking never changes the
game. The garden's own channel boxes each plot:

{{ snippet(file="src/frame.rs", anchor="gizmos") }}

The grid kit offers its own channel, `grid`: a map screen calls
`shuyi::prelude::grid::layout_gizmos` from its `debug_draw`, and the cell lines, the
map's edges, the cursor's cell and each unit's appear. Hello, Grid's stage and the stage
of a `shuyi new --template grid` game offer it already. A test reads the gizmos as it
reads a view, never their pixels:

{{ snippet(file="src/frame.rs", anchor="test_gizmos") }}

Online play offers the `net` channel (the `net` feature): a turn game's screen calls
`shuyi::net::lockstep::debug::net_gizmos` from its `debug_draw` with its session, its
transport's `stats()` and a `NetRates`. Its lines say the turn, the peers, whether their
hashes agree and what went out and in, then each peer's round trip, lost messages and
bytes a second on each channel. The engine's networking keeps no clock, so the screen
samples rates in `update` with `rates.sample(ctx.clock_ms(), &link.stats())`. The round
trip is in the transport's unit: steps on the tests' in-memory network, milliseconds over
a WebSocket on a desktop (a ping every 2 seconds), and none in a web page, which can't
send one.

To see the same as a picture, `cargo shuyi frame-png out.png --debug plots` turns the
channels on from the first frame (`--debug all` turns on every one).

### Stopping on the frame that goes wrong

A debug build can also pause the game, step it and slow it down. Give two of your actions
the engine's `UiAction::DebugPause` and `UiAction::DebugStep` in your action set's `ui`,
like your Debug action, and keys in `keymap.ron` (keyboard only, not rebindable). Pause
stops every screen: nothing updates and keys pressed are dropped, but the debug menu
still works. Each press of step runs one update with the keys pressed with it, as one
frame at 60 a second, so a stepped game ends where it would have played straight. The
debug menu's **Debug view** sets slow motion: one update in 2, 4 or 8 frames, keys
pressed in between kept for the next.

The **readout** channel prints a few lines about the top screen in the top-left corner,
`paused` first while the game is paused. A screen writes them in `debug_readout`, another
method of `Screen` that gives none unless you write it: `turn 3, cursor 4,7` for a grid
game, `on ground, vx 1.5` for a platformer. Like `debug_draw`, it only reads the screen.

## When it goes wrong

**A glyph the font doesn't have.** The font is a picture of the characters it knows, in
`files/font/`. A character outside it can't be drawn as itself, and nothing stops the
game: the window only notes it once in its log. So look at a new glyph in a picture.

**A color name that isn't there.** `ctx.palette.lookup(name)` gives an `Option`, as a
name may be missing, and the skin above falls back to the engine's text color. A typo
in a name shows as a sprout in the wrong color, not as an error. A missing color of the
engine's, or a bad one, is caught by `cargo shuyi check`:

```text
check: 1 error(s)
  files/palette.ron: missing required colour "focus"
```

```text
check: 1 error(s)
  files/palette.ron:20: colour "sprout": "green" must start with '#' (format "#RRGGBB")
```

**Trying to change the game in `draw`.** The compiler stops you, as `draw` only has
`&self` ([chapter 6](@/learn/book/games-and-screens.md#when-it-goes-wrong)).

## On a target's screen

A **target** is a kind of machine or place a game runs. Each target says how big its
display is and how small its text may be, and `cargo shuyi check --target` checks the
game's frame and scale against it ([chapter 9](@/learn/book/targets-and-export.md)). A
one-bit display, such as the Playdate's, has only black and white, and takes each
palette role's pattern from the game's one-bit map.

### A panel of your own

A shop or a crop's details needs one painter for both kinds of screen, when a `PanelPen`
paints it. You say what each text is (`PenRole::Text`, `Highlight`, `Hint`, `Warning`,
`Off`), never its color, in cells of the panel's inside:

{{ snippet(file="src/frame.rs", anchor="pen") }}

In black and white the box has double lines, and a seed you have run out of a `×`.
`PenRole::Game(color)`, a color of your own, is plain text there: say what it means in a
word too. For a picture, `pen.rect(x, y, w, h)` gives its cells and `pen.buffer()` the
frame. A list of rows under headings is one call, `pen.columns(y, rows, &view)`: a
`TextColumnsView` of each column's width and side, its focus a `Menu`'s.

## Check yourself

{% check() %}
You change bare soil's glyph from `·` to `.` in the skin. Which test breaks?

- [x] Only the test of the look, which reads `h.snapshot()`. — The view names no glyph ([why tests read the view](#why-tests-read-the-view)).
- [ ] Both, since the view's plots are drawn with that glyph. — The view holds `Plot::Soil`; only the skin knows the `·` ([the view](#the-view)).
- [ ] Neither, since tests never read cells. — A test of a look does, and `the_garden_looks_like_a_row_of_plots` looks for the `·`.
{% end %}

{% check() %}
The skin gets a color with `ctx.palette.lookup(name).unwrap_or(c(EngineColor::Text))`.
`palette.ron` spells the game's color `sprot`. What happens?

- [ ] `cargo shuyi check` reports the missing color. — It catches the engine's colors, not names only the game uses ([when it goes wrong](#when-it-goes-wrong)).
- [x] The sprouts are drawn in the engine's text color, and no error is shown. — `lookup` gives `None`, and `unwrap_or` falls back.
- [ ] The game stops with an error when it draws the garden. — `lookup` gives an `Option`, so nothing crashes.
{% end %}

{% check() %}
`sprout_offset(ms)` is `SPROUT_RISE.value_at(ms)`, a tween of 300 milliseconds. The game
drops from 60 frames a second to 30. What happens to the sprout's rise?

- [ ] It takes twice as long, as it moves once a frame. — Nothing steps a tween from the frame before ([things that move](#things-that-move)).
- [ ] It lands at a slightly different place, as the curve rounds differently. — The curves use whole numbers, the same everywhere.
- [x] It still takes 300 milliseconds and is at the same place at each moment, shown in fewer frames. — Its value comes from the time alone.
{% end %}
