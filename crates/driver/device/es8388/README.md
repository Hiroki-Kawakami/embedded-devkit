# driver_es8388

ES8388, an audio codec with I2S for the sound and I2C for the control, at
`ADDRESS_LOW` (0x10) or `ADDRESS_HIGH` (0x11) by its CE pin, up to 100 kHz. It is
a `Codec` of [`driver_i2s_audio`](../../generic/i2s_audio/README.md). Only its
DAC is supported, not its ADC.

`Es8388::new(device, outputs)` takes the pins that are used, such as
`LOUT1 | ROUT1`. The chip follows the clocks, with an MCLK of 256 times the rate.

| | |
|---|---|
| rates | 8 to 96 kHz |
| samples | 16, 24 and 32 bits, in the format of Philips |
| channels | mono and stereo |
| gain | -96 to 0 dB in steps of 0.5 dB, with fades |
| mute | with fades: 16 ms at 48 kHz, 96 ms at 8 kHz |

## Noise

- The reference voltages come up in `new`, which takes 0.13 s if the chip was
  off, and stay on. The chip keeps them over a reset of the SoC, and `new` then
  leaves them as they are.
- Without MCLK, the DAC puts out noise of full scale while the drivers of the
  output pins are on, muted or not. They are only on while the clocks run.
- Turning the drivers on is heard on what is connected to them, for up to 50 ms,
  which `enable_output` waits for before an amplifier may be turned on.
