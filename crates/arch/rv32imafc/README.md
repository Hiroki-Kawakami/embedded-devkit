# arch-rv32imafc

RV32IMAFC, on [`arch-riscv`](../riscv/README.md), which it re-exports. It uses the
upstream target `riscv32imafc-unknown-none-elf`, which has atomics and single
precision floating point in hardware, so threads have the
[registers of the FPU](../riscv/README.md#fpu). Its `clic` feature is that of
`arch-riscv`.
