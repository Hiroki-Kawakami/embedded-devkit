# media_engine

Hardware that works on pictures in memory: it transforms, blends and fills
them, and decodes JPEG files. Pictures are the `Image` and `Target` of
[`devkit_gfx`](../gfx/README.md). Which hardware does it depends on the SoC:

| SoC | |
|---|---|
| ESP32-P4 | all of it, on the [PPA](../../soc/esp32p4/README.md#ppa) and the [JPEG codec](../../soc/esp32p4/README.md#jpeg) |
| the [simulator](../../../docs/simulator.md)'s | all but JPEG and YUV, on the [blitter](../../soc/sim/README.md#blitter) |
| others, and the host | `Error::Unsupported` for everything |

Nothing falls back to the CPU: what the hardware cannot do is
`Error::Unsupported`.

## Transform, blend, fill

```rust
let mut slot = Slot::new();
let placement = Placement { rotation: Rotation::R90, scale_x: 0.5, scale_y: 0.5, ..Placement::at(20, 40) };
transform(&Transform::new(picture, placement), &mut target, &mut slot)?.await?;
fill(&Fill { rect, color }, &mut target, &mut slot)?.wait()?;   // in a thread without an executor
```

- Each returns a `Job`, which borrows the pictures and a `Slot`, its place in
  the queue, so that nothing is allocated. Jobs at the same time need a slot
  each. Transforms run in the order they came, as blends and fills do, and the
  two kinds next to each other if the hardware can.
- **A job must not be leaked**, as by `mem::forget`: the hardware would go on
  writing memory that is no longer borrowed. Dropping one takes it out of the
  queue, or blocks until it ends.
- Coordinates, turns and mirrors are those of the target's logical picture, to
  which the target's own rotation is added. `blend` refuses a target that is
  rotated.
- A transform is cut off at the area of the target, to whole pixels of the
  source, so that a scaled picture may end up to one scaled pixel before the
  edge. `blend` and `fill` have to be inside.
- The caches are written back and dropped as needed. While a job runs, the CPU
  must not write to a cache line that the job writes to, also not beside the
  picture.

## JPEG

```rust
let mut decoder = Decoder::new(ImageFormat::Rgb565, Yuv { range: YuvRange::Full, ..Default::default() })?;
let header = Header::parse(&[file])?;
decoder.decode(&[file], &mut target)?.await?;

let mut strips = decoder.strips(&[file], &mut buffers)?;
while let Some(strip) = strips.next().await? {
    // strip.rows() rows of strip.image(), from row strip.y() of the picture
}

decoder.render(&[file], &mut buffers, &placement, &mut target)?.await?;
```

- Files are baseline JPEG: gray, which decodes to `L8`, or in color with 4:4:4,
  4:2:2 or 4:2:0, which decodes to `Rgb565`, `Rgb888` or `Bgr888`. They may be
  in several pieces, which are not joined, except for a header that does not
  end in the first one. Files without Huffman tables, as in motion JPEG, use the
  standard ones.
- Pictures are decoded in whole MCUs, `padded_width` by `padded_height` of the
  header. The target of `decode` has rows of just `padded_width`.
- `strips` and `render` need only one or two buffers, aligned to
  `BUFFER_ALIGN`. A strip is a multiple of 16 rows, as many as fit. The buffer
  of a `Strip` is not written until it is dropped; with two, the hardware
  decodes into the other meanwhile.
- `render` lays each strip into the target as soon as it is decoded, without
  waiting for a thread. The edges of the strips have to land on whole rows of
  the target: with a scale of n/16, they have to be a multiple of
  16 / gcd(16, n) rows from the top of `src_rect`. Otherwise it is
  `InvalidArgument`.
- `set_timeout` sets how long the hardware may go without progress, 200 ms at
  first. A file that is cut off fails by it.
- What `decode`, `strips` and `render` return stops the hardware when it is
  dropped. As a job, it must not be leaked.

## Backends

`src/backend/` has a module for each SoC, which turns operations that are
checked and in stored coordinates into those of the SoC's drivers.
`Laying::plan`, which makes the operation of a strip, runs in interrupt
context, so nothing in it may use floating point or allocate.

## Testing

```sh
devkit test media_engine
```

They cover where pictures land, how they are cut and the headers of files, not
the hardware. `examples/media_engine` shows the operations on a display.
