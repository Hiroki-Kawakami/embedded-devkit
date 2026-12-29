# driver_i2s_audio

An audio codec on a line of an [I2S bus of the HAL](../../../devkit/README.md#hal),
with the speakers and jacks behind it, as an
[audio device](../../../devkit/docs/device.md).

```rust
let line = Transmitter::new(&bus, data_pin)?;
let buffer = Buffer { block: Duration::from_millis(5), blocks: 6 };
let detect = PinDetect::polled(pin, true, Outputs::HEADPHONE, Duration::from_millis(200));
AudioDevice::register(I2sAudio::new(line, codec, routing, buffer)?.with_detect(detect))?;
```

| | |
|---|---|
| `Codec` | what a driver of a codec implements: its formats, gain and mute, and the steps to power it, set a format and turn its outputs on |
| `Routing` | what a board implements: which outputs there are, and how they are switched |
| `Buffer` | how much is buffered, in blocks |
| `Detect` | tells which outputs are connected: `PinDetect::new` waits for a pin to change, `PinDetect::polled` reads it every so often |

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
