# Resources

Fonts, icons and images for [`devkit_gfx`](../crates/gfx/README.md) are made at
build time, from SVG, TTF/OTF and PNG files and a definition in
[Nickel](https://nickel-lang.org). Only those are checked in.

## Usage

The `devkit.ncl` of an application, or of any other crate, names the definition,
relative to its directory. The crate needs `devkit_gfx`.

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

A function from what is bundled with the tool to a record of `font` and `image`,
each with its entries by name. The names are identifiers, and a font and an image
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

All values are little-endian. `crates/gfx/src/format.rs` is the definition, which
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
