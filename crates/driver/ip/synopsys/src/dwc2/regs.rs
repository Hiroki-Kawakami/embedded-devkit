/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the DWC2 that the driver uses, in buffer DMA mode, as the
 * driver of TinyUSB (MIT) describes them.
 */

use devkit::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Dwc2 {
        0x000 gotgctl: RW Gotgctl,
        0x008 gahbcfg: RW Gahbcfg,
        0x00c gusbcfg: RW Gusbcfg,
        0x010 grstctl: RW Grstctl,
        0x014 gintsts: RW Gint,
        0x018 gintmsk: RW Gint,
        0x024 grxfsiz: RW Bits,
        0x028 gnptxfsiz: RW Txfsiz,
        0x040 gsnpsid: R Bits,
        0x05c gdfifocfg: RW Bits,
        0x104 dieptxf[1..16; 4]: RW Txfsiz,
        0x800 dcfg: RW Dcfg,
        0x804 dctl: RW Dctl,
        0x808 dsts: R Dsts,
        0x810 diepmsk: RW Depint,
        0x814 doepmsk: RW Depint,
        0x818 daint: R Bits,
        0x81c daintmsk: RW Bits,
        0x900 diepctl[0..16; 0x20]: RW Depctl,
        0x908 diepint[0..16; 0x20]: RW Depint,
        0x910 dieptsiz[0..16; 0x20]: RW Deptsiz,
        0x914 diepdma[0..16; 0x20]: RW Bits,
        0xb00 doepctl[0..16; 0x20]: RW Depctl,
        0xb08 doepint[0..16; 0x20]: RW Depint,
        0xb10 doeptsiz[0..16; 0x20]: RW Deptsiz,
        0xb14 doepdma[0..16; 0x20]: RW Bits,
        0xe00 pcgcctl: RW Bits,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Gotgctl {
        bvalid_override_en[6],
        bvalid_override[7],
    }

    pub struct Gahbcfg {
        global_int_en[0],
        burst[4:1],
        dma_en[5],
    }

    pub struct Gusbcfg {
        timeout_calibration[2:0],
        full_speed_phy[6],
        turnaround[13:10],
        force_host[29],
        force_device[30],
    }

    pub struct Grstctl {
        core_reset[0],
        rx_flush[4],
        tx_flush[5],
        tx_fifo[10:6],
        core_reset_done[29],
        ahb_idle[31],
    }

    pub struct Gint {
        out_nak_effective[7],
        suspend[11],
        bus_reset[12],
        enumeration_done[13],
        in_endpoints[18],
        out_endpoints[19],
        wakeup[31],
    }

    pub struct Txfsiz {
        start[15:0],
        words[31:16],
    }

    pub struct Dcfg {
        speed[1:0],
        stall_nonzero_status[2],
        address[10:4],
    }

    pub struct Dctl {
        soft_disconnect[1],
        set_out_nak[9],
        clear_out_nak[10],
    }

    pub struct Dsts {
        speed[2:1],
    }

    pub struct Depint {
        complete[0],
        disabled[1],
        setup_done[3],
        status_phase[5],
        in_nak_effective[6],
        setup_received[15],
    }

    pub struct Depctl {
        max_packet[10:0],
        active[15],
        kind[19:18],
        stall[21],
        tx_fifo[25:22],
        clear_nak[26],
        set_nak[27],
        data0[28],
        disable[30],
        enable[31],
    }

    pub struct Deptsiz {
        bytes[18:0],
        packets[28:19],
        count[30:29],
    }
}
