/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the USB Serial/JTAG controller that the driver uses, as
 * components/soc/esp32c6/register/soc/usb_serial_jtag_reg.h of ESP-IDF v6.1
 * describes them.
 */

use devkit::reg::{reg_block, reg_fields};

reg_block! {
    pub struct UsbSerialJtag {
        0x0 ep1: RW Ep1,
        0x4 ep1_conf: RW Ep1Conf,
        0x10 int_ena: RW IntEna,
        0x14 int_clr: W IntClr,
    }
}

reg_fields! {
    pub struct Ep1 {
        rdwr_byte[7:0],
    }

    pub struct Ep1Conf {
        wr_done[0],
        serial_in_ep_data_free[1],
        serial_out_ep_data_avail[2],
    }

    pub struct IntEna {
        serial_out_recv_pkt_int_ena[2],
        serial_in_empty_int_ena[3],
    }

    pub struct IntClr {
        serial_out_recv_pkt_int_clr[2],
        serial_in_empty_int_clr[3],
    }
}
