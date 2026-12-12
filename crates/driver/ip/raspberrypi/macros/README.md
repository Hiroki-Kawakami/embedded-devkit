# driver_raspberrypi_macros

The procedural macros of `driver_raspberrypi`, which need a crate of their own.
`driver_raspberrypi::pio::pio!` and `pio_instr!` call them, so other crates do
not depend on this one. They parse PIO assembly, and turn it into calls of the
assembler of `driver_raspberrypi`, which encodes and checks it in const
evaluation; [its README](../README.md#pio) describes the syntax. Errors of the
syntax are those of these macros, and errors of values those of the evaluation.
