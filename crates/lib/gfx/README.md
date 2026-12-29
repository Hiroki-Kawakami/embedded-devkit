# devkit_gfx

2D rendering into memory, on any chip and on the host. Memory comes from the
allocators passed in; output goes to a `Surface` over any memory. Fonts and
images are [resources](../../../docs/resources.md) made at build time.

```rust
static BODY: FontChain = FontChain::new(&[&resources::BODY_24, &resources::JP_24]);

let mut glyphs = GlyphCache::new_in(128 * 1024, Caps::EXTERNAL);
let mut masks = MaskCache::new_in(64 * 1024, Caps::EXTERNAL);
let mut run = TextRun::new();
run.layout(&BODY, "Download", &TextOptions::default());

let mut list = DisplayList::new();
list.fill(screen, Color::hex(0xffffff));
list.round_rect(button, 12, Color::hex(0x2196f3));
list.text(24, 20, &run, Color::hex(0x1d2126));

let mut prepared = Prepared::new();
prepared.prepare(&list, damage.regions(), &mut glyphs, &mut masks);
let surface = unsafe { Surface::new(strip_ptr, stride, strip) };
draw::<Rgb565, _, _, _>(&list, &prepared, &mut ClipStore::new(), &surface);
```

- `prepare` resolves the glyphs and masks of a frame and runs on one thread.
  `draw` only reads those, so several threads can draw disjoint surfaces at
  once, each with a `ClipStore` of its own. It must stay inside the regions
  given to `prepare`.
- They stay valid until the next `prepare`, and those of one frame must fit
  their cache. `Prepared::missing` counts what did not: such a glyph or shape is
  not drawn, and such a round clip stays square.
- `MaskCache` holds one mask for each radius (and stroke, for `border`), shadow
  and `Ring`, and frees the one unused for longest when over its limit. A mask
  takes 2r² bytes for a radius r, (2(2b + r) + 1)² for a shadow of blur b and
  12r² for a ring.
- A character no font of the chain has is a box as wide as the chain's `0`
  (half the size without one). Control characters and default-ignorable ones
  (zero-width joiners, variation selectors, ...) take no space. A kana followed
  by U+3099/U+309A is drawn composed.
- `TextRun::layout_cells` puts characters on a grid of fixed columns, each
  centered in the columns it spans, whatever its own advance.
- `Op::Shadow` leaves the middle of its rectangle unpainted, so something opaque
  must cover it.
- `Radius::only(Corners)` rounds some corners and leaves the others square, for
  every operation taking a radius; a shadow then needs a second mask, for the
  square ones. `border` runs along `Sides`; a rounded corner between an enabled
  and a disabled side ends the enabled one where the curve starts.
- Damage merges into at most `N` rectangles, and several rectangles covering
  75% promote to the full area.
- `Pixel` implements a pixel format: `Rgb565`, `Bgr888` (B, G, R in memory) and
  `Argb8888` (B, G, R, A, not premultiplied, for pictures laid over others).
- `line` and `polyline` stroke with round joins and ends; each pixel takes the
  coverage of its nearest segment. `polyline` borrows its points, relative to an
  origin, until the list is drawn.
- `ImageFormat` names byte formats in memory order (`Rgb888` is R, G, B;
  `Bgr888` is B, G, R) and word formats by the bits of a native-endian word
  (`Rgb565`, `Argb8888`); `Rgb565Be` is `Rgb565` with the high byte first in
  memory. `L1`/`L2`/`L4` put the leftmost pixel in the high
  bits. Its value is the one in resource binaries; refer to it by name. `draw`
  takes `L8`, `A8`, `Rgb565`, `Bgr888` and `Argb8888`; an `Image` in another
  format is left out of the list and counted by `DisplayList::skipped`.
- An `Image` holds any format for the writers that read one; its stride is in
  pixels, as a `Target`'s is.
- An `ImageResource` is an image made at build time. `get()` lends it as an
  `Image` once its pixels are there, and `DisplayList::image` takes either.
- `ImageBuf` owns its pixels, allocated from the given allocator on the given
  alignment and rounded up to a multiple of it. `image()` lends them as an
  `Image`; `reshape` gives them another size within the same memory.
  `ImageSource` lends an `Image` from behind an `Arc`, across threads.
- A `Target` is where a writer other than `draw` puts pixels: an area of the
  logical picture, turned by a `Rotation` onto the stored one, with the stride
  in pixels. Whoever holds it is the only writer there, and a writer refuses
  what it cannot do instead of working around it.
- `copy` puts an `Image` of the area's size into a `Target` on the CPU,
  turned as the target says; it takes the target's format, or `Rgb565` and
  `Rgb565Be` for each other.
- A `Raster` writes pixels itself. It runs on every thread that draws, each with
  its own part of the picture.
- `Surface::half` draws at half size: each pixel is the logical pixel at odd
  offsets from the area's top left, nothing averaged. A `Raster` there still
  runs at full size, one row piece at a time.
- `draw_from` draws from an operation on, in the clips open there. `overlap`
  finds what those operations paint inside a rectangle.
- `simd` has the pixel loops of translucent fills and of blending whole
  pictures, for other code that blends to give the same pixels. They run on the
  vector unit of chips that have one, so call them from threads only.

## Testing

```sh
devkit test devkit_gfx
```
