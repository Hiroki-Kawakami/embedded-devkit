# driver_bmi270

BMI270, an accelerometer and a gyroscope of three axes each, on I2C, as a
[sensor](../../../devkit/docs/device.md#sensors). It is at `ADDRESS_LOW` (0x68)
or `ADDRESS_HIGH` (0x69) by the level of its SDO pin, up to 1 MHz.

```rust
Sensor::register(Bmi270::new(device, Some(mount)).await?)?;
```

`new` resets the chip, which then rests. The first subscription loads the 8 KB
[configuration](config/README.md) that the chip needs to measure, which takes
about 0.2 s at 400 kHz, and the chip keeps it while it rests again. After an
error, the driver resets and loads the chip anew, every second until that works.

| | |
|---|---|
| rate | 25, 50, 100, 200, 400, 800 or 1600 Hz, the slowest that is fast enough |
| acceleration | 2, 4, 8 or 16 g, 8 g unless a subscription asks |
| angular rate | 125, 250, 500, 1000 or 2000 degrees per second, 2000 unless a subscription asks |

The driver reads a sample at a time, at the period asked for, and does not use
the FIFO or the interrupt pins. A read takes about 0.55 ms of the bus at 400 kHz,
so 1600 Hz leaves next to nothing of it to others.
