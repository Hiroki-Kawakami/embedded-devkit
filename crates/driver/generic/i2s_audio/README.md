# driver_i2s_audio

Audio codecs on the lines of an [I2S bus of the HAL](../../../devkit/README.md#hal),
as the drivers of [audio devices and inputs](../../../devkit/docs/device.md#audio).
The speakers and jacks behind them are those of the `OutputRouting`, and the
microphones those of the `InputRouting`, that they are registered with.

```rust
let buffer = Buffer { block: Duration::from_millis(5), blocks: 6 };
let line = Transmitter::new(&bus, data_out)?;
AudioDevice::register(I2sAudio::new(line, codec, buffer)?, output_routing)?;
let line = Receiver::new(&bus, data_in)?;
AudioInput::register(I2sAudioInput::new(line, adc, buffer)?, input_routing)?;
```

| | |
|---|---|
| `Codec` | what a driver of a codec that plays implements: its formats, gain and mute, and the steps to power it, set a format and turn its outputs on |
| `InputCodec` | the same for one that records, with the slot in a frame that each of its inputs is in |
| `Buffer` | how much is buffered, in blocks |

A device has the formats that both the line and the codec have, and the gain and
the mute of the codec. `codec()` is for what only that codec can do.

## Order

To open, the codec is powered and set up, then the clocks start, then the codec
turns its outputs or inputs on. Closing goes the other way, so that the clocks run
whenever those are on. The device that plays is muted all the while. To change its
format, the outputs go off while the clocks stop.

## Recording

The line receives all slots of the codec, and reads take those of the inputs that
are recorded, in the order in which the routing added them. What came before the
codec was ready is dropped.

## Buffer

The memory is internal, allocated as the device opens and freed as it closes.
What is played first, and after what was written has run out, is heard about a
whole buffer later. In between there is silence. What is recorded can be read
after each block, and is lost once it is a whole buffer old. `Error::NoMemory`
tells that the memory is not there, `Error::InUse` that another line of the bus
runs at another rate.
