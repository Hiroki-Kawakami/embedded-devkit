/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/gpio_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Gpio {
    address: usize,
}

impl Gpio {
    pub const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn bt_select(self) -> Reg<BtSelect, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn out(self) -> Reg<Out, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn out_w1ts(self) -> Reg<OutW1ts, W> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn out_w1tc(self) -> Reg<OutW1tc, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn out1(self) -> Reg<Out1, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn out1_w1ts(self) -> Reg<Out1W1ts, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn out1_w1tc(self) -> Reg<Out1W1tc, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn enable(self) -> Reg<Enable, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn enable_w1ts(self) -> Reg<EnableW1ts, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn enable_w1tc(self) -> Reg<EnableW1tc, W> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn enable1(self) -> Reg<Enable1, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn enable1_w1ts(self) -> Reg<Enable1W1ts, W> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn enable1_w1tc(self) -> Reg<Enable1W1tc, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn strap(self) -> Reg<Strap, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn r#in(self) -> Reg<In, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn in1(self) -> Reg<In1, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn status_w1ts(self) -> Reg<StatusW1ts, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn status_w1tc(self) -> Reg<StatusW1tc, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn status1(self) -> Reg<Status1, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn status1_w1ts(self) -> Reg<Status1W1ts, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn status1_w1tc(self) -> Reg<Status1W1tc, W> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn intr_0(self) -> Reg<Intr0, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn intr1_0(self) -> Reg<Intr10, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn intr_1(self) -> Reg<Intr1, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn intr1_1(self) -> Reg<Intr11, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn status_next(self) -> Reg<StatusNext, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn status_next1(self) -> Reg<StatusNext1, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn pin(self, n: usize) -> Reg<Pin, RW> { assert!(n < 57); unsafe { Reg::new(self.address + 0x74 + n * 0x4) } }
    pub const fn func_in_sel_cfg(self, n: usize) -> Reg<FuncInSelCfg, RW> { assert!(1 <= n && n < 46); unsafe { Reg::new(self.address + 0x15c + (n - 1) * 0x4) } }
    pub const fn func47_in_sel_cfg(self) -> Reg<Func47InSelCfg, RW> { unsafe { Reg::new(self.address + 0x214) } }
    pub const fn func48_in_sel_cfg(self) -> Reg<Func48InSelCfg, RW> { unsafe { Reg::new(self.address + 0x218) } }
    pub const fn func49_in_sel_cfg(self) -> Reg<Func49InSelCfg, RW> { unsafe { Reg::new(self.address + 0x21c) } }
    pub const fn func50_in_sel_cfg(self) -> Reg<Func50InSelCfg, RW> { unsafe { Reg::new(self.address + 0x220) } }
    pub const fn func51_in_sel_cfg(self) -> Reg<Func51InSelCfg, RW> { unsafe { Reg::new(self.address + 0x224) } }
    pub const fn func52_in_sel_cfg(self) -> Reg<Func52InSelCfg, RW> { unsafe { Reg::new(self.address + 0x228) } }
    pub const fn func53_in_sel_cfg(self) -> Reg<Func53InSelCfg, RW> { unsafe { Reg::new(self.address + 0x22c) } }
    pub const fn func54_in_sel_cfg(self) -> Reg<Func54InSelCfg, RW> { unsafe { Reg::new(self.address + 0x230) } }
    pub const fn func55_in_sel_cfg(self) -> Reg<Func55InSelCfg, RW> { unsafe { Reg::new(self.address + 0x234) } }
    pub const fn func56_in_sel_cfg(self) -> Reg<Func56InSelCfg, RW> { unsafe { Reg::new(self.address + 0x238) } }
    pub const fn func57_in_sel_cfg(self) -> Reg<Func57InSelCfg, RW> { unsafe { Reg::new(self.address + 0x23c) } }
    pub const fn func58_in_sel_cfg(self) -> Reg<Func58InSelCfg, RW> { unsafe { Reg::new(self.address + 0x240) } }
    pub const fn func59_in_sel_cfg(self) -> Reg<Func59InSelCfg, RW> { unsafe { Reg::new(self.address + 0x244) } }
    pub const fn func60_in_sel_cfg(self) -> Reg<Func60InSelCfg, RW> { unsafe { Reg::new(self.address + 0x248) } }
    pub const fn func61_in_sel_cfg(self) -> Reg<Func61InSelCfg, RW> { unsafe { Reg::new(self.address + 0x24c) } }
    pub const fn func62_in_sel_cfg(self) -> Reg<Func62InSelCfg, RW> { unsafe { Reg::new(self.address + 0x250) } }
    pub const fn func63_in_sel_cfg(self) -> Reg<Func63InSelCfg, RW> { unsafe { Reg::new(self.address + 0x254) } }
    pub const fn func64_in_sel_cfg(self) -> Reg<Func64InSelCfg, RW> { unsafe { Reg::new(self.address + 0x258) } }
    pub const fn func65_in_sel_cfg(self) -> Reg<Func65InSelCfg, RW> { unsafe { Reg::new(self.address + 0x25c) } }
    pub const fn func66_in_sel_cfg(self) -> Reg<Func66InSelCfg, RW> { unsafe { Reg::new(self.address + 0x260) } }
    pub const fn func68_in_sel_cfg(self) -> Reg<Func68InSelCfg, RW> { unsafe { Reg::new(self.address + 0x268) } }
    pub const fn func69_in_sel_cfg(self) -> Reg<Func69InSelCfg, RW> { unsafe { Reg::new(self.address + 0x26c) } }
    pub const fn func70_in_sel_cfg(self) -> Reg<Func70InSelCfg, RW> { unsafe { Reg::new(self.address + 0x270) } }
    pub const fn func71_in_sel_cfg(self) -> Reg<Func71InSelCfg, RW> { unsafe { Reg::new(self.address + 0x274) } }
    pub const fn func74_in_sel_cfg(self) -> Reg<Func74InSelCfg, RW> { unsafe { Reg::new(self.address + 0x280) } }
    pub const fn func75_in_sel_cfg(self) -> Reg<Func75InSelCfg, RW> { unsafe { Reg::new(self.address + 0x284) } }
    pub const fn func76_in_sel_cfg(self) -> Reg<Func76InSelCfg, RW> { unsafe { Reg::new(self.address + 0x288) } }
    pub const fn func77_in_sel_cfg(self) -> Reg<Func77InSelCfg, RW> { unsafe { Reg::new(self.address + 0x28c) } }
    pub const fn func78_in_sel_cfg(self) -> Reg<Func78InSelCfg, RW> { unsafe { Reg::new(self.address + 0x290) } }
    pub const fn func80_in_sel_cfg(self) -> Reg<Func80InSelCfg, RW> { unsafe { Reg::new(self.address + 0x298) } }
    pub const fn func83_in_sel_cfg(self) -> Reg<Func83InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2a4) } }
    pub const fn func86_in_sel_cfg(self) -> Reg<Func86InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2b0) } }
    pub const fn func89_in_sel_cfg(self) -> Reg<Func89InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2bc) } }
    pub const fn func90_in_sel_cfg(self) -> Reg<Func90InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2c0) } }
    pub const fn func91_in_sel_cfg(self) -> Reg<Func91InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2c4) } }
    pub const fn func92_in_sel_cfg(self) -> Reg<Func92InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2c8) } }
    pub const fn func93_in_sel_cfg(self) -> Reg<Func93InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2cc) } }
    pub const fn func94_in_sel_cfg(self) -> Reg<Func94InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2d0) } }
    pub const fn func95_in_sel_cfg(self) -> Reg<Func95InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2d4) } }
    pub const fn func96_in_sel_cfg(self) -> Reg<Func96InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2d8) } }
    pub const fn func97_in_sel_cfg(self) -> Reg<Func97InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2dc) } }
    pub const fn func98_in_sel_cfg(self) -> Reg<Func98InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2e0) } }
    pub const fn func99_in_sel_cfg(self) -> Reg<Func99InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2e4) } }
    pub const fn func100_in_sel_cfg(self) -> Reg<Func100InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2e8) } }
    pub const fn func101_in_sel_cfg(self) -> Reg<Func101InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2ec) } }
    pub const fn func102_in_sel_cfg(self) -> Reg<Func102InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2f0) } }
    pub const fn func103_in_sel_cfg(self) -> Reg<Func103InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2f4) } }
    pub const fn func104_in_sel_cfg(self) -> Reg<Func104InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2f8) } }
    pub const fn func105_in_sel_cfg(self) -> Reg<Func105InSelCfg, RW> { unsafe { Reg::new(self.address + 0x2fc) } }
    pub const fn func106_in_sel_cfg(self) -> Reg<Func106InSelCfg, RW> { unsafe { Reg::new(self.address + 0x300) } }
    pub const fn func107_in_sel_cfg(self) -> Reg<Func107InSelCfg, RW> { unsafe { Reg::new(self.address + 0x304) } }
    pub const fn func108_in_sel_cfg(self) -> Reg<Func108InSelCfg, RW> { unsafe { Reg::new(self.address + 0x308) } }
    pub const fn func109_in_sel_cfg(self) -> Reg<Func109InSelCfg, RW> { unsafe { Reg::new(self.address + 0x30c) } }
    pub const fn func110_in_sel_cfg(self) -> Reg<Func110InSelCfg, RW> { unsafe { Reg::new(self.address + 0x310) } }
    pub const fn func111_in_sel_cfg(self) -> Reg<Func111InSelCfg, RW> { unsafe { Reg::new(self.address + 0x314) } }
    pub const fn func112_in_sel_cfg(self) -> Reg<Func112InSelCfg, RW> { unsafe { Reg::new(self.address + 0x318) } }
    pub const fn func113_in_sel_cfg(self) -> Reg<Func113InSelCfg, RW> { unsafe { Reg::new(self.address + 0x31c) } }
    pub const fn func114_in_sel_cfg(self) -> Reg<Func114InSelCfg, RW> { unsafe { Reg::new(self.address + 0x320) } }
    pub const fn func117_in_sel_cfg(self) -> Reg<Func117InSelCfg, RW> { unsafe { Reg::new(self.address + 0x32c) } }
    pub const fn func118_in_sel_cfg(self) -> Reg<Func118InSelCfg, RW> { unsafe { Reg::new(self.address + 0x330) } }
    pub const fn func126_in_sel_cfg(self) -> Reg<Func126InSelCfg, RW> { unsafe { Reg::new(self.address + 0x350) } }
    pub const fn func127_in_sel_cfg(self) -> Reg<Func127InSelCfg, RW> { unsafe { Reg::new(self.address + 0x354) } }
    pub const fn func128_in_sel_cfg(self) -> Reg<Func128InSelCfg, RW> { unsafe { Reg::new(self.address + 0x358) } }
    pub const fn func129_in_sel_cfg(self) -> Reg<Func129InSelCfg, RW> { unsafe { Reg::new(self.address + 0x35c) } }
    pub const fn func130_in_sel_cfg(self) -> Reg<Func130InSelCfg, RW> { unsafe { Reg::new(self.address + 0x360) } }
    pub const fn func131_in_sel_cfg(self) -> Reg<Func131InSelCfg, RW> { unsafe { Reg::new(self.address + 0x364) } }
    pub const fn func132_in_sel_cfg(self) -> Reg<Func132InSelCfg, RW> { unsafe { Reg::new(self.address + 0x368) } }
    pub const fn func133_in_sel_cfg(self) -> Reg<Func133InSelCfg, RW> { unsafe { Reg::new(self.address + 0x36c) } }
    pub const fn func134_in_sel_cfg(self) -> Reg<Func134InSelCfg, RW> { unsafe { Reg::new(self.address + 0x370) } }
    pub const fn func135_in_sel_cfg(self) -> Reg<Func135InSelCfg, RW> { unsafe { Reg::new(self.address + 0x374) } }
    pub const fn func136_in_sel_cfg(self) -> Reg<Func136InSelCfg, RW> { unsafe { Reg::new(self.address + 0x378) } }
    pub const fn func137_in_sel_cfg(self) -> Reg<Func137InSelCfg, RW> { unsafe { Reg::new(self.address + 0x37c) } }
    pub const fn func138_in_sel_cfg(self) -> Reg<Func138InSelCfg, RW> { unsafe { Reg::new(self.address + 0x380) } }
    pub const fn func139_in_sel_cfg(self) -> Reg<Func139InSelCfg, RW> { unsafe { Reg::new(self.address + 0x384) } }
    pub const fn func140_in_sel_cfg(self) -> Reg<Func140InSelCfg, RW> { unsafe { Reg::new(self.address + 0x388) } }
    pub const fn func141_in_sel_cfg(self) -> Reg<Func141InSelCfg, RW> { unsafe { Reg::new(self.address + 0x38c) } }
    pub const fn func142_in_sel_cfg(self) -> Reg<Func142InSelCfg, RW> { unsafe { Reg::new(self.address + 0x390) } }
    pub const fn func143_in_sel_cfg(self) -> Reg<Func143InSelCfg, RW> { unsafe { Reg::new(self.address + 0x394) } }
    pub const fn func144_in_sel_cfg(self) -> Reg<Func144InSelCfg, RW> { unsafe { Reg::new(self.address + 0x398) } }
    pub const fn func145_in_sel_cfg(self) -> Reg<Func145InSelCfg, RW> { unsafe { Reg::new(self.address + 0x39c) } }
    pub const fn func146_in_sel_cfg(self) -> Reg<Func146InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3a0) } }
    pub const fn func147_in_sel_cfg(self) -> Reg<Func147InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3a4) } }
    pub const fn func148_in_sel_cfg(self) -> Reg<Func148InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3a8) } }
    pub const fn func149_in_sel_cfg(self) -> Reg<Func149InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3ac) } }
    pub const fn func150_in_sel_cfg(self) -> Reg<Func150InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3b0) } }
    pub const fn func151_in_sel_cfg(self) -> Reg<Func151InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3b4) } }
    pub const fn func152_in_sel_cfg(self) -> Reg<Func152InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3b8) } }
    pub const fn func153_in_sel_cfg(self) -> Reg<Func153InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3bc) } }
    pub const fn func154_in_sel_cfg(self) -> Reg<Func154InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3c0) } }
    pub const fn func155_in_sel_cfg(self) -> Reg<Func155InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3c4) } }
    pub const fn func156_in_sel_cfg(self) -> Reg<Func156InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3c8) } }
    pub const fn func158_in_sel_cfg(self) -> Reg<Func158InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3d0) } }
    pub const fn func159_in_sel_cfg(self) -> Reg<Func159InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3d4) } }
    pub const fn func160_in_sel_cfg(self) -> Reg<Func160InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3d8) } }
    pub const fn func161_in_sel_cfg(self) -> Reg<Func161InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3dc) } }
    pub const fn func162_in_sel_cfg(self) -> Reg<Func162InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3e0) } }
    pub const fn func163_in_sel_cfg(self) -> Reg<Func163InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3e4) } }
    pub const fn func164_in_sel_cfg(self) -> Reg<Func164InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3e8) } }
    pub const fn func165_in_sel_cfg(self) -> Reg<Func165InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3ec) } }
    pub const fn func166_in_sel_cfg(self) -> Reg<Func166InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3f0) } }
    pub const fn func167_in_sel_cfg(self) -> Reg<Func167InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3f4) } }
    pub const fn func168_in_sel_cfg(self) -> Reg<Func168InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3f8) } }
    pub const fn func169_in_sel_cfg(self) -> Reg<Func169InSelCfg, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
    pub const fn func170_in_sel_cfg(self) -> Reg<Func170InSelCfg, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn func171_in_sel_cfg(self) -> Reg<Func171InSelCfg, RW> { unsafe { Reg::new(self.address + 0x404) } }
    pub const fn func172_in_sel_cfg(self) -> Reg<Func172InSelCfg, RW> { unsafe { Reg::new(self.address + 0x408) } }
    pub const fn func173_in_sel_cfg(self) -> Reg<Func173InSelCfg, RW> { unsafe { Reg::new(self.address + 0x40c) } }
    pub const fn func174_in_sel_cfg(self) -> Reg<Func174InSelCfg, RW> { unsafe { Reg::new(self.address + 0x410) } }
    pub const fn func175_in_sel_cfg(self) -> Reg<Func175InSelCfg, RW> { unsafe { Reg::new(self.address + 0x414) } }
    pub const fn func176_in_sel_cfg(self) -> Reg<Func176InSelCfg, RW> { unsafe { Reg::new(self.address + 0x418) } }
    pub const fn func177_in_sel_cfg(self) -> Reg<Func177InSelCfg, RW> { unsafe { Reg::new(self.address + 0x41c) } }
    pub const fn func178_in_sel_cfg(self) -> Reg<Func178InSelCfg, RW> { unsafe { Reg::new(self.address + 0x420) } }
    pub const fn func179_in_sel_cfg(self) -> Reg<Func179InSelCfg, RW> { unsafe { Reg::new(self.address + 0x424) } }
    pub const fn func180_in_sel_cfg(self) -> Reg<Func180InSelCfg, RW> { unsafe { Reg::new(self.address + 0x428) } }
    pub const fn func181_in_sel_cfg(self) -> Reg<Func181InSelCfg, RW> { unsafe { Reg::new(self.address + 0x42c) } }
    pub const fn func182_in_sel_cfg(self) -> Reg<Func182InSelCfg, RW> { unsafe { Reg::new(self.address + 0x430) } }
    pub const fn func183_in_sel_cfg(self) -> Reg<Func183InSelCfg, RW> { unsafe { Reg::new(self.address + 0x434) } }
    pub const fn func184_in_sel_cfg(self) -> Reg<Func184InSelCfg, RW> { unsafe { Reg::new(self.address + 0x438) } }
    pub const fn func185_in_sel_cfg(self) -> Reg<Func185InSelCfg, RW> { unsafe { Reg::new(self.address + 0x43c) } }
    pub const fn func186_in_sel_cfg(self) -> Reg<Func186InSelCfg, RW> { unsafe { Reg::new(self.address + 0x440) } }
    pub const fn func187_in_sel_cfg(self) -> Reg<Func187InSelCfg, RW> { unsafe { Reg::new(self.address + 0x444) } }
    pub const fn func188_in_sel_cfg(self) -> Reg<Func188InSelCfg, RW> { unsafe { Reg::new(self.address + 0x448) } }
    pub const fn func189_in_sel_cfg(self) -> Reg<Func189InSelCfg, RW> { unsafe { Reg::new(self.address + 0x44c) } }
    pub const fn func190_in_sel_cfg(self) -> Reg<Func190InSelCfg, RW> { unsafe { Reg::new(self.address + 0x450) } }
    pub const fn func191_in_sel_cfg(self) -> Reg<Func191InSelCfg, RW> { unsafe { Reg::new(self.address + 0x454) } }
    pub const fn func192_in_sel_cfg(self) -> Reg<Func192InSelCfg, RW> { unsafe { Reg::new(self.address + 0x458) } }
    pub const fn func193_in_sel_cfg(self) -> Reg<Func193InSelCfg, RW> { unsafe { Reg::new(self.address + 0x45c) } }
    pub const fn func194_in_sel_cfg(self) -> Reg<Func194InSelCfg, RW> { unsafe { Reg::new(self.address + 0x460) } }
    pub const fn func195_in_sel_cfg(self) -> Reg<Func195InSelCfg, RW> { unsafe { Reg::new(self.address + 0x464) } }
    pub const fn func196_in_sel_cfg(self) -> Reg<Func196InSelCfg, RW> { unsafe { Reg::new(self.address + 0x468) } }
    pub const fn func197_in_sel_cfg(self) -> Reg<Func197InSelCfg, RW> { unsafe { Reg::new(self.address + 0x46c) } }
    pub const fn func198_in_sel_cfg(self) -> Reg<Func198InSelCfg, RW> { unsafe { Reg::new(self.address + 0x470) } }
    pub const fn func199_in_sel_cfg(self) -> Reg<Func199InSelCfg, RW> { unsafe { Reg::new(self.address + 0x474) } }
    pub const fn func200_in_sel_cfg(self) -> Reg<Func200InSelCfg, RW> { unsafe { Reg::new(self.address + 0x478) } }
    pub const fn func201_in_sel_cfg(self) -> Reg<Func201InSelCfg, RW> { unsafe { Reg::new(self.address + 0x47c) } }
    pub const fn func202_in_sel_cfg(self) -> Reg<Func202InSelCfg, RW> { unsafe { Reg::new(self.address + 0x480) } }
    pub const fn func203_in_sel_cfg(self) -> Reg<Func203InSelCfg, RW> { unsafe { Reg::new(self.address + 0x484) } }
    pub const fn func214_in_sel_cfg(self) -> Reg<Func214InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4b0) } }
    pub const fn func215_in_sel_cfg(self) -> Reg<Func215InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4b4) } }
    pub const fn func216_in_sel_cfg(self) -> Reg<Func216InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4b8) } }
    pub const fn func217_in_sel_cfg(self) -> Reg<Func217InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4bc) } }
    pub const fn func218_in_sel_cfg(self) -> Reg<Func218InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4c0) } }
    pub const fn func219_in_sel_cfg(self) -> Reg<Func219InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4c4) } }
    pub const fn func220_in_sel_cfg(self) -> Reg<Func220InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4c8) } }
    pub const fn func221_in_sel_cfg(self) -> Reg<Func221InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4cc) } }
    pub const fn func222_in_sel_cfg(self) -> Reg<Func222InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4d0) } }
    pub const fn func223_in_sel_cfg(self) -> Reg<Func223InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4d4) } }
    pub const fn func224_in_sel_cfg(self) -> Reg<Func224InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4d8) } }
    pub const fn func225_in_sel_cfg(self) -> Reg<Func225InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4dc) } }
    pub const fn func226_in_sel_cfg(self) -> Reg<Func226InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4e0) } }
    pub const fn func227_in_sel_cfg(self) -> Reg<Func227InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4e4) } }
    pub const fn func228_in_sel_cfg(self) -> Reg<Func228InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4e8) } }
    pub const fn func229_in_sel_cfg(self) -> Reg<Func229InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4ec) } }
    pub const fn func230_in_sel_cfg(self) -> Reg<Func230InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4f0) } }
    pub const fn func231_in_sel_cfg(self) -> Reg<Func231InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4f4) } }
    pub const fn func232_in_sel_cfg(self) -> Reg<Func232InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4f8) } }
    pub const fn func233_in_sel_cfg(self) -> Reg<Func233InSelCfg, RW> { unsafe { Reg::new(self.address + 0x4fc) } }
    pub const fn func234_in_sel_cfg(self) -> Reg<Func234InSelCfg, RW> { unsafe { Reg::new(self.address + 0x500) } }
    pub const fn func235_in_sel_cfg(self) -> Reg<Func235InSelCfg, RW> { unsafe { Reg::new(self.address + 0x504) } }
    pub const fn func236_in_sel_cfg(self) -> Reg<Func236InSelCfg, RW> { unsafe { Reg::new(self.address + 0x508) } }
    pub const fn func237_in_sel_cfg(self) -> Reg<Func237InSelCfg, RW> { unsafe { Reg::new(self.address + 0x50c) } }
    pub const fn func238_in_sel_cfg(self) -> Reg<Func238InSelCfg, RW> { unsafe { Reg::new(self.address + 0x510) } }
    pub const fn func239_in_sel_cfg(self) -> Reg<Func239InSelCfg, RW> { unsafe { Reg::new(self.address + 0x514) } }
    pub const fn func240_in_sel_cfg(self) -> Reg<Func240InSelCfg, RW> { unsafe { Reg::new(self.address + 0x518) } }
    pub const fn func241_in_sel_cfg(self) -> Reg<Func241InSelCfg, RW> { unsafe { Reg::new(self.address + 0x51c) } }
    pub const fn func242_in_sel_cfg(self) -> Reg<Func242InSelCfg, RW> { unsafe { Reg::new(self.address + 0x520) } }
    pub const fn func243_in_sel_cfg(self) -> Reg<Func243InSelCfg, RW> { unsafe { Reg::new(self.address + 0x524) } }
    pub const fn func244_in_sel_cfg(self) -> Reg<Func244InSelCfg, RW> { unsafe { Reg::new(self.address + 0x528) } }
    pub const fn func245_in_sel_cfg(self) -> Reg<Func245InSelCfg, RW> { unsafe { Reg::new(self.address + 0x52c) } }
    pub const fn func246_in_sel_cfg(self) -> Reg<Func246InSelCfg, RW> { unsafe { Reg::new(self.address + 0x530) } }
    pub const fn func247_in_sel_cfg(self) -> Reg<Func247InSelCfg, RW> { unsafe { Reg::new(self.address + 0x534) } }
    pub const fn func248_in_sel_cfg(self) -> Reg<Func248InSelCfg, RW> { unsafe { Reg::new(self.address + 0x538) } }
    pub const fn func249_in_sel_cfg(self) -> Reg<Func249InSelCfg, RW> { unsafe { Reg::new(self.address + 0x53c) } }
    pub const fn func250_in_sel_cfg(self) -> Reg<Func250InSelCfg, RW> { unsafe { Reg::new(self.address + 0x540) } }
    pub const fn func251_in_sel_cfg(self) -> Reg<Func251InSelCfg, RW> { unsafe { Reg::new(self.address + 0x544) } }
    pub const fn func252_in_sel_cfg(self) -> Reg<Func252InSelCfg, RW> { unsafe { Reg::new(self.address + 0x548) } }
    pub const fn func253_in_sel_cfg(self) -> Reg<Func253InSelCfg, RW> { unsafe { Reg::new(self.address + 0x54c) } }
    pub const fn func254_in_sel_cfg(self) -> Reg<Func254InSelCfg, RW> { unsafe { Reg::new(self.address + 0x550) } }
    pub const fn func255_in_sel_cfg(self) -> Reg<Func255InSelCfg, RW> { unsafe { Reg::new(self.address + 0x554) } }
    pub const fn func_out_sel_cfg(self, n: usize) -> Reg<FuncOutSelCfg, RW> { assert!(n < 57); unsafe { Reg::new(self.address + 0x558 + n * 0x4) } }
    pub const fn intr_2(self) -> Reg<Intr2, R> { unsafe { Reg::new(self.address + 0x63c) } }
    pub const fn intr1_2(self) -> Reg<Intr12, R> { unsafe { Reg::new(self.address + 0x640) } }
    pub const fn intr_3(self) -> Reg<Intr3, R> { unsafe { Reg::new(self.address + 0x644) } }
    pub const fn intr1_3(self) -> Reg<Intr13, R> { unsafe { Reg::new(self.address + 0x648) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x64c) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x700) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x704) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x708) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x70c) } }
    pub const fn zero_det_filter_cnt(self, n: usize) -> Reg<ZeroDetFilterCnt, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x710 + n * 0x4) } }
    pub const fn send_seq(self) -> Reg<SendSeq, RW> { unsafe { Reg::new(self.address + 0x718) } }
    pub const fn recive_seq(self) -> Reg<ReciveSeq, R> { unsafe { Reg::new(self.address + 0x71c) } }
    pub const fn bistin_sel(self) -> Reg<BistinSel, RW> { unsafe { Reg::new(self.address + 0x720) } }
    pub const fn bist_ctrl(self) -> Reg<BistCtrl, RW> { unsafe { Reg::new(self.address + 0x724) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x7fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BtSelect(pub u32);

impl BtSelect {
    pub const fn bt_sel(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_bt_sel(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out(pub u32);

impl Out {
    pub const fn out_data_orig(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_out_data_orig(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutW1ts(pub u32);

impl OutW1ts {
    pub const fn set_out_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutW1tc(pub u32);

impl OutW1tc {
    pub const fn set_out_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out1(pub u32);

impl Out1 {
    pub const fn out1_data_orig(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_out1_data_orig(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out1W1ts(pub u32);

impl Out1W1ts {
    pub const fn set_out1_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out1W1tc(pub u32);

impl Out1W1tc {
    pub const fn set_out1_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable(pub u32);

impl Enable {
    pub const fn enable_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_enable_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableW1ts(pub u32);

impl EnableW1ts {
    pub const fn set_enable_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableW1tc(pub u32);

impl EnableW1tc {
    pub const fn set_enable_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable1(pub u32);

impl Enable1 {
    pub const fn enable1_data(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_enable1_data(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable1W1ts(pub u32);

impl Enable1W1ts {
    pub const fn set_enable1_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable1W1tc(pub u32);

impl Enable1W1tc {
    pub const fn set_enable1_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Strap(pub u32);

impl Strap {
    pub const fn strapping(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct In(pub u32);

impl In {
    pub const fn in_data_next(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct In1(pub u32);

impl In1 {
    pub const fn in1_data_next(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn status_interrupt(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_status_interrupt(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1ts(pub u32);

impl StatusW1ts {
    pub const fn set_status_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1tc(pub u32);

impl StatusW1tc {
    pub const fn set_status_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1(pub u32);

impl Status1 {
    pub const fn status1_interrupt(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_status1_interrupt(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1W1ts(pub u32);

impl Status1W1ts {
    pub const fn set_status1_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1W1tc(pub u32);

impl Status1W1tc {
    pub const fn set_status1_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr0(pub u32);

impl Intr0 {
    pub const fn int_0(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr10(pub u32);

impl Intr10 {
    pub const fn int1_0(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr1(pub u32);

impl Intr1 {
    pub const fn int_1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr11(pub u32);

impl Intr11 {
    pub const fn int1_1(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusNext(pub u32);

impl StatusNext {
    pub const fn status_interrupt_next(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusNext1(pub u32);

impl StatusNext1 {
    pub const fn status_interrupt_next1(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pin(pub u32);

impl Pin {
    pub const fn pin_sync2_bypass(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_pin_sync2_bypass(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn pin_pad_driver(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pin_pad_driver(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pin_sync1_bypass(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_pin_sync1_bypass(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn pin_int_type(self) -> u32 { get(self.0, 7, 3) }
    pub const fn set_pin_int_type(&mut self, value: u32) { set(&mut self.0, 7, 3, value) }
    pub const fn pin_wakeup_enable(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_pin_wakeup_enable(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pin_config(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_pin_config(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn pin_int_ena(self) -> u32 { get(self.0, 13, 5) }
    pub const fn set_pin_int_ena(&mut self, value: u32) { set(&mut self.0, 13, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncInSelCfg(pub u32);

impl FuncInSelCfg {
    pub const fn func_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func47InSelCfg(pub u32);

impl Func47InSelCfg {
    pub const fn func47_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func47_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func47_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func47_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig47_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig47_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func48InSelCfg(pub u32);

impl Func48InSelCfg {
    pub const fn func48_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func48_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func48_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func48_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig48_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig48_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func49InSelCfg(pub u32);

impl Func49InSelCfg {
    pub const fn func49_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func49_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func49_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func49_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig49_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig49_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func50InSelCfg(pub u32);

impl Func50InSelCfg {
    pub const fn func50_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func50_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func50_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func50_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig50_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig50_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func51InSelCfg(pub u32);

impl Func51InSelCfg {
    pub const fn func51_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func51_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func51_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func51_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig51_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig51_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func52InSelCfg(pub u32);

impl Func52InSelCfg {
    pub const fn func52_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func52_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func52_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func52_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig52_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig52_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func53InSelCfg(pub u32);

impl Func53InSelCfg {
    pub const fn func53_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func53_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func53_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func53_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig53_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig53_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func54InSelCfg(pub u32);

impl Func54InSelCfg {
    pub const fn func54_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func54_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func54_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func54_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig54_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig54_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func55InSelCfg(pub u32);

impl Func55InSelCfg {
    pub const fn func55_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func55_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func55_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func55_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig55_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig55_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func56InSelCfg(pub u32);

impl Func56InSelCfg {
    pub const fn func56_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func56_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func56_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func56_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig56_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig56_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func57InSelCfg(pub u32);

impl Func57InSelCfg {
    pub const fn func57_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func57_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func57_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func57_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig57_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig57_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func58InSelCfg(pub u32);

impl Func58InSelCfg {
    pub const fn func58_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func58_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func58_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func58_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig58_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig58_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func59InSelCfg(pub u32);

impl Func59InSelCfg {
    pub const fn func59_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func59_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func59_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func59_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig59_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig59_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func60InSelCfg(pub u32);

impl Func60InSelCfg {
    pub const fn func60_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func60_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func60_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func60_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig60_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig60_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func61InSelCfg(pub u32);

impl Func61InSelCfg {
    pub const fn func61_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func61_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func61_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func61_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig61_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig61_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func62InSelCfg(pub u32);

impl Func62InSelCfg {
    pub const fn func62_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func62_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func62_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func62_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig62_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig62_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func63InSelCfg(pub u32);

impl Func63InSelCfg {
    pub const fn func63_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func63_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func63_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func63_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig63_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig63_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func64InSelCfg(pub u32);

impl Func64InSelCfg {
    pub const fn func64_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func64_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func64_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func64_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig64_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig64_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func65InSelCfg(pub u32);

impl Func65InSelCfg {
    pub const fn func65_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func65_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func65_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func65_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig65_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig65_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func66InSelCfg(pub u32);

impl Func66InSelCfg {
    pub const fn func66_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func66_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func66_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func66_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig66_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig66_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func68InSelCfg(pub u32);

impl Func68InSelCfg {
    pub const fn func68_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func68_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func68_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func68_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig68_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig68_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func69InSelCfg(pub u32);

impl Func69InSelCfg {
    pub const fn func69_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func69_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func69_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func69_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig69_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig69_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func70InSelCfg(pub u32);

impl Func70InSelCfg {
    pub const fn func70_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func70_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func70_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func70_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig70_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig70_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func71InSelCfg(pub u32);

impl Func71InSelCfg {
    pub const fn func71_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func71_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func71_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func71_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig71_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig71_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func74InSelCfg(pub u32);

impl Func74InSelCfg {
    pub const fn func74_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func74_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func74_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func74_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig74_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig74_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func75InSelCfg(pub u32);

impl Func75InSelCfg {
    pub const fn func75_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func75_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func75_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func75_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig75_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig75_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func76InSelCfg(pub u32);

impl Func76InSelCfg {
    pub const fn func76_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func76_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func76_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func76_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig76_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig76_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func77InSelCfg(pub u32);

impl Func77InSelCfg {
    pub const fn func77_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func77_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func77_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func77_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig77_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig77_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func78InSelCfg(pub u32);

impl Func78InSelCfg {
    pub const fn func78_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func78_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func78_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func78_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig78_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig78_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func80InSelCfg(pub u32);

impl Func80InSelCfg {
    pub const fn func80_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func80_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func80_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func80_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig80_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig80_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func83InSelCfg(pub u32);

impl Func83InSelCfg {
    pub const fn func83_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func83_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func83_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func83_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig83_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig83_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func86InSelCfg(pub u32);

impl Func86InSelCfg {
    pub const fn func86_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func86_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func86_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func86_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig86_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig86_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func89InSelCfg(pub u32);

impl Func89InSelCfg {
    pub const fn func89_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func89_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func89_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func89_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig89_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig89_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func90InSelCfg(pub u32);

impl Func90InSelCfg {
    pub const fn func90_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func90_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func90_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func90_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig90_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig90_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func91InSelCfg(pub u32);

impl Func91InSelCfg {
    pub const fn func91_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func91_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func91_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func91_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig91_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig91_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func92InSelCfg(pub u32);

impl Func92InSelCfg {
    pub const fn func92_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func92_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func92_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func92_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig92_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig92_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func93InSelCfg(pub u32);

impl Func93InSelCfg {
    pub const fn func93_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func93_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func93_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func93_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig93_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig93_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func94InSelCfg(pub u32);

impl Func94InSelCfg {
    pub const fn func94_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func94_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func94_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func94_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig94_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig94_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func95InSelCfg(pub u32);

impl Func95InSelCfg {
    pub const fn func95_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func95_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func95_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func95_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig95_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig95_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func96InSelCfg(pub u32);

impl Func96InSelCfg {
    pub const fn func96_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func96_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func96_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func96_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig96_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig96_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func97InSelCfg(pub u32);

impl Func97InSelCfg {
    pub const fn func97_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func97_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func97_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func97_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig97_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig97_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func98InSelCfg(pub u32);

impl Func98InSelCfg {
    pub const fn func98_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func98_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func98_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func98_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig98_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig98_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func99InSelCfg(pub u32);

impl Func99InSelCfg {
    pub const fn func99_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func99_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func99_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func99_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig99_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig99_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func100InSelCfg(pub u32);

impl Func100InSelCfg {
    pub const fn func100_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func100_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func100_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func100_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig100_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig100_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func101InSelCfg(pub u32);

impl Func101InSelCfg {
    pub const fn func101_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func101_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func101_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func101_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig101_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig101_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func102InSelCfg(pub u32);

impl Func102InSelCfg {
    pub const fn func102_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func102_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func102_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func102_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig102_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig102_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func103InSelCfg(pub u32);

impl Func103InSelCfg {
    pub const fn func103_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func103_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func103_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func103_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig103_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig103_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func104InSelCfg(pub u32);

impl Func104InSelCfg {
    pub const fn func104_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func104_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func104_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func104_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig104_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig104_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func105InSelCfg(pub u32);

impl Func105InSelCfg {
    pub const fn func105_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func105_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func105_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func105_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig105_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig105_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func106InSelCfg(pub u32);

impl Func106InSelCfg {
    pub const fn func106_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func106_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func106_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func106_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig106_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig106_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func107InSelCfg(pub u32);

impl Func107InSelCfg {
    pub const fn func107_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func107_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func107_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func107_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig107_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig107_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func108InSelCfg(pub u32);

impl Func108InSelCfg {
    pub const fn func108_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func108_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func108_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func108_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig108_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig108_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func109InSelCfg(pub u32);

impl Func109InSelCfg {
    pub const fn func109_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func109_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func109_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func109_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig109_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig109_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func110InSelCfg(pub u32);

impl Func110InSelCfg {
    pub const fn func110_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func110_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func110_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func110_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig110_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig110_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func111InSelCfg(pub u32);

impl Func111InSelCfg {
    pub const fn func111_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func111_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func111_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func111_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig111_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig111_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func112InSelCfg(pub u32);

impl Func112InSelCfg {
    pub const fn func112_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func112_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func112_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func112_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig112_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig112_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func113InSelCfg(pub u32);

impl Func113InSelCfg {
    pub const fn func113_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func113_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func113_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func113_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig113_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig113_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func114InSelCfg(pub u32);

impl Func114InSelCfg {
    pub const fn func114_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func114_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func114_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func114_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig114_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig114_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func117InSelCfg(pub u32);

impl Func117InSelCfg {
    pub const fn func117_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func117_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func117_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func117_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig117_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig117_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func118InSelCfg(pub u32);

impl Func118InSelCfg {
    pub const fn func118_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func118_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func118_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func118_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig118_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig118_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func126InSelCfg(pub u32);

impl Func126InSelCfg {
    pub const fn func126_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func126_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func126_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func126_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig126_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig126_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func127InSelCfg(pub u32);

impl Func127InSelCfg {
    pub const fn func127_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func127_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func127_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func127_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig127_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig127_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func128InSelCfg(pub u32);

impl Func128InSelCfg {
    pub const fn func128_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func128_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func128_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func128_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig128_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig128_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func129InSelCfg(pub u32);

impl Func129InSelCfg {
    pub const fn func129_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func129_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func129_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func129_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig129_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig129_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func130InSelCfg(pub u32);

impl Func130InSelCfg {
    pub const fn func130_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func130_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func130_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func130_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig130_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig130_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func131InSelCfg(pub u32);

impl Func131InSelCfg {
    pub const fn func131_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func131_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func131_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func131_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig131_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig131_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func132InSelCfg(pub u32);

impl Func132InSelCfg {
    pub const fn func132_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func132_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func132_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func132_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig132_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig132_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func133InSelCfg(pub u32);

impl Func133InSelCfg {
    pub const fn func133_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func133_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func133_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func133_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig133_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig133_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func134InSelCfg(pub u32);

impl Func134InSelCfg {
    pub const fn func134_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func134_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func134_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func134_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig134_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig134_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func135InSelCfg(pub u32);

impl Func135InSelCfg {
    pub const fn func135_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func135_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func135_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func135_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig135_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig135_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func136InSelCfg(pub u32);

impl Func136InSelCfg {
    pub const fn func136_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func136_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func136_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func136_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig136_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig136_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func137InSelCfg(pub u32);

impl Func137InSelCfg {
    pub const fn func137_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func137_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func137_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func137_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig137_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig137_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func138InSelCfg(pub u32);

impl Func138InSelCfg {
    pub const fn func138_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func138_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func138_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func138_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig138_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig138_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func139InSelCfg(pub u32);

impl Func139InSelCfg {
    pub const fn func139_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func139_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func139_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func139_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig139_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig139_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func140InSelCfg(pub u32);

impl Func140InSelCfg {
    pub const fn func140_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func140_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func140_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func140_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig140_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig140_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func141InSelCfg(pub u32);

impl Func141InSelCfg {
    pub const fn func141_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func141_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func141_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func141_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig141_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig141_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func142InSelCfg(pub u32);

impl Func142InSelCfg {
    pub const fn func142_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func142_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func142_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func142_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig142_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig142_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func143InSelCfg(pub u32);

impl Func143InSelCfg {
    pub const fn func143_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func143_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func143_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func143_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig143_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig143_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func144InSelCfg(pub u32);

impl Func144InSelCfg {
    pub const fn func144_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func144_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func144_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func144_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig144_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig144_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func145InSelCfg(pub u32);

impl Func145InSelCfg {
    pub const fn func145_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func145_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func145_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func145_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig145_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig145_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func146InSelCfg(pub u32);

impl Func146InSelCfg {
    pub const fn func146_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func146_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func146_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func146_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig146_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig146_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func147InSelCfg(pub u32);

impl Func147InSelCfg {
    pub const fn func147_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func147_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func147_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func147_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig147_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig147_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func148InSelCfg(pub u32);

impl Func148InSelCfg {
    pub const fn func148_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func148_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func148_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func148_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig148_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig148_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func149InSelCfg(pub u32);

impl Func149InSelCfg {
    pub const fn func149_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func149_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func149_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func149_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig149_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig149_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func150InSelCfg(pub u32);

impl Func150InSelCfg {
    pub const fn func150_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func150_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func150_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func150_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig150_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig150_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func151InSelCfg(pub u32);

impl Func151InSelCfg {
    pub const fn func151_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func151_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func151_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func151_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig151_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig151_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func152InSelCfg(pub u32);

impl Func152InSelCfg {
    pub const fn func152_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func152_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func152_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func152_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig152_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig152_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func153InSelCfg(pub u32);

impl Func153InSelCfg {
    pub const fn func153_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func153_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func153_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func153_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig153_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig153_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func154InSelCfg(pub u32);

impl Func154InSelCfg {
    pub const fn func154_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func154_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func154_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func154_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig154_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig154_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func155InSelCfg(pub u32);

impl Func155InSelCfg {
    pub const fn func155_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func155_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func155_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func155_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig155_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig155_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func156InSelCfg(pub u32);

impl Func156InSelCfg {
    pub const fn func156_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func156_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func156_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func156_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig156_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig156_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func158InSelCfg(pub u32);

impl Func158InSelCfg {
    pub const fn func158_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func158_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func158_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func158_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig158_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig158_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func159InSelCfg(pub u32);

impl Func159InSelCfg {
    pub const fn func159_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func159_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func159_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func159_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig159_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig159_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func160InSelCfg(pub u32);

impl Func160InSelCfg {
    pub const fn func160_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func160_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func160_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func160_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig160_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig160_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func161InSelCfg(pub u32);

impl Func161InSelCfg {
    pub const fn func161_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func161_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func161_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func161_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig161_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig161_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func162InSelCfg(pub u32);

impl Func162InSelCfg {
    pub const fn func162_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func162_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func162_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func162_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig162_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig162_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func163InSelCfg(pub u32);

impl Func163InSelCfg {
    pub const fn func163_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func163_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func163_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func163_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig163_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig163_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func164InSelCfg(pub u32);

impl Func164InSelCfg {
    pub const fn func164_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func164_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func164_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func164_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig164_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig164_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func165InSelCfg(pub u32);

impl Func165InSelCfg {
    pub const fn func165_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func165_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func165_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func165_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig165_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig165_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func166InSelCfg(pub u32);

impl Func166InSelCfg {
    pub const fn func166_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func166_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func166_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func166_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig166_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig166_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func167InSelCfg(pub u32);

impl Func167InSelCfg {
    pub const fn func167_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func167_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func167_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func167_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig167_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig167_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func168InSelCfg(pub u32);

impl Func168InSelCfg {
    pub const fn func168_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func168_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func168_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func168_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig168_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig168_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func169InSelCfg(pub u32);

impl Func169InSelCfg {
    pub const fn func169_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func169_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func169_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func169_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig169_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig169_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func170InSelCfg(pub u32);

impl Func170InSelCfg {
    pub const fn func170_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func170_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func170_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func170_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig170_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig170_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func171InSelCfg(pub u32);

impl Func171InSelCfg {
    pub const fn func171_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func171_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func171_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func171_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig171_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig171_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func172InSelCfg(pub u32);

impl Func172InSelCfg {
    pub const fn func172_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func172_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func172_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func172_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig172_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig172_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func173InSelCfg(pub u32);

impl Func173InSelCfg {
    pub const fn func173_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func173_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func173_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func173_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig173_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig173_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func174InSelCfg(pub u32);

impl Func174InSelCfg {
    pub const fn func174_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func174_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func174_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func174_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig174_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig174_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func175InSelCfg(pub u32);

impl Func175InSelCfg {
    pub const fn func175_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func175_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func175_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func175_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig175_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig175_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func176InSelCfg(pub u32);

impl Func176InSelCfg {
    pub const fn func176_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func176_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func176_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func176_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig176_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig176_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func177InSelCfg(pub u32);

impl Func177InSelCfg {
    pub const fn func177_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func177_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func177_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func177_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig177_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig177_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func178InSelCfg(pub u32);

impl Func178InSelCfg {
    pub const fn func178_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func178_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func178_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func178_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig178_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig178_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func179InSelCfg(pub u32);

impl Func179InSelCfg {
    pub const fn func179_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func179_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func179_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func179_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig179_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig179_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func180InSelCfg(pub u32);

impl Func180InSelCfg {
    pub const fn func180_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func180_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func180_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func180_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig180_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig180_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func181InSelCfg(pub u32);

impl Func181InSelCfg {
    pub const fn func181_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func181_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func181_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func181_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig181_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig181_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func182InSelCfg(pub u32);

impl Func182InSelCfg {
    pub const fn func182_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func182_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func182_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func182_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig182_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig182_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func183InSelCfg(pub u32);

impl Func183InSelCfg {
    pub const fn func183_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func183_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func183_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func183_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig183_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig183_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func184InSelCfg(pub u32);

impl Func184InSelCfg {
    pub const fn func184_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func184_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func184_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func184_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig184_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig184_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func185InSelCfg(pub u32);

impl Func185InSelCfg {
    pub const fn func185_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func185_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func185_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func185_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig185_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig185_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func186InSelCfg(pub u32);

impl Func186InSelCfg {
    pub const fn func186_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func186_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func186_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func186_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig186_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig186_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func187InSelCfg(pub u32);

impl Func187InSelCfg {
    pub const fn func187_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func187_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func187_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func187_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig187_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig187_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func188InSelCfg(pub u32);

impl Func188InSelCfg {
    pub const fn func188_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func188_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func188_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func188_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig188_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig188_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func189InSelCfg(pub u32);

impl Func189InSelCfg {
    pub const fn func189_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func189_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func189_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func189_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig189_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig189_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func190InSelCfg(pub u32);

impl Func190InSelCfg {
    pub const fn func190_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func190_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func190_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func190_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig190_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig190_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func191InSelCfg(pub u32);

impl Func191InSelCfg {
    pub const fn func191_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func191_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func191_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func191_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig191_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig191_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func192InSelCfg(pub u32);

impl Func192InSelCfg {
    pub const fn func192_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func192_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func192_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func192_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig192_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig192_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func193InSelCfg(pub u32);

impl Func193InSelCfg {
    pub const fn func193_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func193_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func193_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func193_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig193_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig193_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func194InSelCfg(pub u32);

impl Func194InSelCfg {
    pub const fn func194_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func194_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func194_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func194_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig194_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig194_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func195InSelCfg(pub u32);

impl Func195InSelCfg {
    pub const fn func195_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func195_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func195_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func195_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig195_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig195_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func196InSelCfg(pub u32);

impl Func196InSelCfg {
    pub const fn func196_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func196_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func196_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func196_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig196_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig196_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func197InSelCfg(pub u32);

impl Func197InSelCfg {
    pub const fn func197_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func197_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func197_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func197_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig197_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig197_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func198InSelCfg(pub u32);

impl Func198InSelCfg {
    pub const fn func198_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func198_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func198_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func198_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig198_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig198_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func199InSelCfg(pub u32);

impl Func199InSelCfg {
    pub const fn func199_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func199_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func199_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func199_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig199_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig199_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func200InSelCfg(pub u32);

impl Func200InSelCfg {
    pub const fn func200_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func200_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func200_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func200_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig200_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig200_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func201InSelCfg(pub u32);

impl Func201InSelCfg {
    pub const fn func201_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func201_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func201_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func201_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig201_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig201_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func202InSelCfg(pub u32);

impl Func202InSelCfg {
    pub const fn func202_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func202_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func202_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func202_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig202_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig202_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func203InSelCfg(pub u32);

impl Func203InSelCfg {
    pub const fn func203_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func203_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func203_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func203_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig203_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig203_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func214InSelCfg(pub u32);

impl Func214InSelCfg {
    pub const fn func214_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func214_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func214_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func214_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig214_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig214_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func215InSelCfg(pub u32);

impl Func215InSelCfg {
    pub const fn func215_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func215_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func215_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func215_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig215_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig215_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func216InSelCfg(pub u32);

impl Func216InSelCfg {
    pub const fn func216_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func216_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func216_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func216_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig216_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig216_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func217InSelCfg(pub u32);

impl Func217InSelCfg {
    pub const fn func217_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func217_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func217_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func217_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig217_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig217_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func218InSelCfg(pub u32);

impl Func218InSelCfg {
    pub const fn func218_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func218_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func218_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func218_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig218_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig218_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func219InSelCfg(pub u32);

impl Func219InSelCfg {
    pub const fn func219_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func219_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func219_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func219_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig219_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig219_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func220InSelCfg(pub u32);

impl Func220InSelCfg {
    pub const fn func220_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func220_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func220_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func220_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig220_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig220_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func221InSelCfg(pub u32);

impl Func221InSelCfg {
    pub const fn func221_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func221_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func221_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func221_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig221_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig221_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func222InSelCfg(pub u32);

impl Func222InSelCfg {
    pub const fn func222_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func222_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func222_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func222_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig222_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig222_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func223InSelCfg(pub u32);

impl Func223InSelCfg {
    pub const fn func223_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func223_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func223_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func223_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig223_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig223_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func224InSelCfg(pub u32);

impl Func224InSelCfg {
    pub const fn func224_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func224_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func224_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func224_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig224_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig224_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func225InSelCfg(pub u32);

impl Func225InSelCfg {
    pub const fn func225_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func225_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func225_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func225_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig225_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig225_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func226InSelCfg(pub u32);

impl Func226InSelCfg {
    pub const fn func226_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func226_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func226_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func226_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig226_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig226_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func227InSelCfg(pub u32);

impl Func227InSelCfg {
    pub const fn func227_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func227_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func227_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func227_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig227_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig227_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func228InSelCfg(pub u32);

impl Func228InSelCfg {
    pub const fn func228_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func228_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func228_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func228_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig228_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig228_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func229InSelCfg(pub u32);

impl Func229InSelCfg {
    pub const fn func229_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func229_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func229_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func229_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig229_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig229_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func230InSelCfg(pub u32);

impl Func230InSelCfg {
    pub const fn func230_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func230_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func230_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func230_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig230_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig230_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func231InSelCfg(pub u32);

impl Func231InSelCfg {
    pub const fn func231_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func231_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func231_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func231_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig231_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig231_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func232InSelCfg(pub u32);

impl Func232InSelCfg {
    pub const fn func232_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func232_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func232_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func232_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig232_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig232_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func233InSelCfg(pub u32);

impl Func233InSelCfg {
    pub const fn func233_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func233_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func233_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func233_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig233_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig233_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func234InSelCfg(pub u32);

impl Func234InSelCfg {
    pub const fn func234_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func234_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func234_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func234_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig234_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig234_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func235InSelCfg(pub u32);

impl Func235InSelCfg {
    pub const fn func235_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func235_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func235_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func235_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig235_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig235_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func236InSelCfg(pub u32);

impl Func236InSelCfg {
    pub const fn func236_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func236_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func236_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func236_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig236_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig236_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func237InSelCfg(pub u32);

impl Func237InSelCfg {
    pub const fn func237_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func237_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func237_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func237_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig237_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig237_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func238InSelCfg(pub u32);

impl Func238InSelCfg {
    pub const fn func238_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func238_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func238_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func238_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig238_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig238_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func239InSelCfg(pub u32);

impl Func239InSelCfg {
    pub const fn func239_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func239_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func239_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func239_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig239_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig239_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func240InSelCfg(pub u32);

impl Func240InSelCfg {
    pub const fn func240_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func240_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func240_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func240_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig240_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig240_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func241InSelCfg(pub u32);

impl Func241InSelCfg {
    pub const fn func241_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func241_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func241_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func241_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig241_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig241_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func242InSelCfg(pub u32);

impl Func242InSelCfg {
    pub const fn func242_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func242_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func242_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func242_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig242_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig242_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func243InSelCfg(pub u32);

impl Func243InSelCfg {
    pub const fn func243_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func243_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func243_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func243_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig243_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig243_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func244InSelCfg(pub u32);

impl Func244InSelCfg {
    pub const fn func244_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func244_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func244_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func244_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig244_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig244_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func245InSelCfg(pub u32);

impl Func245InSelCfg {
    pub const fn func245_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func245_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func245_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func245_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig245_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig245_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func246InSelCfg(pub u32);

impl Func246InSelCfg {
    pub const fn func246_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func246_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func246_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func246_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig246_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig246_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func247InSelCfg(pub u32);

impl Func247InSelCfg {
    pub const fn func247_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func247_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func247_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func247_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig247_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig247_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func248InSelCfg(pub u32);

impl Func248InSelCfg {
    pub const fn func248_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func248_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func248_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func248_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig248_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig248_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func249InSelCfg(pub u32);

impl Func249InSelCfg {
    pub const fn func249_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func249_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func249_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func249_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig249_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig249_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func250InSelCfg(pub u32);

impl Func250InSelCfg {
    pub const fn func250_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func250_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func250_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func250_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig250_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig250_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func251InSelCfg(pub u32);

impl Func251InSelCfg {
    pub const fn func251_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func251_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func251_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func251_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig251_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig251_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func252InSelCfg(pub u32);

impl Func252InSelCfg {
    pub const fn func252_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func252_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func252_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func252_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig252_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig252_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func253InSelCfg(pub u32);

impl Func253InSelCfg {
    pub const fn func253_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func253_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func253_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func253_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig253_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig253_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func254InSelCfg(pub u32);

impl Func254InSelCfg {
    pub const fn func254_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func254_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func254_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func254_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig254_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig254_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func255InSelCfg(pub u32);

impl Func255InSelCfg {
    pub const fn func255_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func255_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func255_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func255_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig255_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig255_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncOutSelCfg(pub u32);

impl FuncOutSelCfg {
    pub const fn func_out_sel(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_func_out_sel(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn func_out_inv_sel(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_func_out_inv_sel(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn func_oen_sel(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_func_oen_sel(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn func_oen_inv_sel(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_func_oen_inv_sel(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr2(pub u32);

impl Intr2 {
    pub const fn int_2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr12(pub u32);

impl Intr12 {
    pub const fn int1_2(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr3(pub u32);

impl Intr3 {
    pub const fn int_3(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr13(pub u32);

impl Intr13 {
    pub const fn int1_3(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn comp0_neg_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_comp0_neg_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn comp0_pos_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_comp0_pos_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn comp0_all_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_comp0_all_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn comp1_neg_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_comp1_neg_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn comp1_pos_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_comp1_pos_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn comp1_all_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_comp1_all_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn bistok_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_bistok_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn bistfail_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_bistfail_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn comp0_neg_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn comp0_pos_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn comp0_all_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn comp1_neg_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn comp1_pos_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn comp1_all_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn bistok_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn bistfail_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn comp0_neg_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_comp0_neg_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn comp0_pos_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_comp0_pos_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn comp0_all_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_comp0_all_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn comp1_neg_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_comp1_neg_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn comp1_pos_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_comp1_pos_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn comp1_all_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_comp1_all_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn bistok_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_bistok_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn bistfail_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_bistfail_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_comp0_neg_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_comp0_pos_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_comp0_all_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_comp1_neg_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_comp1_pos_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_comp1_all_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_bistok_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_bistfail_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ZeroDetFilterCnt(pub u32);

impl ZeroDetFilterCnt {
    pub const fn zero_det_filter_cnt(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_zero_det_filter_cnt(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SendSeq(pub u32);

impl SendSeq {
    pub const fn send_seq(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_seq(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ReciveSeq(pub u32);

impl ReciveSeq {
    pub const fn recive_seq(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BistinSel(pub u32);

impl BistinSel {
    pub const fn bistin_sel(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_bistin_sel(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BistCtrl(pub u32);

impl BistCtrl {
    pub const fn bist_pad_oe(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_bist_pad_oe(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_bist_start(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}
