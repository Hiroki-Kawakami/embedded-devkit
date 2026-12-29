# devkit_compression

Streaming decompressors. Each one pulls its input through a `Source` and hands
out as many bytes as the caller asks for, resuming where it stopped on the next
call, so neither side ever holds a whole stream.

| type | what |
|---|---|
| `Source` | the input every decompressor takes, as `std::io::BufRead` shapes it; `&[u8]` is one |
| `Inflate` | DEFLATE inside a zlib (`start`) or gzip (`start_gzip`) wrapper, or bare (`start_raw`) |
| `Lzw` | variable-width LZW up to 12-bit codes, in the GIF and the TIFF variants |

```rust
let mut z = heap::zeroed_box::<Inflate>(caps)?;
let mut window = heap::zeroed_box::<Window>(caps)?;
z.start(&mut src)?;
let n = z.read(&mut src, &mut window, &mut out)?;
```

- Nothing here allocates. The 32 KB `Window` and the 16 KB `LzwWork` are the
  caller's, who knows which memory they belong in. `start` with the same buffer
  begins the next stream.
- The source and the buffers are arguments of `read`, not fields, so a decoder
  can hold them side by side with the `Inflate` without borrowing from itself.
- `read` fills `out`; fewer bytes than asked means the stream ended. A corrupt
  stream fails the call and every later one until `start`.
- A DEFLATE stream that runs out of input fails with `Truncated`; a bare one may
  also end quietly at a block boundary. A wrapped stream ends after its trailer:
  the Adler-32 of a zlib stream, the CRC-32 and length of a gzip member. One
  that does not match fails with `Corrupt`; `ended` is true only after it
  matched. The optional fields of a gzip header are skipped and its CRC checked.
- A `Source` whose `pending` is true has more input to come after what
  `fill_buf` returns. `Inflate` then returns what it has when the input runs
  out, and `ended` tells that apart from the end of the stream.
- Running out of input ends an LZW stream as an end-of-information code would,
  since writers often leave the code out. The caller tells a stream cut short by
  the number of bytes it got.

## Tests

`devkit test devkit_compression` runs the tests that need no files.
`tools/test.sh`, in the devShell, runs all of them: it has `tools/gen_fixtures.py`
write streams with Pillow into a temporary directory first.
