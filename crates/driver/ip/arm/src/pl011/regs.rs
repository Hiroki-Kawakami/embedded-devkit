/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the PL011 UART that the driver uses, as RP2040.svd of
 * pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Uart {
        0x0 dr: RW Dr,
        0x18 fr: R Fr,
        0x24 ibrd: RW Ibrd,
        0x28 fbrd: RW Fbrd,
        0x2c lcr_h: RW LcrH,
        0x30 cr: RW Cr,
        0x34 ifls: RW Ifls,
        0x38 imsc: RW Imsc,
        0x3c ris: R Ris,
        0x40 mis: R Mis,
        0x44 icr: RW Icr,
    }
}

reg_fields! {
    pub struct Dr {
        data[7:0],
        fe[8],
        pe[9],
        be[10],
        oe[11],
    }

    pub struct Fr {
        busy[3],
        rxfe[4],
        txff[5],
    }

    pub struct Ibrd {
        baud_divint[15:0],
    }

    pub struct Fbrd {
        baud_divfrac[5:0],
    }

    pub struct LcrH {
        fen[4],
        wlen[6:5],
    }

    pub struct Cr {
        uarten[0],
        lbe[7],
        txe[8],
        rxe[9],
    }

    pub struct Ifls {
        txiflsel[2:0],
        rxiflsel[5:3],
    }

    pub struct Imsc {
        rxim[4],
        txim[5],
        rtim[6],
    }

    pub struct Ris {
        oeris[10],
    }

    pub struct Mis {
        rxmis[4],
        txmis[5],
        rtmis[6],
    }

    pub struct Icr {
        oeic[10],
    }
}
