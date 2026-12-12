# driver_gpio_led

An LED on an output pin of the HAL, as a `led` device of one `OnOff` LED. It
leaves the pin as the board made it until the first write.

| | |
|---|---|
| `GpioLed::sync(pin, active_low)` | a `SyncOutputPin`, written at once |
| `GpioLed::new(pin, active_low)` | any `OutputPin`, written under a lock |
