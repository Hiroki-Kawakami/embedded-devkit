# Math

`devkit::math` has the functions of `f32` that `core` lacks: what C's `math.h`
has, under the names that `std` has for them. They are written in Rust, and need
no library.

```rust
use devkit::math::{atan2_fast, sin_cos, sqrt};

let (sin, cos) = sin_cos(angle);
```

| | |
|---|---|
| angles | `sin`, `cos`, `sin_cos`, `tan`, `asin`, `acos`, `atan`, `atan2` |
| hyperbolas | `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh` |
| powers and logarithms | `exp`, `exp2`, `exp_m1`, `ln`, `log2`, `log10`, `ln_1p`, `powf`, `sqrt`, `cbrt`, `hypot` |
| whole numbers | `floor`, `ceil`, `trunc`, `round`, `round_ties_even`, `round_to_i32` |
| fixed point | `mulh` |
| parts | `frexp`, `ldexp`, `ilogb`, `modf`, `remainder`, `remquo`, and `%` of the language for `fmod` |
| others | `mul_add`, `erf`, `erfc`, `gamma`, `ln_gamma` |
| approximations | `sin_fast`, `cos_fast`, `sin_cos_fast`, `atan2_fast`, `exp_fast`, `exp2_fast`, `log2_fast`, `powf_fast` |

`core` has `abs`, `copysign`, `min`, `max`, `clamp` and others as methods.

There are none for `f64`, which no supported CPU has instructions for.

For fixed-point numbers, `mulh` gives the upper 32 bits of the product of two
`i32`. It is an instruction or two but on the Cortex-M0+, which has none for it:
there it is 17 cycles of inline assembly, a third of what the compiler's function
for products of 64 bits takes.

## Precision

`sqrt`, `mul_add`, `%` and the functions for whole numbers and parts give the
number that is nearest to the exact result. The others are within 2 units of the
last place, for all numbers; `ln_gamma` only above 0. Results can differ in the
last digit between CPUs, by whether they have an FPU, or an instruction for the
upper 32 bits of a product.

The approximations are for what is drawn or moved, where time matters more:

| | within |
|---|---|
| `sin_fast`, `cos_fast`, `sin_cos_fast` | 0.00002, for up to 100 radians |
| `atan2_fast` | 0.00002 radians |
| `exp_fast`, `exp2_fast` | 0.01% of the result |
| `log2_fast` | 0.00004, or 0.01% of the result |
| `powf_fast(x, y)` | 0.01% of the result, times `y` for `y` above 1 |

They have no special cases for infinities, NaN and numbers below 2^-126. Without
an FPU they are the precise functions, which are faster there than an
approximation with `f32` would be.

## How they are chosen

Without an FPU, the functions calculate with integers: a number is a fraction of
32 bits and an exponent (`wide.rs`), so that what rounding loses does not reach
the result.

With one, they calculate with `f32` (`float.rs`), which takes less time. They
leave to the integers what is rare or would not be precise, such as angles from
50,000 radians on, results below 2^-126, infinities and NaN. `powf`, `gamma` and
`ln_gamma` always calculate with integers, as `f32` has too few bits for them.

### Replacing one for a CPU

Each function is a weak symbol, `devkit_math_<name>`, with the C ABI. An arch or
a SoC replaces it by defining the symbol, in assembly or with the address of a
function in its ROM. `sin_cos` returns two `f32` in a `#[repr(C)]` struct. The
functions for whole numbers and parts, `ln_gamma` and the approximations are not
symbols.

The compiler calls functions for the arithmetic of `f32` without an FPU, and of
`f64`. The crates replace those of `compiler_builtins` where they have faster
ones:

| | `f32` | `f64` |
|---|---|---|
| `arch_armv6m` | addition, subtraction, multiplication, comparisons, to and from integers | |
| `soc_rp2040` | division, with the hardware dividers | |
| `arch_riscv` without the F extension | addition, subtraction, multiplication, division, comparisons, to integers of 32 bits, from integers | |
| `soc_esp32c6` | addition, subtraction, multiplication, in the boot ROM | the same, and comparisons |
| `soc_esp32p4` | | addition, subtraction, multiplication, in the boot ROM |

`devkit::math::arithmetic` has the arithmetic of `f32` in Rust, to which the ones
in assembly leave numbers below 2^-126, infinities and NaN.

