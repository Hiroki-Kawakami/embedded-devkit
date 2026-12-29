# Resources

Fonts, icons and images for [`devkit_gfx`](../crates/lib/gfx/README.md), and themes for
[`devkit_ui`](../crates/lib/ui/README.md), are made at build time, from SVG, TTF/OTF and PNG files and a definition in
[Nickel](https://nickel-lang.org). Only those are checked in.

## Usage

The `devkit.ncl` of an application, or of any other crate, names the definition,
relative to its directory. The crate needs `devkit_gfx`, and `devkit_ui` if the
definition has a theme.

```nickel
fun devkit => devkit.app {
  name = "gfx",
  dependencies = ["devkit_gfx"],
  resources = "resources/resources.ncl",
  ...
}
```

The CLI makes a crate of the resources, which the crate gets as `resources`:

```rust
static BODY: FontChain = FontChain::new(&[&resources::BODY_24, &resources::JP_24]);
let icon: char = resources::icons::FOLDER;
```

- Every entry of the definition is a `static` named in upper case, a
  `devkit_gfx::Font` or a `devkit_gfx::ImageResource`, on an alignment of 64
  bytes. They are in the application, or in [a partition](#in-a-partition) if the
  target has one for them.
- `icons` has one `char` per icon name, shared by every icon font.

A target can name another definition, as `resources` in its entry of `targets`.

The tool that makes them, `devkit-resgen` in `tools/devkit_resgen`, is in the
devShell if `mkShell` has `resources = true`.

## Definition

A function from what is bundled with the tool to a record of `font`, `image` and
[`theme`](#themes), each with its entries by name. The names are identifiers, and a font and an image
cannot have the same one. Paths are relative to the file of the definition, also
those that come from a file it imports.

```nickel
fun { fonts, glyphs, .. } =>
let text = fun px => { size = px, file = fonts.montserrat, glyph = [glyphs.ascii, "°"] } in
{
  font = {
    body_24 = text 24,
    title_40 = text 40 & { variation.wght = 600 },
    jp_24 = {
      size = 24,
      file = fonts.noto_sans_jp,
      variation.wght = 500,
      glyph = [glyphs.japanese],
    },
    icon_40 = {
      size = 40,
      icon = { settings = "icons/settings.svg", info = "icons/sdcard.svg" },
    },
  },
  image.picture = { file = "picture.png", format = 'RGB565, width = 320 },
}
```

The function takes the arguments that it uses by name; the `..` stands for the
others.

| argument | |
|---|---|
| `fonts` | font files: `montserrat`, `noto_sans_jp` |
| `glyphs` | strings of characters: `ascii`, the printable ones with the space, and `japanese`, JIS X 0208 with some more symbols and half-width katakana, without ASCII |
| `themes` | functions that make a [theme](#themes): `touch`, for screens that fingers use |

Nickel's records are recursive: in `{ size = size }`, the second `size` is the
field itself, so an argument needs another name.

Of a font:

| key | |
|---|---|
| `size` | in pixels (required) |
| `bpp` | 1, 2 or 4; default 4 |
| `file` | a TTF/OTF file: makes a text font (this or `icon`) |
| `icon` | `{ name = "file.svg" }`: makes an icon font (this or `file`) |
| `glyph` | of a text font: an array of strings, whose characters are included, line breaks and tabs aside; default all of the file. `import "characters.txt" as 'Text` reads one from a file |
| `variation` | of a text font: values for the axes of a variable font, such as `{ wght = 700 }`; the others have the font's defaults |
| `compress` | `false` stores every glyph raw; by default each is compressed if that makes it smaller |
| `embed` | `true` keeps the font in the application even if there is [a partition](#in-a-partition) for resources |

A font has no fallback of its own; code makes chains with `FontChain`.

Of an image:

| key | |
|---|---|
| `file` | a PNG (required) |
| `format` | `'RGB565`, `'BGR888`, `'ARGB8888`, `'A8` or `'L8` (required) |
| `width`, `height` | neither keeps the size of the source, one scales the other with it, both stretch |
| `embed` | as of a font |

Formats without alpha drop that of the source instead of compositing it.

### Icon fonts

- Each icon name has one code point from U+E000 to U+EFFF. The same name in
  several fonts has the same one, so `icons::INFO` works with every size; the
  file may differ.
- The SVG is rendered `size` pixels tall, as wide as its viewBox makes it, and
  only its alpha is kept: the text has the color.
- The line height is `size` and the baseline the bottom of the icon, so in a
  chain with a text font an icon sits on the baseline of the text.

### Text fonts

- FreeType renders them, with light hinting. There is no kerning.
- The line height and the baseline are those of the face, not of the included
  glyphs, so including others never moves the layout.
- Characters that the font lacks are left out, with a warning.
- The font also stores how far the included glyphs reach above and below the
  baseline, so a chain grows the line of its first font just enough for all.

## Themes

An entry of `theme` makes a `devkit_ui::Theme`, a `static` named in upper case:

```nickel
fun { fonts, glyphs, themes, .. } => {
  font = { body_24 = ..., jp_24 = ... },
  theme.touch = themes.touch {
    fonts.body = ["body_24", "jp_24"],
    icons.back = "icons/my-back.svg",
    colors.light.primary = "#2196f3",
    colors.dark.primary = "#64b5f6",
    widgets.unit.radius = 16,
    motion.transition = "Transition.None",
  },
}
```

```rust
let config = AppConfig::new(&resources::TOUCH);
```

A bundled theme is called with the changes to it, `{}` for none. They replace its
values key by key, inside styles too, and an array as a whole. What the theme
takes from a value that changes follows it: the radius above is also that of the
buttons. Changes that refer to the theme are a function of it, with the changes
in it:

```nickel
themes.touch (fun t => {
  vars.text_secondary = "color.text",
  widgets.list_item = {
    height = 96,
    root.padding_x = t.widgets.unit.padding,
  },
})
```

The source of `touch`, `tools/devkit_resgen/themes/touch.ncl`, has everything
that can be changed. A theme can also be written whole, without a bundled one.
There can be several, to switch between them.

| key | |
|---|---|
| `fonts` | `title`, `body` and `caption`, each an array making a chain, of names of `font` and of fonts written there. Other names are for `font.x` values |
| `icons` | SVG files for the names of `devkit_ui::Icons`. Any other name adds an icon, for keys and `icon.x`; every theme has to have the same names |
| `icon_size` | their sizes in pixels, 40 by default |
| `colors` | `light` and optionally `dark`, each with the names of `devkit_ui::Palette` as `#rrggbb` or `#rrggbbaa`. Any other name adds a color, `resources::colors::ACCENT` for `accent`. All have to have the same names |
| `widgets` | for each widget the fields of its type: `list_item` is `ListItemTheme`, and `unit` is `UnitTheme`, the values that belong to no widget. The compiler checks the names and types |
| `motion` | the fields of `devkit_ui::Motion`: `transition`, and how long each kind takes. What is left out is as in `Motion::DEFAULT` |
| `keyboards` | [its keyboards](#keyboards) |
| `vars` | values of any kind for use in the others. They do not reach the application |

Values in `widgets` and `motion` are:

| value | |
|---|---|
| `12`, `true` | a number, which has to be an integer, or a bool |
| `"#rrggbb"`, `"#rrggbbaa"` | the same color in both modes |
| `"color.x"` | a name of `colors` |
| `"font.x"` | a name of `fonts` |
| `"icon.x"` | a name of `icons`; not in a style |
| `"Align.Center"` | a value of an enum of `devkit_ui` |
| a record | a style, a `StateStyle` |

In a style:

- Each key is a `Prop`, as `padding_x` for `Prop::PaddingX`, and an array gives it
  several values: `border = ["color.divider", 2]`. `font` is for text.
- `states` has what changes in a state: `states.pressed.background = ...`. The
  states are `pressed`, `hovered`, `focused`, `selected`, `disabled` and
  `checked`, and `"selected|pressed"` is both at once. `font` cannot change.
- `corners` names the corners that `radius` rounds, as `"top_left|top_right"`,
  with `top`, `bottom`, `left`, `right` and `all` for several. `border_sides`
  names the sides with a border, as `"left"`, `"top|bottom"` or `"all"`.
- `animate = ["color|position", 150]` eases changes on the way to that style, of
  `color`, `opacity` and `position`, in milliseconds. `[]` eases nothing.

Equal styles of a theme are in the application once.

### Keyboards

`keyboards` has `text` and `number`, which become `Theme::keyboards`. Any other
name is one for `.keyboard`, as `resources::TOUCH_PORT_KEYBOARD` for `port` in
`touch`. `keys` has keys to share, which the bundled theme uses for its own.

```nickel
themes.touch (fun t =>
  let k = t.keyboards.keys in
  {
    keyboards.port = {
      height = 360,
      max_height = 0.33,
      layers = [
        {
          id = "main",
          columns = 3,
          layout = [
            ["1", "2", "3"],
            [".", "0", { label = "OK", custom = 1, role = "KeyRole.Primary" }],
            [0.75, k.backspace],
          ],
        },
      ],
    },
  })
```

- `height` is that of the whole panel, with the gaps, for every layer; the rows
  of a layer share it evenly. `max_height` limits it to that share of the
  screen's height, 1 by default.
- The first of `layers` shows first. `columns` is the width of a full row; a
  narrower one stays on the left.
- In a row, a string is a key that types it, a number is empty space that wide,
  and a record is a key:

| key | |
|---|---|
| `icon`, `label` | what it shows: an icon of the theme, or text. Without either it is blank |
| `action` | a `TextInput` to send, as `"TextInput.Backspace"`, or `"layer.x"` for the layer with that `id` |
| `insert` | the text it types |
| `custom` | a number, which the input gets as `TextInput::Custom` |
| `once` | of `layer.x`: `true` goes back after one character |
| `double` | of `layer.x`: the `id` that a double tap goes to |
| `width` | in columns, by quarters; default 1 |
| `role` | a `KeyRole`; default `KeyRole.Normal` |
| `repeat` | `true` repeats it while it is held |
| `font`, `style` | `"font.x"` for the label, and a style in place of the role's |

A key has one of `action`, `insert` and `custom`.

## In a partition

If the target has a [partition](partitions.md) of type `resources`, the resources
of all its crates go there, except those with `embed = true`:

```nickel
partitions = [
  { name = "app", type = "app", size = 0x200000 },
  { name = "assets", type = "resources", size = 0x200000 },
],
```

Without one, as in tests on the host, they are in the application. The code is
the same for both:

```rust
resources::mount();
list.image(0, 0, &resources::PICTURE, tint);
```

- There can be one such partition, of any name. `devkit flash` and `devkit run`
  write it. The build fails if it is too small.
- Each crate calls the `mount()` of its own resources, before drawing. It maps
  them for good, and returns false, after an error log, if they cannot be mapped
  or another build wrote the partition. If they are in the application, it does
  nothing and returns true.
- Until then, a font has its metrics but no glyphs, and an image its size but no
  pixels: `get()` is `None`, and a display list leaves it out. `embed` is for
  what has to be drawn even if `mount()` fails.

## What is made again

The CLI puts what it makes in `target/devkit/resources/<crate>/`, for all targets
and profiles. Each font and image is made on its own, several at a time, and only
again when its files, the value of the definition or `devkit-resgen` change; the
image for a partition when one of its entries does. The generated crate, which
has the data, is not compiled again for changes to the code that uses it.

## Binary format

All values are little-endian. `crates/lib/gfx/src/format.rs` is the definition, which
the tool shares.

A font is a header of 40 bytes (`DKFN`, version, `bpp`, flags, pixel size, line
metrics, then the glyph count and the offsets of the tables), a sorted table of
`u32` code points, a record of 12 bytes per glyph and the glyph data. A record's
`bitmap` is the offset into the data, with bit 31 set if the glyph is
compressed. Those that do not get smaller are raw: `bpp` bits per pixel, without
padding between rows.

The compression is that of LVGL's fonts: every row is XORed with the row above
it, a value takes `bpp` bits, and a value equal to the one before starts a run,
where each further repeat is a 1 bit, a 0 bit ends it, and the 11th repeat is
followed by a count of 6 bits. The count ends on a value, not on a repeat, and
that value does not start a run, even if it is equal to the one before. The data
ends with two zero bytes, as the decoder reads 24 bits at a time.

An image is a header of 20 bytes (`DKIM`, version, format, size, stride in
pixels, data length), with the pixels at offset 64.

A partition holds an image for each crate, one after the other. An image is a
header of 44 bytes (`DKRP`, version, two zero bytes, the length of the image, the
SHA-256 of everything after the first 64 bytes), then the binaries of its
entries, fonts then images in the order of their names, each on a multiple of 64
bytes, as is the length. The application has the first 64 bytes, by which it
finds the image, and the offset and length of each entry.
