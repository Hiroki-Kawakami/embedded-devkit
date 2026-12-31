# driver_sim_audio

The audio output of the [simulator](../../../../docs/simulator.md#audio): an
[I2S bus](../../../devkit/README.md#hal) of one line, a codec without a control bus,
and a headphone jack, for [`driver_i2s_audio`](../../generic/i2s_audio/README.md).

```rust
let SimAudio { bus, codec, detect } = SimAudio::new(8000..=96_000)?;
let line = Transmitter::new(&SharedBus::new(bus), ())?;
AudioDevice::register(I2sAudio::new(line, codec, buffer)?, Routing { jack: detect })?;
```

The codec plays 16, 24 and 32 bits, in mono and stereo, at the rates that `new` is
given, up to 192 kHz. It has a gain from -96 to 0 dB and a mute, which both fade. The
`Routing` is the `OutputRouting` of the board, which switches a speaker and headphones
with `set_outputs`, and has `detect` tell whether the latter are in the jack. There is
one such output, so a second `new` is `InUse`.

`src/protocol.rs` has the registers, which the simulator shares.
