# driver_es7210

ES7210, an ADC for four microphones with I2S for the sound and I2C for the
control, at one of `ADDRESSES` (0x40 to 0x43) by its AD0 and AD1 pins, up to
100 kHz. It is an `InputCodec` of
[`driver_i2s_audio`](../../generic/i2s_audio/README.md).

The inputs are `MIC1` to `MIC4`, by the names of their pins. The chip follows the
clocks, with an MCLK of 256 times the rate.

| | |
|---|---|
| rates | 8 to 96 kHz |
| samples | 16 bits, in the format of Philips |
| slots | 4 in each frame, whichever inputs are recorded: MIC1, MIC3, MIC2, MIC4 |
| gain | 0 to 36 dB in steps of 3 dB, for each input |

Only the inputs that are recorded are powered. As the bias of the microphones
comes up, there is silence and then a thump, which `enable_input` waits for:
opening takes 0.17 s.
