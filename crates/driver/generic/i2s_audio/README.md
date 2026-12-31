# driver_i2s_audio

An audio codec on a line of an [I2S bus of the HAL](../../../devkit/README.md#hal),
as the driver of an [audio device](../../../devkit/docs/device.md#audio). The
speakers and jacks behind it are those of the `OutputRouting` that it is registered
with.

```rust
let line = Transmitter::new(&bus, data_pin)?;
let buffer = Buffer { block: Duration::from_millis(5), blocks: 6 };
AudioDevice::register(I2sAudio::new(line, codec, buffer)?, routing)?;
```

| | |
|---|---|
| `Codec` | what a driver of a codec implements: its formats, gain and mute, and the steps to power it, set a format and turn its outputs on |
| `Buffer` | how much is buffered, in blocks |

The device has the formats that both the line and the codec have, and the gain
and the mute of the codec. `codec()` is for what only that codec can do.

## Order

To open, the codec is powered and set up, then the clocks start, then the codec
turns its outputs on. Closing goes the other way, so that the clocks run
whenever the outputs are on. The device is muted all the while. To change the
format, the outputs go off while the clocks stop.

## Buffer

The memory is internal, allocated as the device opens and freed as it closes.
What is written first, and after what was written has run out, is heard about a
whole buffer later. In between there is silence. `Error::NoMemory` tells that the
memory is not there, `Error::InUse` that another line of the bus runs at another
rate.
