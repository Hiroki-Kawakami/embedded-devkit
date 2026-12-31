# devkit_audio

Processing of PCM audio — EQ, gain, mixer, resampler, FIFO, drift control and
codecs — in modules that each work on their own, `graph` to wire them together,
and `Output` and `Input` to play and record on audio devices.

## Sample formats

Modules exchange interleaved `i16` or `i32`, chosen by the module's type:
`Eq<i32>`, `fifo::new::<i16>()`. `i32` holds 24-bit PCM (full scale `1 << 23`)
with 8 bits of headroom, so a boost in one module survives into the next; `i16`
saturates at every module boundary. Inside a module the arithmetic is always
wide. `convert` translates to and from the interchange layouts (16-bit, packed
24-bit, full-range 32-bit) at the edges. To change the format, create the module
again.

## Memory

Every module allocates at creation only, from the heap `Caps` in its config, and
returns `Error::NoMemory` when a heap is full.

## Threads

A module and its control are created together:

```rust
let (mut eq, control) = Eq::<i32>::new(&EqConfig { channels: 2, enabled: true, ..Default::default() })?;
control.set_biquads(&[Biquad::peaking(48000, 1000.0, 1.0, 6.0)])?;
eq.process_in_place(&mut pcm);
```

`EqControl`, `GainControl`, `MixerControl` and `ResamplerControl` are `Clone +
Send`, and their setters are safe from any thread. `process` picks the new values
up at its next call and never waits for a setter. `reconfig` and `process` take
`&mut self`, so they cannot run at the same time.

A FIFO has one `Writer` and one `Reader`, either of which may block.

## Graph

A graph is made of push and pull sections:

- `add_input` starts a push section: `Graph::write` runs it on the caller's
  thread and returns once the sink has taken the data, so a sink that blocks
  paces the writer.
- `add_source` (a read closure) and a FIFO's output start pull sections:
  `Graph::read` pulls through them from a node with no consumer.
- A node with one input takes that input's direction. A node with several inputs
  may have at most one push input: with one it is part of the push section and
  pulls its other inputs by the same frame count, without one it is a pull node.
- A FIFO is the only node that turns push into pull. A sink and a fed FIFO need a
  push input; a pull node feeds at most one consumer.

`GraphBuilder::build` checks these rules and reports any mistake made while
adding nodes. The graph owns the modules moved into it; their controls stay with
the caller. Example: background music written from a decoder loop, mixed with a
microphone captured on its own clock.

```rust
let mut g = GraphBuilder::new(&GraphConfig::default());
let bgm = g.add_input::<i16>(1);
let mic = g.add_fifo(mic_reader);                      // fed by mic_writer.write()
let rs = g.add_resampler(mic, resampler, Some(drift));
let mix = g.add_mixer(&[bgm, rs], mixer);
g.add_sink::<i16>(mix, |pcm| write_to_device(pcm));
let mut graph = g.build()?;

loop {
    let n = decode(&mut pcm);
    graph.write(bgm, &pcm[..n])?;                      // blocks in write_to_device
}
```

A resampler given a drift steers its ratio from the fill level of the FIFO
upstream of it. The drift holds while that FIFO is filling to its prefill, and
starts over after `flush`. A drift with a skip threshold also cuts a level that
jumped far above the target back to it, through the FIFO's `skip`, keeping the
rate it has learned.

`add_output` makes a stream of an output the sink of a graph.

## Outputs

