+++
title = "Assets and formats"
description = "Kinds of asset are plain types, formats are plugins that read them, the registry finds them by id in a bundle of layers."
weight = 30

[extra]
part = "chapters"
chapter = 3
+++

A game has words, keys, colors, maps, pictures and dialogue, and you want to change
those without touching the code, and perhaps let players change them too. Each is an **asset**, and this chapter is about how
a game gets from a file to a value.

Change one number in a file, and the game follows, with no code changed:

{{ try_it(name="book-plan-plots") }}

Files are read through three parts:

- a **kind** of asset is a plain type, what you want from the file: a palette, an
  image, the garden's plan;
- a **format** reads one kind from a file, and says every problem with its line;
- the **registry**, `Formats`, holds the formats, and finds an asset by its **id** in
  the game's **bundle**, all its files together.

The code that asks for an asset never sees which format read it, so a faster or smaller
format can come later. PNG, WAV and Ogg Vorbis
always load, and the text formats (RON files, `.map` grids, `.dlg` dialogue)
stay the source of what is in a game.

More picture and sound formats are a switch each, so a game pays only for those it
uses: JPEG, WebP, QOI and JPEG XL pictures, FLAC and MP3 sounds and music. A game
turns one on as a feature of `shuyi-assets` in its own `Cargo.toml` (`features =
["jpeg", "flac"]`), and the window and `frame-png` then draw and play its files.

A sound can be a few numbers, too. A **sound effect** is a `.sfx.ron` file: a wave, a
pitch that may slide or jump, and how loud it is. The game turns it into a sound as it
loads, the same on every machine. A game made with `shuyi new` has four, its menus'
sounds, in `files/sfx/`, and turns on their switch, `sfx`:

```ron
// select: a note that jumps up a fifth, for a choice made.
(
    wave: Square(duty: 50),
    hz: 660,
    hold_ms: 70,
    fade_ms: 60,
    volume: 35,
    step: (at_ms: 40, percent: 150),
)
```

Change `hz` and the note is higher or lower; change `hold_ms` and it lasts longer.
`cargo shuyi check` reports a number out of its range, with its line.

`cargo shuyi sfx coin --out
crates/game/files/sfx/coin.sfx.ron` starts one from the engine's coin (`cargo shuyi
sfx nope` lists the others), and `--wav coin.wav` writes a sound file you can play. A cue of `files/audio.ron` names it.

A `sheet.ron` beside a sheet of equal cells names each cell as a picture.

## A kind of the game's own

The garden's plan is a kind of the game's own, plain data with a name for messages:

{{ snippet(file="src/assets.rs", anchor="kind") }}

{% newcomer(to="rust", topic="`u8`, `serde` and `deny_unknown_fields`") %}
`u8` and `u32` are whole numbers that are never negative, 8 and 32 bits
long, so a `u8` goes up to 255. `Deserialize` comes from a crate called `serde`, and
deriving it writes the code that reads this type from a file.
`#[serde(deny_unknown_fields)]` says a field this type doesn't have is an error
rather than being ignored, which catches a typo in the file.
{% end %}

It is written in a RON file of the game's:

{{ snippet(file="files/garden.ron", anchor="plan", language="ron") }}

## Reading it through the registry

The game registers a RON format for its kind beside the engine's, and asks the registry
for the plan by its id, the file's path with or without its extension:

{{ snippet(file="src/assets.rs", anchor="formats") }}

