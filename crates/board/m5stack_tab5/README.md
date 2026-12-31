# board_m5stack_tab5

M5Stack Tab5, with an [ESP32-P4](../../soc/esp32p4/README.md) of revision 1.x,
16 MB of flash, 32 MB of PSRAM in the SoC's package and a 40 MHz crystal. Its
USB-C port is the SoC's USB Serial/JTAG controller. It extends
[`generic_esp32p4`](../generic_esp32p4/README.md), with the size of the flash,
`psram_type` set to `ap-hex` for the PSRAM, `console` set to `usb`, and
`usb_pins` set to `gpio24_25`.

## Console

That of [`generic_esp32p4`](../generic_esp32p4/README.md#console).

## USB

The ports are those of [`generic_esp32p4`](../generic_esp32p4/README.md#usb): the
full-speed one is USB-C, and the high-speed one USB-A.

- **USB-C** cannot supply 5 V. As a host, it needs them from elsewhere. The USB
  Serial/JTAG controller loses it while a device is connected or a host started.
- **USB-A** supplies 5 V only while its host is started. Do not plug in what
  supplies 5 V itself then: the switch does not block it while it is on.

## Pins

| | |
|---|---|
| GPIO31, GPIO32 | SDA and SCL of the I2C bus of the IO expanders (0x43 and 0x44), the touch controller, the IMU, the audio codec, the ADC of the microphones and other devices |
| GPIO30, GPIO27, GPIO29, GPIO26, GPIO28 | MCLK, BCLK, WS, the data to the audio codec and that from the ADC of the microphones, on I2S0 |
| GPIO22 | the backlight, by PWM |
| GPIO23 | the interrupt of the touch controller |
| GPIO24, GPIO25 | USB |
| GPIO12, GPIO13, GPIO11 to GPIO8 | CLK, CMD and DAT0 to DAT3 of the ESP32-C6, on slot 1 of the SD/MMC host |
| GPIO43, GPIO44, GPIO39 to GPIO42 | CLK, CMD and DAT0 to DAT3 of the microSD slot, on slot 0 of the SD/MMC host |
| GPIO15 | EN of the ESP32-C6, low in reset |
| LDO VO3 | the PHY of MIPI DSI, at 2.5 V |
| LDO VO4 | the pins of the microSD slot, at 3.3 V |

| IO expander 0x43 | | IO expander 0x44 | |
|---|---|---|---|
| 0 | RF_INT_EXT_SWITCH, low | 0 | WLAN_PWR_EN, high |
| 1 | SPK_EN, low until the speaker is used | 3 | USB5V_EN, low until the USB host starts |
| 2 | EXT5V_EN, high | 4 | PWROFF, low |
| 4 | LCD_RST, high | 5 | CHG_QC_EN_N, low |
| 5 | TP_RST, high | 6 | CHG_STAT, input |
| 6 | CAM_RST, high | 7 | CHG_EN, low |
| 7 | HP_DET, input: high with headphones in | | |

The other pins are inputs.

## Devices

`init` moves the console to a [device](../../devkit/docs/device.md), sets up the
IO expanders, resets the LCD and the touch panel, and registers the display, the
touch panel, the IMU, the audio output and input, the microSD slot and the Wi-Fi
of the ESP32-C6 with its station's network interface.

The body is upright in portrait, as the LCD's picture is before it is turned.

The ESP32-C6 is [`driver_esp_hosted`](../../driver/device/esp_hosted/README.md),
on four data lines at 40 MHz with the internal pull-ups. The second IO expander
powers it, and GPIO15 holds it in reset until its Wi-Fi starts. Its firmware
has to speak esp-hosted 2.12.

The microSD slot is [`driver_sd_card`](../../driver/generic/sd_card/README.md),
on four data lines at 40 MHz with the internal pull-ups. It has no detection
pin. A card of 16 GB reads 17 MB/s in parts of 64 KB, and 15 MB/s while the
Wi-Fi scans. It shares the SD/MMC host with the ESP32-C6, whose commands go
through while the card programs, but wait while it pauses amid a write: a round
trip of 19 ms took up to 171 ms.

The LCD is one of three, told apart by the touch panel that comes with it:

| touch panel | LCD |
|---|---|
| ST712x at 0x55, version 1 | ST7121 |
| ST712x at 0x55, another version | ST7123 |
| GT911 at 0x14 | ILI9881C |

The GT911 takes 0x14 from its interrupt pin, held high as its reset ends, which
`init` does. The display is [`driver_mipi_dsi_display`](../../driver/generic/mipi_dsi_display/README.md)
on the SoC's DSI host, 720x1280 at 294 ppi, with the backlight on GPIO22 at
5 kHz and 12 bits, from a duty of 1300, below which it gets no dimmer. It is off
until the application sets a brightness.

The display streams with all three, after power-on and after resets.

The touch panel is [`driver_gt911`](../../driver/device/gt911/README.md) or the
touch of [`driver_st712x`](../../driver/device/st712x/README.md), read when its
interrupt on GPIO23, pulled up, signals. Both report 720x1280 and cover the
screen as it is: X and Y of the chip are those of the display, from 0 to 720
and to 1280.

The IMU is [`driver_bmi270`](../../driver/device/bmi270/README.md) at 0x68, at
400 kHz. Its X points left on the body, its Y up and its Z back.

The audio output is [`driver_i2s_audio`](../../driver/generic/i2s_audio/README.md)
with [`driver_es8388`](../../driver/device/es8388/README.md) at 0x10, from 8 to
96 kHz, with a buffer of 30 ms. The headphone jack is on both outputs of the
codec, and cannot be turned off; the speaker is on the left one, through an
amplifier that SPK_EN turns on. HP_DET is read every 200 ms. The amplifier drops
the first 150 ms after it is turned on, so opening the device for the speaker
takes 200 ms.

`init` sets up the [`Output`](../../lib/audio/README.md) of the device: its
volume is in software, it stays open for 5 s after the last stream, as headphones
click when the codec turns its outputs on or off, and its correction follows the
jack: mono for the speaker, and an equalizer for headphones.

The audio input is the same driver with
[`driver_es7210`](../../driver/device/es7210/README.md) at 0x40, from 8 to 96 kHz
with 16 bits and a buffer of 30 ms, on the clocks of the output. Starting takes
175 ms. Any of its sources can be recorded at once:

| source | input | gain |
|---|---|---|
| `MICROPHONE_LEFT` | MIC1 | 24 dB unless set |
| `MICROPHONE_RIGHT` | MIC2 | 24 dB unless set |
| `HEADSET` | MIC4 | 24 dB unless set |
| `REFERENCE`, the left output of the codec | MIC3 | 0 dB |

A tone from the speaker at a volume of 90 with a peak of 9000 was recorded with 1700
by the left microphone of one Tab5 and 9400 by that of another, 2900 and 27600 by
the right ones, and 2300 by the references. Playing and stopping while recording
lost no frames.
