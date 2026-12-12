# driver_gpio_button

Buttons on input pins of the HAL, as one `input` device. Each `Button` has its
pin, its `Key` and whether it is active low; the board sets the pulls when it
makes the pins.

```rust
Input::register(GpioButtons::new(buttons));
```

`new` takes pins that can wait for a change (`WaitPin`), and waits until one
does. `polled(buttons, period)` takes any input pins and reads them every
`period` while nothing goes on, with `sleep_aligned`.

It reports levels: a level counts once it has held for the debounce, 20 ms, and
the event has the time it began. Double clicks have an interval of 300 ms and
long presses take 800 ms, unless a subscription asks for others. `debounce`,
`double_click` and `long_press` change these.