The same kind can come from JSON, CSV or a workbook's sheet: turn on the `json`, `csv`
or `workbook` feature of `shuyi-assets`, and register `Json::<Plan>::new()`
(`shuyi::assets::json::Json`) or, for rows (`From<Vec<Row>>`), `Csv::<Plan, Row>::new()`
(`shuyi::assets::csv::Csv`) or `Workbook::<Plan, Row>::new()`
(`shuyi::assets::sheet::Workbook`) beside the RON one. The engine's own files stay RON;
see [how a sheet is
chosen](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#a-sheet-of-a-workbook).

{% newcomer(to="rust", topic="`let mut`") %}
`let mut` gives a name to a value that may change, and `register` changes it.
{% end %}

{% newcomer(to="rust", topic="`Result` and `?`") %}
`Result<Plan, Vec<ContentError>>` is either a `Plan`, or the list of what's wrong.
The `?` after `.load::<Plan>(bundle, "garden")` says: if this is an error, hand it
back now, and otherwise give me the value inside. `Err(vec![...])` is the same kind of
error, made by hand, and `Ok(plan)` is the good answer.
{% end %}

{% newcomer(to="rust", topic="a borrow, `&`") %}
`&Bundle` means this function borrows the bundle, only to look.
{% end %}

`read_plan` is the function `BasicGame::with_own` takes, as [A new
game](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) shows: it reads the game's own
part when the game starts. A check the format can't make (a percent over 100) comes
after loading, and names the file as the bundle shows it.

To read a few files of different kinds together:
`formats.load_all::<(Board, Tuning)>(bundle, ["board.map", "tuning.ron"])?` gives
`(board, tuning)` when both read, and otherwise every error of both files at once.
It takes two to four kinds.

A check of your own can name the line too. `bundle.source("crops.ron")?` gives a file's shown name and text, or says it is missing. In a list of
entries that each have an `id:`, `Entries` (in the assets' `error` module) reports at the entry's
own line, and its `insert_unique` refuses a second entry of one id (`SH2009`). For
anything else, `ContentError::near` puts an error at the first line holding a word.

`cargo shuyi check` gives every load error at once, with its file, line and problem
code. `cargo shuyi import <file>` reads one file as every kind that knows it, and
says what it read.

## Tables of rows

Rows name each other by id: a `RowRef<Crop>` names a crop:

{{ snippet(file="src/assets.rs", anchor="rows") }}

A `TableSet` reads every table, from a `file` or a `folder`, and checks them together:

{{ snippet(file="src/assets.rs", anchor="tables") }}

`finish` gives every problem at once: an id left empty or written twice, and one no row
has (`no crop "tomatto"`, at its line and column). `BasicGame::with_own` takes this
function, so `cargo shuyi check` lists them.

The rules keep a row's number, the `RowId<Crop>` that `RowRef::row` gives, and read it
with `set.get(id)`. Numbers move when rows do, so write and read a RON or
JSON save inside `with_names(&set, || ...)`, which puts the ids in it. A binary save
must keep ids of its own.

`Ron::templated` also reads `Over(["iron", "copper"], (id: "lump_{m}"))` in a list: one
row for each.

### Renaming and removing a row

When you rename a crop, list its old id, and old saves read as the renamed row:
`(id: "beetroot", was: ["beet"])`. `was` is a `#[serde(default)]` `Vec<String>` of
`Crop`, which `Row::was` returns. Never reuse an old id for another row.

A `RowId` of a removed row fails the whole save. Hold a `SavedRow<Crop>` in the save's
type instead: it keeps the id as `Lost`, and is the crop again if a later version has
it. `with_changes(&set, || ...)` reads as `with_names` does, and also gives what was
renamed or lost, to tell the player.

## Decimal numbers

`Dec<2>` reads `23.45` as 2345, never rounded (quote it in JSON). A `62%` unit
implements `Scaled`.

## When a file is wrong

A broken file never crashes a game, and is never half read. These are messages from
Moon Garden's `garden.ron`. `cargo shuyi explain SH2001` prints the page of that
**problem code**.

The wrong type, `grow_percent: "lots"`:

```text
check: 1 error(s)
  files/garden.ron:7:19: error[SH2001]: Expected integer
help[SH2001]: fix the file at the line and column given: the message says what was expected there
```

A field the type doesn't have, as `deny_unknown_fields` asked:

```text
  files/garden.ron:7:27: error[SH2001]: Unexpected field named `rain` in `Plan`, expected one of `plots`, `seeds`, or `grow_percent` instead
```

A number too big for its type, `plots: 300` in a `u8`:

```text
  files/garden.ron:5:15: error[SH2001]: Integer is out of bounds
```

A key written twice in one map fails too, with `SH2009`: `check` finds one in any `.ron`
file. Another fault in a table only a screen reads fails the `cargo shuyi verify`
scenario that reads it.

`read_plan`'s check, which knows no line:

```text
  files/garden.ron: grow_percent is over 100
```

And no file at all:

```text
  files/garden: error[SH2003]: file not found in asset bundle, nor garden.ron
help[SH2003]: add the file at that path, or fix the name that asks for it
```

A letter the font atlas can't draw, `Łódź` in `en.ron`. The message names the text's key,
not a line:

```text
  en: 'Ł' (U+0141) isn't in the font atlas (title.subtitle); remake the atlas with font-atlas from a font that has it
```

`cargo shuyi font-atlas files-src/ter-u16n.bdf crates/game/files/font` remakes it: it
runs the game, and keeps every character its text uses that the font has.

It reads a TTF or an OTF too, drawn at `--px`, the pixels per em the font was made for:

```text
cargo shuyi font-atlas --px 8 files-src/my-pixel-font.ttf crates/game/files/font
```

Each cell is the widest advance of the glyphs the atlas keeps by the font's line, unless
`--cell 8x16` pins it. A glyph that reaches past its cell is cut, and the summary names
it. A pixel half covered or more is drawn. No font file is read while the game
runs.

A *proportional* font, each glyph its own width, is for text off the grid, such as a
score. The engine reads one as a `ProportionalFont`, from its RON
form or a BMFont (`.fnt`) as it is, and a `FontTable` holds the game's by id, each with
its pages from the image table. `GlyphBuffer::add_text` draws a string in one at any
pixel, wrapped to a width, with an outline and a shadow: a *text run*, ordinary sprites
and one line in the frame's snapshot. `text-font` bakes one from
a TTF or OTF:

```text
cargo shuyi text-font files-src/my-pixel-font.ttf crates/game/files/fonts --px 8
```

It writes `my-pixel-font.ron` and its page `my-pixel-font_0.png`, with the glyphs of
the atlas's ranges; `--glyphs "ЖЁ"` keeps more, and fails if the font lacks one.
It writes `my-pixel-font_0_outline.png` too, the glyphs' outlines, for the image table:
an outline is then one sprite. `--smooth` keeps the edges' coverage, for a font that
isn't pixel art, and writes none.

A font is named by its id, its path in the bundle without the extension
(`fonts/my-pixel-font`), and its pages are found beside it in the image table. The game
loads its fonts once, after its pictures, with `FontTable::load(&bundle, &formats,
&images, &["fonts/my-pixel-font"])`, which reads each as a RON file or a `.fnt` and names
every page the image table lacks, and hands the table to its screens with
`GameData::fonts`. The font atlas joins it as a text font with
`FontTable::insert_cells`, so a run can be drawn in the same letters as the cells.

Japanese and Chinese characters are twice as wide as a letter: each takes *two cells*
of the screen. They come from a second font, twice as wide (16 × 16 pixels beside
8 × 16), given with `--wide`:

```text
cargo shuyi font-atlas --wide files-src/my-16x16.bdf files-src/ter-u16n.bdf crates/game/files/font
```

The atlas then keeps the wide font's glyphs of every character the text uses that the
narrow font lacks, and of the characters `shuyi.ron`'s `font_atlas.wide_glyphs` names
(a name entry's letters, say).

Japanese and Chinese write many of the same characters with one code point but each in
its own shape (直, 骨, 角). A game in both gives a wide font for each, as a named
*set*:

```text
cargo shuyi font-atlas --wide ja=files-src/ja-16.bdf --wide zh-Hans=files-src/zh-16.bdf files-src/ter-u16n.bdf crates/game/files/font
```

Each language pack names the set it draws from in its `lang.ron`, and a Chinese one says
its quotes, ellipsis and dash (`“ ” ‘ ’ … —`) are wide, as Chinese writes them:

```ron
(name: "简体中文", made_by: Machine, wide_font: Some("zh-Hans"), wide_punctuation: true)
```

A player may like another set of the same language better, a round face or a square
one. Put both in the atlas as named sets, offer `ctx.wide_fonts()` in your options, and
answer `GameData::wide_font` from the setting: `None` keeps the pack's own. The next
frame draws from the set picked, and a name the atlas lacks is warned of once. No width
changes, so nothing wraps anew.

A dense font at the cell's full height runs its lines together. Answer
`GameData::line_spacing` from a setting too, as a `LineSpacing` of empty rows between
the lines of one wrapped text. The engine's message log follows it by itself. A screen
with a text box calls `set_line_spacing(ctx.line_spacing())` each update and hands
`line_spacing()` to its `TextView`, and a box of six rows then shows three lines at a
spacing of 1. A paragraph you paint yourself puts line `n` on row `row_of(n)`.

A pack's `lang.ron` also lists the pages of the letter grid a name is spelled on where the
player has no keyboard (`name_grid`): `[Latin, Accented]` for French (A to Z, then `À` to
`ÿ`), or its own letters, one string a row (`Rows(["あいうえお", "かきくけこ"])`). Without
one the grid has a single `Latin` page. A name typed on a keyboard takes any letter the
font draws.

The source language has no `lang.ron`: a game written in Chinese says the same in its
code, where it declares the source:

{{ snippet(file="src/assets.rs", anchor="source_lang") }}

A set keeps the characters of the languages that name it, and those `font_atlas.wide_set_glyphs`
names for it (`{"ja": "..."}`). A wide character is drawn from the language's own set
first, then from any other, so a pack's own name shows in its shapes whatever language is
on; `cargo shuyi check` fails on a pack character its set lacks. A font in JIS X 0208, as many Japanese bitmap fonts are,
needs `shuyi-cli`'s `jis` feature in the game's `tools`. Text measured for a layout counts a wide character as
two: `shuyi::prelude::text::text_width` does, with the widths of the frame
(`buf.widths()`), and `buf.text_cells(text)` gives the same as a column count.
To lay text out in columns, measure and pad it in cells too, never with
`format!("{name:<w$}")`, which counts characters and breaks the columns in Chinese:
`shuyi::ui::widgets::column_width` gives a column's widest text, `pad_cells` and
`pad_cells_left` pad each to it (left- or right-aligned), and `clip_cells` cuts one
to the start that fits, with no `…`. `wrap_hanging` wraps a bulleted or indented
paragraph: the first line starts with its marker (`"- "`), the later ones with spaces
(`"  "`) so they hang under its text.
The checks that keep text to a length count so too, once they have the atlas's widths
(`CellWidths::of(&atlas)`): a language pack's rules (`PackRules::widths`, or
`LangPackRon::widths_of`), a tip's (`TipRules::widths`) and a dialogue's
(`SceneRules::widths`). So load the font atlas before the text. The source's own text is
measured in its language: `source.widths(&CellWidths::of(&atlas))`, or
`lang.widths(code, &base)` for any language.

A text that chooses its words by a number or a value is a **message**, in ICU
MessageFormat's plural and select:

```ron
"seeds.left": "{n, plural, =0 {No seeds left} one {# seed left} other {# seeds left}}",
"sign.water": "{device, select, playdate {Turn the crank} other {Hold to water}}",
```

Each language has its own plural forms: Russian picks among `one`, `few` and `many`,
French counts 0 as `one`. A message follows the rules of the language it is written in,
and `lang.text_in(code, key)` gives a text with that language's tag. Every choice has an
`other` branch, and an apostrophe is a letter (`l'arrosoir`); `'{'` writes a brace.
`shuyi::prelude::text::Message` reads one (`Message::parse`) and fills it
(`Message::format`). The languages read each text once, as they load, and keep what it is:
`lang.form_in(code, key)` gives it as a `Form` (plain, a message with its parse, or not a
message), which `ctx.text_with` fills from.

Numbers take a [style](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md):
`{gold, number, ::compact-short}` writes `1.2M`, `{left, duration}` `1h 05m`. Beyond
English, add `numbers.ron`.

Languages check their messages as they load. A text that doesn't parse (an unclosed
`{`, or `{}`) fails, naming its file and key, and so does a translation that loses one of
its source's `{name}`s, drops a branch of its source's select (the Playdate's wording,
say), or uses a plural form its language hasn't (French has no `few`). A translation may
wrap its source's `{n}` in a plural of its own, or drop a plural its language doesn't
need. A plural that leaves out a form its language has still loads, showing `other` for
it, and `cargo shuyi lang-status ru` lists it under `missing forms:`. A tip is measured
form by form: each wording of a `{device, select, …}` must fit the box.

## A language's own pictures

A picture with words in it, a shop sign or a title logo, can differ by language. A
language's folder may hold `files/`, its copy of any of the game's files at the same
path: `lang/ja/files/title/end.png` is the Japanese `title/end.png`. Nothing reads them
as text, and they bake into the pack like any other file. A screen asks for the path
each time it draws, `ctx.localized("lang", "title/end.png", |p| images.id(p).is_some())`,
so a change of language shows the right picture at once. It looks along the language's chain (`pt-BR`, then `pt`) for the first copy
the game has, and gives the plain path when there is none. A target that needs its own
copy of a language's picture puts it at the same path in its folder
(`assets@playdate/lang/ja/files/title/end.png`); without one, the language's copy wins
over the target's plain one, since the words matter more.

## Voices

A language's voice clips sit in its voice folder, one per dialogue line, listed in its
manifest (`voice::from_source`), and its cast says which voice says each speaker's lines
(`voice::cast_from_source`). Whatever makes the clips, a speech program or an actor in a
booth, is the game's own tool, and the engine tells that tool what to do:
`voice::plan::plan` takes the dialogue, the scenes to voice, the cast and the manifest's
clips, with three answers only the game knows: which clips a line needs (one, one per
variant, or none for a reply nobody says aloud), the words a clip says, and whether a
generated clip's voice changed (its sample was redone, say). It gives back every clip
wanted, with the line before it, and which to make and why (`Why::Missing`, `Words`,
`Direction`, `Recast`, or the tool's own reason), which a person must record again, which
to delete, and which lines no voice is cast to say. A clip of a scene that isn't voiced is
kept while its line is there. `voice::plan::recording_script(&plan, "guide")` lists one
voice's lines in script order, for a recording session.

The engine has one such tool: `shuyi voice make` runs Qwen3-TTS, a speech model, as a
separate program on your machine, copying each voice from a sample. A cast for it is a
`Cast<VoiceSettings>`, each voice's settings its sample and the sample's words. Your
game's tools give it its work (`GameTools::voices`, built with `GameVoices::from_plan`);
it makes the clips that changed, keeps a record beside them (`made.ron`), and writes the
manifest the game plays from. `shuyi voice setup` installs the model first, once you say
yes to its download; nothing of it goes into the game.

With a folder per language (`voice/en`, `voice/fr`), `GameData::voice_lang` says which one
plays, from the settings and the language shown. A changed answer stops the voice, and the
next line comes from the new folder. `pt-BR` falls back to `pt`; a language with no folder
is silent.

## Models from Blender

A game's walls, robots and props can be Blender scripts: Python files in the game's
repository that build a model and export it as glTF 2.0. `cargo shuyi blender run
art/robot.py` runs one in Blender, headless, with its factory settings and a fixed seed,
and reads what it wrote. The scripts are the game's, and the import-art skill describes
the calls they make.

The script reads its output folder and seed after `--` in `sys.argv` (`--out <dir> --seed
<n>`; the script's folder and 0 unless given), and promises each file it writes with a
line, `# shuyi-output: robot.glb`. The run removes those files first, then answers each one
it wrote with its size and SHA-256, so the same script run twice shows the same hashes;
a traceback comes back at the script's line, and a promised file it didn't write is an
error (`SH3025`). Blender is the one `shuyi.ron`'s `blender:` names, else the one on
`PATH`, else one in the usual install folders, and `cargo shuyi doctor` says which. A
`.glb` is checked for glTF 2.0 for now: loading it as meshes comes with the engine's 3D
slice.

## Layers

A bundle is **layers** read in order: a file comes from the first layer that has it. So
a layer laid over the game's files replaces a file at its path, and adds the ones only
it has. A player's **mod**, a change a player makes to a game, is such a layer; on
desktop, `shuyi::app::read_folder` reads a folder on disk into one, and
`read_folder_keeping` reads one leaving out the files a function of their path refuses
(a `README.md`, an editor's backups), at the read and each time a debug build looks at
the folder again. On the web, where
there are no folders, `shuyi::app::page::page_layer` reads the text files the game's
page hands it (a page that edits the game's data beside it, and runs it again, as the
[playground](@/learn/playground.md) does with Hello, Grid), and `page::report` tells the
page what was wrong with them: load your data with the layer laid first, and lay it only
if that works. A game started with `run_game`, as the project's is, does all that with no
code of its own, which is how each step of the project plays in its own page's
playground.

{{ snippet(file="src/assets.rs", anchor="layers") }}

{% newcomer(to="rust", topic="`BTreeMap` and bytes") %}
`BTreeMap` is a list of values looked up by a key. `b"..."` is text as raw
bytes, which is what a file holds, and `.to_vec()` makes it a list you own.
`.to_owned()` does the same for a `&str`.
{% end %}

A layer can also be private (files that may not be handed out, such as bought art: the
tools say which files come from one), or hold only the tests' files, which a build that
ships leaves out.

A mod that adds crops to the game's `data/crops.ron`, instead of replacing the whole
file, needs every layer's copy of it: `formats.load_versions::<Crops>(&bundle,
"data/crops")` decodes each one (`bundle.versions(path)` gives their bytes). They come in
the order layers are read, the mod's first and the game's last, so start from the
game's and walk the list backwards (`.iter().rev()`), adding each mod's rows. How rows
are matched, and what two mods changing one row do, is your game's to decide.

## A format of your own

A file format the engine lacks is a **plugin**, added without changing the
engine: a type that implements `Format` (its id, the extensions it claims, an optional
sniff of its first bytes, a size limit, and `decode`), registered beside the others (on the
short path, with `BasicGame::formats`). A text format with no magic bytes, like most RON
files, implements `TextFormat` instead: its id and `read`, which gets the file as text
already checked as UTF-8, with extensions `ron` and the text formats' 4 MiB limit by
default. It
never panics on a broken file, says every problem rather than the first, and reads the
same bytes into the same asset on every platform. The engine's [formats
page](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md) walks through
one, with its tests, and lists the built-in formats.

## Settings beside a file

Some choices differ from one file to the next: how a picture is made one-bit, which
palette it uses. They go in a small RON file beside it, `images/hero.png.meta`, or for a
whole folder in its `_folder.meta`. Each holds sections named after the step that reads
them, such as `(onebit: (dither: bayer))`, and the nearest file with a section wins. A
format reads its section with `DecodeCx::import_settings`, and a typo in any settings
file is an error with its line. The formats page says [how settings are
found](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#import-settings).

## Reloading while the game runs

`cargo shuyi run --watch` starts the
game in its window, in a debug build, with the folder of its files on disk laid over
the embedded ones (`assets:` in `shuyi.ron` names it). Save a file there, and within a
second the bundle has its new bytes. The pictures the window draws, the font's and the
images', are redrawn from them with no code of yours; a sprite keeps its source
rectangle, so one past the edge of a smaller picture shows as missing, in magenta.

A game made with `cargo shuyi new` reloads more with no code of its own: its text
(`en.ron`), its colors (`palette.ron`), its keys (`keymap.ron`) and its own part, such as
the stage's `stage.map`, show on the next frame. The player's own key bindings stay: a
layout they changed keeps all its keys. A new own part can't be fitted into the screens
built from the old one, so the game starts over at its first screen, with its settings,
profile and layout as they were. A new picture, or a new font atlas description, still
needs a restart.

A value of a game's own data you want to follow it is a `Hot<T>`: any kind, read through
the registry, which remembers every file its decode asked for (its picture, its settings)
and reads like the value. A small module of the game's keeps it, and refreshes it when
files change:

{{ snippet(file="src/assets.rs", anchor="hot") }}

{% newcomer(to="rust", topic="a generic `impl`, `Arc` and `'_`") %}
`impl<G: GameData> Module<G> for HotPlan` says `HotPlan` is a module of any
game: `G` is a blank, and `G: GameData` says it must be a type with that trait. `Arc`
lets several owners share one value. `'_` lets the compiler work out how long a borrow
lasts.
{% end %}

A broken file never stops the game: the old value stays, and `note_reload` shows its
error, with its file and line, at the top of the frame until the next good save. A
reload is no input and is in no record, and a build that ships never looks at the disk,
but at a folder the game reads with `shuyi::app::read_watched_folder`: a program you hand
to a writer or an artist, built optimized, which plays the files they save in that one
folder. It isn't on the web, which rebuilds the page instead, or on a console.

## The pack

A game may ship its files **baked** into one pack, a `.shuyipak` file indexed for fast
loading. `cargo shuyi bake` makes it, and `cargo shuyi check --baked` proves every asset
read from the pack equal to the one read from its source. The formats page says [how a pack is
built](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#the-pack).

A group of assets is a **folder**. A game whose pack is big
names the folders its first frame reads in its bake, `.first("title/")`, and the bake
lays them at the front of the pack. On the web the page streams the pack in that order:
the game starts once the pack's index has arrived, and its load waits for the folder with
`Arrivals::of(&["title/"])`, which counts what arrived on the card. A file at the root,
`en.ron`, can be named on its own. A `BasicGame` waits for its whole pack by itself. A
screen that opens a later part asks `arrived("part2/")` first, and shows its own wait.
On desktop and the Playdate every folder has always arrived.

Sound files load while the game runs: one played too early is silent, or starts late if
it loops.

## A target's own files

A **target** is a kind of machine a game runs on. A folder `assets@playdate/` beside
`assets/` holds the files the Playdate uses in place of the game's: a picture drawn by
hand in black and white, a settings file. `Bundle::for_target` lays it over `assets/`
when the game bakes or runs for that target (`ctx.platform.target`), and leaves every
other target's out.

On a black-and-white screen a game bakes every picture once as a one-bit picture
(`Bake::under_as` with `OneBitFile`), so the device never **dithers**: turns colors into
patterns of black and white dots. Each PNG is dithered by its `onebit` settings:
`atkinson` for pictures, `bayer` for flat art and anything that moves, `threshold(N)`
for line art, or `none` for art already black and white. A picture shown bigger than its
PNG has `convert` settings instead: a scale, its styles, a lighter picture, a white rim.
([Both sections](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#the-convert-section).)
`cargo shuyi bake --target playdate --sheet sheet.png` draws each picture beside its
source, to show which to draw by hand.

## A tool that edits a file

A tool of your game (a level editor, a price tuner) that writes a RON file back keeps
the designer's comments with `shuyi::assets::ron_text`. `append_to_list(text, &["levels"],
"\"summit\"")` adds an item at the end of the `levels` list, and `set_field(text,
&["crops", "wheat"], "price", "4")` sets one field, or adds it when it is missing. Each
gives the new text, and every byte outside what it changed is the file's own. A file the
game loads is a file the tool can edit. The formats page says [what each edit
does](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md#editing-a-ron-file-keeping-its-comments).

A tool that edits several places at once, or wants an undo, names them by JSON Pointer,
as the contract's `scene --path` does: `ron_text::apply(text, &[Edit::replace(Pointer::parse("/hero/x")?,
"3"), Edit::add(Pointer::parse("/levels/-")?, "\"summit\"")])` applies both, and answers the new
text with the edits that undo them (`applied.inverse`), which `apply` takes like any
others. A pointer reads a field by name, a list's item by index (`/levels/2`), a map's
entry by key (`/legend/#`), and looks through `Some`.

## Check yourself

{% check() %}
`Plan` has `#[serde(deny_unknown_fields)]`, and someone adds `rain: 3` to `garden.ron`.
What does `cargo shuyi check` say?

- [x] An `SH2001` error at the file, line and column of `rain`, naming the fields `Plan` does have. — `deny_unknown_fields` catches such a typo ([when a file is wrong](#when-a-file-is-wrong)).
- [ ] Nothing: the field is ignored and the plan loads. — `deny_unknown_fields` asks for the error ([a kind of the game's own](#a-kind-of-the-game-s-own)).
- [ ] Nothing, but the game crashes when it starts. — A broken file never crashes a game.
{% end %}

{% check() %}
`garden.ron` says `grow_percent: 150`. `grow_percent` is a `u8`. What catches it?

- [ ] The RON format, with "Integer is out of bounds". — A `u8` goes up to 255, so 150 reads fine ([a kind of the game's own](#a-kind-of-the-game-s-own)).
- [x] `read_plan`'s own check after loading, whose message names the file but not the line. — The format can't know a percent stops at 100 ([reading it through the registry](#reading-it-through-the-registry)).
- [ ] Nothing: the game reads it, and every seed grows. — `read_plan` refuses `grow_percent > 100`.
{% end %}

{% check() %}
A test makes `Bundle::new(vec![layer, game().bundle().layers()[0]])`, where `layer` holds
only a `garden.ron`. Where do `garden.ron` and `en.ron` come from?

- [ ] Both from the game's layer, since the game's files come first. — The list's order decides, and `layer` is first ([layers](#layers)).
- [ ] `garden.ron` from the mod's layer, and no `en.ron` at all. — A layer only replaces the files it has.
- [x] `garden.ron` from the mod's layer, and `en.ron` from the game's. — A file comes from the first layer that has it.
{% end %}