An `Output` is what an [audio device](../../devkit/docs/device.md#audio) plays
through. There is one for each device, for as long as that is registered, and its
settings also apply to later streams.

```rust
let output = Output::of(&AudioDevice::first().unwrap());
output.set_volume(60);
let format = audio::Format { rate: 48_000, sample: audio::Sample::S16, channels: 2 };
let mut stream = output.open(format)?;
stream.write(&pcm)?;
stream.close()?;
```

The PCM of a stream goes through the correction and the volume to the device.
`open`, `write`, `drain` and `close` block, and must not be called on the thread
of the drivers; each has an `_async` form. The format has to be one of the device.
Samples are `i16` for a device format of S16, and `i32` for S24 and S32.

- **Volume.** From 0, silence and where it starts, by way of 100, which leaves the
  PCM as it is, to 150, which amplifies it by 6 dB; linear in dB. `set_volume` and
  `set_muted` return at once, and what the hardware does not take is only logged.
- **Start and end.** The device is muted, if it can be, but for what a stream
  plays from its first write on, which fades in. `close` plays to the end.
  Dropping the stream does not wait: what was not played yet fades out if the mute
  of the device fades, else it plays to its end. Another stream can open at once.

An app's own EQ is a module before the stream, not a part of the output.

### Boards

What suits the hardware is up to the board, which may set it in a callback of
`AudioDevice::watch`:

```rust
const HEADPHONE: Correction =
    Correction { filters: &[Filter::LowShelf { hz: 150.0, q: 0.707, db: 6.0 }], mono: false };
const SPEAKER: Correction = Correction { filters: &[], mono: true };

let watch = AudioDevice::watch(|device, event| {
    let output = Output::of(device);
    match event {
        Event::DeviceAdded | Event::HeadphoneRemoved => output.set_correction(&SPEAKER),
        Event::HeadphoneInserted => output.set_correction(&HEADPHONE),
        _ => {}
    }
});
```

- **`set_correction`** takes filters by their frequencies, at any rate, and whether
  all channels play their average, for a speaker that has only one of them. The
  default is neither. It also applies while a stream plays. An application can turn
  off the filters, but not `mono`, with `set_correction_eq_enabled`.
- **`configure`** takes how the volume is made and how long the device stays open
  after a stream. `Software` is the default. With `Hardware` the gain and the mute of
  the device make it, up to 0 dB; on a device without a gain that is `Unsupported`,
  and nothing changes. With a `close_delay` the device plays silence after a stream,
  and another one of the same format starts without the noise and the time that the
  hardware takes to start. Meanwhile the device is `InUse` for others, but closes for
  an [`Input`](#inputs) that needs the clocks at another rate.

## Inputs

An `Input` is what an [audio input](../../devkit/docs/device.md#inputs) records
through. There is one for each device, for as long as that is registered.

```rust
let input = Input::of(&AudioInput::first().unwrap());
input.set_gain(Source::MICROPHONE, 30.0)?;
let sources = &[Source::MICROPHONE, Source::REFERENCE];
let mut stream = input.open(&InputConfig { rate: 48_000, sample: audio::Sample::S16, sources })?;
stream.read(&mut pcm)?;
stream.close()?;
```

`open`, `read` and `close` block as those of outputs do, and each has an `_async`
form. What a stream can record is up to the device, and samples are as for outputs.

- **Gain.** `set_gain` is for one source, applies to the open stream and to later
  ones, and returns at once. Sources without one have that of the board.
- **Clocks.** If an output has the clocks at another rate only for its
  `close_delay`, or for the end of a stream that was dropped, `open` closes it. One
  that a stream plays on makes it fail with `InUse`. Inputs that are opened without
  an `Input` get that in both cases.

## Codecs

Decoders and encoders take one encoded frame at a time; containers are parsed by
the caller. A concrete decoder has a `decode` typed for its samples, and the
`Decoder` and `Encoder` traits take `PcmMut`/`Pcm` for a caller that picks the
codec at run time.

| module | |
|---|---|
| [`aac`](docs/aac.md) | AAC-LC, HE-AAC v1 and v2 |
| [`mp3`](docs/mp3.md) | MP3 and MP2 |
| [`opus`](docs/opus.md) | Opus |
| [`flac`](docs/flac.md) | FLAC |
| [`alac`](docs/alac.md) | ALAC |
| `adpcm` | IMA ADPCM in the WAV block layout (format tag 0x11), also encoded |

## Tests

`devkit test devkit_audio` runs the tests. They build their own FLAC, ALAC and
ADPCM frames; of MP3 they cover headers, errors and silence, and of AAC and Opus
nothing.
