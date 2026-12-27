# devkit_image

Streaming image decode, resize, recolor and encode. Decoders pull bytes from a
`Stream` and hand back one row at a time, so an image never has to be held whole;
the resizer takes rows in and gives rows out on the same model.

Pixel formats are `devkit_gfx::ImageFormat`. Rows come and go as `L8`,
`Rgb888`, `Bgr888` or `Rgb565`; the resizer and the encoders refuse the others
with `Unsupported`. Each stage converts as it writes a pixel, so a picture
reaches a panel in the panel's format without a pass of its own:
`DecodeOptions::format` and `ResizeOptions::format` name what a decoder and a
resizer write.

Large buffers come from external memory where there is some, unless the options
name other `Caps`.

## Decoders

JPEG, PNG, BMP, GIF, TIFF and WebP. `open` picks one from the first bytes of the
stream; `sniff` looks at a header the caller already has; `Decoder::open` and the
concrete types (`JpegDecoder`, ...) take the format as given. Inflate and LZW come
from [`devkit_compression`](../compression/README.md).

```rust
let mut decoder = devkit_image::open(SliceStream::new(data), &DecodeOptions::default())?;
let info = decoder.info();
let mut row = vec![0; info.row_bytes()];
while decoder.next_row(&mut row)? {
    show(&row);
}
```

- `Stream::seek` is optional. A TIFF and a lossy WebP store their pixels out of
  order, so on a stream whose `can_seek` is `false` they return
  `Error::Unsupported`; everything else still works.
- A source that fails reads as the end of the stream, so the decoder reports
  `Truncated`.
- An ordinary BMP comes out bottom-up, in the order it is stored.
  `Decoder::bottom_up` says so, and `resize_decoder` places such rows upright; a
  caller of `next_row` turns them itself.
- WebP output matches libwebp byte for byte. A lossless WebP may copy from up to
  about a million pixels back, so its decoder keeps a window of that many
  pixels, 4 bytes each; a smaller picture is held whole.
- A progressive JPEG is read whole on the first `next_row`, which costs `w*h*2`
  bytes of coefficients per component, allocated one block row at a time. A
  truncated or damaged one keeps the scans that arrived.

## Resize

`Resizer` averages box areas on a downscale and is bilinear on an upscale, per axis,
and converts pixel formats in passing. `push_row` returns the rows it made ready,
which borrow the resizer, so the next push cannot overtake them:

```rust
let mut resizer = Resizer::new(info, &ResizeOptions { target_width: 640, target_height: 360, ..Default::default() })?;
for _ in 0..info.height {
    decoder.next_row(&mut src)?;
    let mut ready = resizer.push_row(&src)?;
    while ready.pop(&mut dst)? {
        show(&dst);
    }
}
let mut last = resizer.finish();
while last.pop(&mut dst)? {
    show(&dst);
}
```

- `resize_decoder` and `resize_buffer` do this for a whole picture and return a
  new `ImageBuf`. `resize_decoder_into` writes into the caller's memory at a
  stride, such as part of a larger picture.
- `resize_in_place` works on one buffer, for a picture that shrinks on every
  axis, and `resize_image_in_place` does it to an `ImageBuf`, which takes the new
  size.
- `DecodeOptions::target_width` lets JPEG do most of a large reduction while it
  decodes.
- `OrientedResizer` turns or mirrors the picture while it is resized, without a
  second full-size buffer. The target size is the oriented one. A row may land as
  a column, so its `pop` takes the whole destination and a stride.

### YCbCr planes

A JPEG or an opaque lossy WebP can lend its YCbCr samples as the file stores
them: `Decoder::plane_layout` tells how the chroma is subsampled and
`next_planes` hands over the rows finished since the last call, instead of
`next_row`. `PlanarResizer` resizes each plane at its own resolution and converts
to the output format once per output pixel. `resize_decoder` takes this path by
itself whenever the decoder has planes. Its output differs slightly from resizing
RGB rows, by no more than the RGB path differs from the source.

## Encoders

Both implement `Encoder`: `push_row`, then `finish`. `encode_buffer` and
`encode_stream` drive one over a whole picture.

- `JpegEncoder` is baseline, with the Annex K tables, integer only on its hot path.
  It writes to a `Sink` a few hundred bytes at a time, so neither side holds the
  whole image; `SliceSink` is a buffer, sized with `jpeg_buffer_upper_bound`, and a
  closure `FnMut(&[u8]) -> Result<()>` is a sink too. A sink's error is sticky.
- `RawEncoder` packs L8, I4, I1, RGB888 and RGB565 into a buffer at a fixed stride.

## Dither, recolor and QR codes

- `Ditherer` quantizes `L8` to N levels: Bayer 2/4/8 or error diffusion, integer
  only. `process_row_in_place` and `dither_in_place` work on one buffer.
- `Recolor` turns color into perceptual gray in two phases, so that a downscale
  between them stays photometrically correct: `to_intensity`, an `L8` resizer,
  then `finalize`.
- `qr_image` draws a QR code of the smallest version that holds the data.

## Pipeline

`pipeline::run` runs a producer and a consumer on two threads with a bounded ring
of rows between them, so that for instance decode and resize overlap with dither
and encode on two cores. The closures may borrow from the caller. An error on
either side aborts the other's wait, and the producer's error wins; otherwise the
consumer's result comes back. `pipeline::start` is the same for closures that own
what they use, and returns a `Job` to poll and join for that result.

## Tests

`devkit test devkit_image` runs the tests that need no files. `tools/test.sh`, in
the devShell, runs all of them: it has the generators in `tools` write pictures
with libjpeg, cwebp, ffmpeg and Pillow into a temporary directory first. BMP, GIF,
TIFF and WebP are held to what Pillow decodes the same file to.