A replacement is worth it only if it is faster on the hardware. It has to give the
same results as the function it replaces, also for those numbers.

## Measurements

Cycles, with the call, of release builds from flash, whose code is in the cache;
at the default clocks and with nightly 2026-11-26. They are averages over numbers
of common sizes, taken with a test application that is not in this repository.
They vary with where the linker puts the code and its tables, by some percent and,
for `atanh` on the Hazard3, by a third. On the RP2040, a function can take twice as
long if it, its caller and what it calls share lines of the flash cache, which has
two ways.

| | RP2040 | RP2350, Cortex-M33 | RP2350, Hazard3 | ESP32-C6 | ESP32-P4 |
|---|---|---|---|---|---|
| `sin` | 357 | 53 | 135 | 143 | 67 |
| `cos` | 342 | 50 | 134 | 140 | 66 |
| `sin_cos` | 572 | 73 | 221 | 239 | 80 |
| `tan` | 670 | 80 | 245 | 256 | 98 |
| `asin` | 251 | 57 | 113 | 119 | 59 |
| `acos` | 258 | 50 | 112 | 118 | 56 |
| `atan2` | 432 | 88 | 166 | 172 | 92 |
| `sinh` | 364 | 77 | 139 | 139 | 84 |
| `cosh` | 333 | 78 | 119 | 119 | 82 |
| `tanh` | 457 | 74 | 175 | 179 | 84 |
| `asinh` | 559 | 108 | 256 | 267 | 118 |
| `acosh` | 538 | 110 | 230 | 240 | 133 |
| `atanh` | 591 | 63 | 282 | 264 | 69 |
| `exp` | 230 | 55 | 74 | 81 | 65 |
| `exp2` | 147 | 48 | 67 | 73 | 55 |
| `exp_m1` | 346 | 59 | 136 | 146 | 63 |
| `ln` | 348 | 73 | 147 | 150 | 82 |
| `log2` | 365 | 75 | 158 | 165 | 83 |
| `log10` | 366 | 77 | 158 | 163 | 88 |
| `ln_1p` | 445 | 96 | 204 | 220 | 98 |
| `powf` | 702 | 218 | 259 | 278 | 228 |
| `sqrt` | 95 | 9 | 66 | 65 | 13 |
| `cbrt` | 234 | 57 | 82 | 90 | 64 |
| `hypot` | 194 | 32 | 111 | 115 | 40 |
| `erf` | 699 | 79 | 252 | 271 | 86 |
| `erfc` | 680 | 109 | 239 | 260 | 117 |
| `gamma` | 659 | 233 | 291 | 298 | 295 |
| `ln_gamma` | 1015 | 392 | 436 | 460 | 419 |
| `mul_add` | 491 | 4 | 181 | 191 | 3 |
| `round_to_i32` | 41 | 8 | 34 | 31 | 3 |
| `remainder` | 444 | 155 | 212 | 204 | 164 |
| `sin_cos_fast` | | 39 | | | 53 |
| `atan2_fast` | | 53 | | | 62 |
| `exp_fast` | | 38 | | | 56 |
| `log2_fast` | | 31 | | | 42 |
| `powf_fast` | | 73 | | | 99 |

Arithmetic, and in parentheses what `compiler_builtins` takes where that is
replaced:

| | RP2040 | RP2350, Cortex-M33 | RP2350, Hazard3 | ESP32-C6 | ESP32-P4 |
|---|---|---|---|---|---|
| `f32` addition | 88 (166) | 4 | 58 (85) | 61 (90) | 1 |
| `f32` multiplication | 85 (174) | 4 | 45 (56) | 52 (58) | 1 |
| `f32` division | 140 (244) | 12 | 72 (102) | 67 (107) | 12 |
| `f32` `%` | 205 (286) | 77 (154) | 106 (158) | 96 (155) | 79 (136) |
| `f32` comparison | 36 (50) | 11 | 22 (31) | 26 (34) | 2 |
| `f32` to `i32` | 120 (197) | 6 | 99 (114) | 103 (118) | 5 |
| `i32` to `f32` | 50 (115) | 3 | 42 (62) | 45 (61) | 1 |
| `f64` addition | 337 | 156 | 133 | 105 (142) | 93 (118) |
| `f64` multiplication | 486 | 131 | 105 | 79 (112) | 74 (101) |
| `f64` division | 1222 | 179 | 175 | 192 | 179 |
