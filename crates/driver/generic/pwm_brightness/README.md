# driver_pwm_brightness

How bright a display is, by the duty of a PWM of
[the HAL](../../../devkit/README.md#hal), as for a backlight: a `Brightness` of
the [display](../../../devkit/docs/device.md#display) that its driver takes.

`PwmBrightness::new(pwm, &Config { min_duty, max_duty })` maps levels 1 to 100
from `min_duty`, the dimmest that is still on, to `max_duty`, or the PWM's
maximum, on a square curve, each level a duty above the one below. Level 0 is a
duty of 0. The PWM is left as it is until the first level.
