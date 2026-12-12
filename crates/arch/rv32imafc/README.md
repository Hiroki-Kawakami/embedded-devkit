# arch_rv32imafc

RV32IMAFC, on [`arch_riscv`](../riscv/README.md), which it re-exports. It uses the
upstream target `riscv32imafc-unknown-none-elf`, which has atomics and single
precision floating point in hardware, so threads have the
[registers of the FPU](../riscv/README.md#fpu). `clic` is a setting of
`arch_riscv`.
