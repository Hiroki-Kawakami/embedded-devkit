/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the USB controller that the device driver uses, and the
 * control words in its DPSRAM, as RP2040.svd and RP2350.svd of pico-sdk 2.3.1,
 * and the RP2040 datasheet, 4.1, describe them.
 */

use devkit::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Usb {
        0x00 addr_endp: RW AddrEndp,
        0x40 main_ctrl: RW MainCtrl,
        0x4c sie_ctrl: RW SieCtrl,
        0x50 sie_status: RW SieStatus,
        0x58 buff_status: RW Bits,
        0x68 ep_stall_arm: RW EpStallArm,
        0x74 usb_muxing: RW UsbMuxing,
        0x78 usb_pwr: RW UsbPwr,
        0x90 inte: RW Ints,
        0x98 ints: R Ints,
    }

    pub struct Dpram {
        0x000 setup[2; 0x4]: R u32,
        0x008 ep_in_control[1..16; 0x8]: RW EpControl,
        0x00c ep_out_control[1..16; 0x8]: RW EpControl,
        0x080 ep_in_buffer_control[16; 0x8]: RW BufferControl,
        0x084 ep_out_buffer_control[16; 0x8]: RW BufferControl,
    }
}

reg_fields! {
    pub struct AddrEndp {
        address[6:0],
    }

    pub struct MainCtrl {
        controller_en[0],
    }

    pub struct SieCtrl {
        pullup_en[16],
        ep0_int_1buf[29],
    }

    pub struct SieStatus {
        suspended[4],
        resume[11],
        setup_rec[17],
        bus_reset[19],
    }

    pub struct Bits {}

    pub struct EpStallArm {
        ep0_in[0],
        ep0_out[1],
    }

    pub struct UsbMuxing {
        to_phy[0],
        softcon[3],
    }

    pub struct UsbPwr {
        vbus_detect[2],
        vbus_detect_override_en[3],
    }

    pub struct Ints {
        buff_status[4],
        bus_reset[12],
        dev_suspend[14],
        dev_resume_from_host[15],
        setup_req[16],
    }

    pub struct EpControl {
        buffer_address[15:0],
        endpoint_type[27:26],
        interrupt_per_buff[29],
        enable[31],
    }

    pub struct BufferControl {
        length[9:0],
        available[10],
        stall[11],
        pid[13],
        full[15],
    }
}
