# driver_gt911

GT911, a touch controller of up to 5 fingers on I2C, as a
[touch device](../../../devkit/docs/device.md#surfaces). It is at `ADDRESS_HIGH`
(0x14) or `ADDRESS_LOW` (0x5D) by the level of its INT pin as its reset ends,
which the board sees to, up to 400 kHz.

```rust
Input::register(Gt911::new(device, mapping).await?.with_interrupt(int))?;
```

`new` reads the size, the number of fingers and how INT signals from the chip's
configuration. With `with_interrupt(pin)`, it reads the chip only when INT
signals a sample, as rising, falling, low or high as configured; without, every
`POLL_PERIOD` (10 ms), with `sleep_aligned` while nothing touches. A read
clears the chip's sample even if it fails, or the chip would report no other.
