/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the second IO MUX that the driver uses, as
 * components/soc/esp32p4/register/hw_ver1/soc/io_mux_reg.h of ESP-IDF v6.1
 * describes them.
 */

use devkit::reg::{reg_block, reg_fields};

reg_block! {
    pub struct IoMux {
        0x4 gpio[55; 0x4]: RW Gpio,
    }
}

reg_fields! {
    pub struct Gpio {
        fun_pd[7],
        fun_pu[8],
        fun_ie[9],
        fun_drv[11:10],
        mcu_sel[14:12],
    }
}
