# driver_pi4ioe

PI4IOE5V6408, an I/O expander of 8 pins on I2C, at `ADDRESS_LOW` (0x43) or
`ADDRESS_HIGH` (0x44) by its ADDR pin, up to 400 kHz. Its pins are GPIO pins of
[the HAL](../../../devkit/README.md#hal).

| | |
|---|---|
| `Pi4ioe::new(device, modes)` | resets the chip, and sets each pin up as an input, with or without a pull, or as an output at a level |
| `output(pin)`, `input(pin)` | take a pin of that mode, once, as an `OutputPin` or an `InputPin` |

Outputs have their levels before they drive, and keep them when the pin is
dropped. Setting one writes the output register only if it changes. Interrupts
stay masked: waiting for a pin is not supported yet.
