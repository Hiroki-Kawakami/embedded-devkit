/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of a PIO that the driver uses, as the RP2040 datasheet, 3.7
 * (`pio` v0), and the RP2350 datasheet, 11.7 (`pio` v1), describe them. In v1,
 * the RX FIFOs' registers and GPIOBASE come before the interrupt registers.
 */

use devkit::reg::{reg_block, reg_fields};

#[cfg(raspberrypi_pio = "v0")]
reg_block! {
    pub struct Pio {
        0x000 ctrl: RW Ctrl,
        0x004 fstat: R Fstat,
        0x010 txf[4; 0x4]: W u32,
        0x020 rxf[4; 0x4]: R u32,
        0x030 irq: RW Bits,
        0x034 irq_force: W Bits,
        0x038 input_sync_bypass: RW Bits,
        0x048 instr_mem[32; 0x4]: W u32,
        0x0c8 clkdiv[4; 0x18]: RW Clkdiv,
        0x0cc execctrl[4; 0x18]: RW Execctrl,
        0x0d0 shiftctrl[4; 0x18]: RW Shiftctrl,
        0x0d8 instr[4; 0x18]: RW u32,
        0x0dc pinctrl[4; 0x18]: RW Pinctrl,
        0x12c inte[2; 0xc]: RW Bits,
        0x134 ints[2; 0xc]: R Bits,
    }
}

#[cfg(raspberrypi_pio = "v1")]
reg_block! {
    pub struct Pio {
        0x000 ctrl: RW Ctrl,
        0x004 fstat: R Fstat,
        0x010 txf[4; 0x4]: W u32,
        0x020 rxf[4; 0x4]: R u32,
        0x030 irq: RW Bits,
        0x034 irq_force: W Bits,
        0x038 input_sync_bypass: RW Bits,
        0x048 instr_mem[32; 0x4]: W u32,
        0x0c8 clkdiv[4; 0x18]: RW Clkdiv,
        0x0cc execctrl[4; 0x18]: RW Execctrl,
        0x0d0 shiftctrl[4; 0x18]: RW Shiftctrl,
        0x0d8 instr[4; 0x18]: RW u32,
        0x0dc pinctrl[4; 0x18]: RW Pinctrl,
        0x128 rxf_putget[16; 0x4]: RW u32,
        0x168 gpiobase: RW u32,
        0x170 inte[2; 0xc]: RW Bits,
        0x178 ints[2; 0xc]: R Bits,
    }
}

reg_fields! {
    pub struct Ctrl {
        sm_enable[3:0],
        sm_restart[7:4],
        clkdiv_restart[11:8],
    }

    pub struct Fstat {
        rxempty[11:8],
        txfull[19:16],
    }

    pub struct Clkdiv {
        frac[15:8],
        int[31:16],
    }

    pub struct Pinctrl {
        out_base[4:0],
        set_base[9:5],
        sideset_base[14:10],
        in_base[19:15],
        out_count[25:20],
        set_count[28:26],
        sideset_count[31:29],
    }

    pub struct Bits {}
}

#[cfg(raspberrypi_pio = "v0")]
reg_fields! {
    pub struct Execctrl {
        status_n[3:0],
        status_sel[4],
        wrap_bottom[11:7],
        wrap_top[16:12],
        out_sticky[17],
        jmp_pin[28:24],
        side_pindir[29],
        side_en[30],
    }

    pub struct Shiftctrl {
        autopush[16],
        autopull[17],
        in_shiftdir[18],
        out_shiftdir[19],
        push_thresh[24:20],
        pull_thresh[29:25],
        fjoin_tx[30],
        fjoin_rx[31],
    }
}

#[cfg(raspberrypi_pio = "v1")]
reg_fields! {
    pub struct Execctrl {
        status_n[4:0],
        status_sel[6:5],
        wrap_bottom[11:7],
        wrap_top[16:12],
        out_sticky[17],
        jmp_pin[28:24],
        side_pindir[29],
        side_en[30],
    }

    pub struct Shiftctrl {
        in_count[4:0],
        fjoin_rx_get[14],
        fjoin_rx_put[15],
        autopush[16],
        autopull[17],
        in_shiftdir[18],
        out_shiftdir[19],
        push_thresh[24:20],
        pull_thresh[29:25],
        fjoin_tx[30],
        fjoin_rx[31],
    }
}
