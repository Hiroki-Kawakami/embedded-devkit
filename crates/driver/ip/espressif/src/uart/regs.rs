/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the UART controller that the driver uses, as
 * components/soc/esp32c6/register/soc/uart_reg.h of ESP-IDF v6.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Uart {
        0x0 fifo: RW Fifo,
        0x8 int_st: R IntSt,
        0xc int_ena: RW IntEna,
        0x10 int_clr: W Bits,
        0x14 clkdiv_sync: RW ClkdivSync,
        0x1c status: R Status,
        0x20 conf0_sync: RW Conf0Sync,
        0x24 conf1: RW Conf1,
        0x64 tout_conf_sync: RW ToutConfSync,
        0x70 fsm_status: R FsmStatus,
        0x98 reg_update: RW RegUpdate,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Fifo {
        rxfifo_rd_byte[7:0],
    }

    pub struct IntSt {
        rxfifo_full_int_st[0],
        txfifo_empty_int_st[1],
        parity_err_int_st[2],
        frm_err_int_st[3],
        rxfifo_ovf_int_st[4],
        brk_det_int_st[7],
        rxfifo_tout_int_st[8],
    }

    pub struct IntEna {
        rxfifo_full_int_ena[0],
        txfifo_empty_int_ena[1],
        parity_err_int_ena[2],
        frm_err_int_ena[3],
        rxfifo_ovf_int_ena[4],
        brk_det_int_ena[7],
        rxfifo_tout_int_ena[8],
    }

    pub struct ClkdivSync {
        clkdiv[11:0],
        clkdiv_frag[23:20],
    }

    pub struct Status {
        rxfifo_cnt[7:0],
        txfifo_cnt[23:16],
    }

    pub struct Conf0Sync {
        bit_num[3:2],
        stop_bit_num[5:4],
        loopback[12],
        rxfifo_rst[22],
        txfifo_rst[23],
    }

    pub struct Conf1 {
        rxfifo_full_thrhd[7:0],
        txfifo_empty_thrhd[15:8],
    }

    pub struct ToutConfSync {
        rx_tout_en[0],
        rx_tout_thrhd[11:2],
    }

    pub struct FsmStatus {
        st_utx_out[7:4],
    }

    pub struct RegUpdate {
        reg_update[0],
    }
}
