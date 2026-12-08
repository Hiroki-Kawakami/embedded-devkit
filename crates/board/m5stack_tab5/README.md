# board-m5stack-tab5

M5Stack Tab5, with an [ESP32-P4](../../soc/esp32p4/README.md) of revision 1.x,
16 MB of flash, 32 MB of PSRAM in the SoC's package and a 40 MHz crystal. Its
USB-C port is the SoC's USB Serial/JTAG controller. It extends
[`generic_esp32p4`](../generic_esp32p4/README.md), with the size of the flash,
`psram-type` set to `ap-hex` for the PSRAM, and `console` set to `usb`.

## Console

That of [`generic_esp32p4`](../generic_esp32p4/README.md#console).

## Pins

| | |
|---|---|
| GPIO31, GPIO32 | SDA and SCL of the I2C bus of the IO expanders (0x43 and 0x44), the touch controller and other devices |
| GPIO23 | the interrupt of the touch controller |
| GPIO24, GPIO25 | USB |

## Devices

`init` moves the console to a [device](../../core/docs/device.md), and registers
no other devices.
