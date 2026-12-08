/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/emac_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Emac {
    address: usize,
}

impl Emac {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn macconfiguration(self) -> Reg<Macconfiguration, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn macframefilter(self) -> Reg<Macframefilter, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn hashtablehigh(self) -> Reg<Hashtablehigh, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn hashtablelow(self) -> Reg<Hashtablelow, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn gmiiaddress(self) -> Reg<Gmiiaddress, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn gmiidata(self) -> Reg<Gmiidata, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn flowcontrol(self) -> Reg<Flowcontrol, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn vlantag(self) -> Reg<Vlantag, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn version(self) -> Reg<Version, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn debug(self) -> Reg<Debug, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn remotewakeupframefilter(self) -> Reg<Remotewakeupframefilter, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn pmtcontrolandstatus(self) -> Reg<Pmtcontrolandstatus, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn lpicontrolandstatus(self) -> Reg<Lpicontrolandstatus, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn lpitimerscontrol(self) -> Reg<Lpitimerscontrol, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn interruptstatus(self) -> Reg<Interruptstatus, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn interruptmask(self) -> Reg<Interruptmask, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn macaddress0high(self) -> Reg<Macaddress0high, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn macaddress0low(self) -> Reg<Macaddress0low, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn macaddresshigh(self, n: usize) -> Reg<Macaddresshigh, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x48 + (n - 1) * 0x8) } }
    pub const fn macaddress1low(self) -> Reg<Macaddress1low, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn macaddress2low(self) -> Reg<Macaddress2low, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn macaddress3low(self) -> Reg<Macaddress3low, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn macaddress4high(self) -> Reg<Macaddress4high, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn macaddress4low(self) -> Reg<Macaddress4low, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn macaddress5high(self) -> Reg<Macaddress5high, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn macaddress5low(self) -> Reg<Macaddress5low, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn macaddress6low(self) -> Reg<Macaddress6low, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn macaddress7low(self) -> Reg<Macaddress7low, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn ancontrol(self) -> Reg<Ancontrol, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn anstatus(self) -> Reg<Anstatus, R> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn autonegotiationadvertisement(self) -> Reg<Autonegotiationadvertisement, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn autonegotiationlinkpartnerability(self) -> Reg<Autonegotiationlinkpartnerability, R> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn autonegotiationexpansion(self) -> Reg<Autonegotiationexpansion, R> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn tbiextendedstatus(self) -> Reg<Tbiextendedstatus, R> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn sgmii_rgmii_smiicontrolandstatus(self) -> Reg<SgmiiRgmiiSmiicontrolandstatus, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn watchdogtimeout(self) -> Reg<Watchdogtimeout, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn generalpurposeio(self) -> Reg<Generalpurposeio, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn layer3andlayer4controlregister0(self) -> Reg<Layer3andlayer4controlregister0, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn layer4addressregister0(self) -> Reg<Layer4addressregister0, RW> { unsafe { Reg::new(self.address + 0x404) } }
    pub const fn layer3address0register0(self) -> Reg<Layer3address0register0, RW> { unsafe { Reg::new(self.address + 0x410) } }
    pub const fn layer3address1register0(self) -> Reg<Layer3address1register0, RW> { unsafe { Reg::new(self.address + 0x414) } }
    pub const fn layer3address2register0(self) -> Reg<Layer3address2register0, RW> { unsafe { Reg::new(self.address + 0x418) } }
    pub const fn layer3address3register0(self) -> Reg<Layer3address3register0, RW> { unsafe { Reg::new(self.address + 0x41c) } }
    pub const fn hashtableregister0(self) -> Reg<Hashtableregister0, RW> { unsafe { Reg::new(self.address + 0x500) } }
    pub const fn vlantaginclusionorreplacement(self) -> Reg<Vlantaginclusionorreplacement, RW> { unsafe { Reg::new(self.address + 0x584) } }
    pub const fn vlanhashtable(self) -> Reg<Vlanhashtable, RW> { unsafe { Reg::new(self.address + 0x588) } }
    pub const fn timestampcontrol(self) -> Reg<Timestampcontrol, RW> { unsafe { Reg::new(self.address + 0x700) } }
    pub const fn subsecondincrement(self) -> Reg<Subsecondincrement, RW> { unsafe { Reg::new(self.address + 0x704) } }
    pub const fn systemtimeseconds(self) -> Reg<Systemtimeseconds, R> { unsafe { Reg::new(self.address + 0x708) } }
    pub const fn systemtimenanoseconds(self) -> Reg<Systemtimenanoseconds, R> { unsafe { Reg::new(self.address + 0x70c) } }
    pub const fn systemtimesecondsupdate(self) -> Reg<Systemtimesecondsupdate, RW> { unsafe { Reg::new(self.address + 0x710) } }
    pub const fn systemtimenanosecondsupdate(self) -> Reg<Systemtimenanosecondsupdate, RW> { unsafe { Reg::new(self.address + 0x714) } }
    pub const fn timestampaddend(self) -> Reg<Timestampaddend, RW> { unsafe { Reg::new(self.address + 0x718) } }
    pub const fn targettimeseconds(self) -> Reg<Targettimeseconds, RW> { unsafe { Reg::new(self.address + 0x71c) } }
    pub const fn targettimenanoseconds(self) -> Reg<Targettimenanoseconds, RW> { unsafe { Reg::new(self.address + 0x720) } }
    pub const fn systemtimehigherwordseconds(self) -> Reg<Systemtimehigherwordseconds, RW> { unsafe { Reg::new(self.address + 0x724) } }
    pub const fn timestampstatus(self) -> Reg<Timestampstatus, RW> { unsafe { Reg::new(self.address + 0x728) } }
    pub const fn ppscontrol(self) -> Reg<Ppscontrol, RW> { unsafe { Reg::new(self.address + 0x72c) } }
    pub const fn auxiliarytimestampnanoseconds(self) -> Reg<Auxiliarytimestampnanoseconds, R> { unsafe { Reg::new(self.address + 0x730) } }
    pub const fn auxiliarytimestampseconds(self) -> Reg<Auxiliarytimestampseconds, R> { unsafe { Reg::new(self.address + 0x734) } }
    pub const fn avmaccontrol(self) -> Reg<Avmaccontrol, RW> { unsafe { Reg::new(self.address + 0x738) } }
    pub const fn pps0interval(self) -> Reg<Pps0interval, RW> { unsafe { Reg::new(self.address + 0x760) } }
    pub const fn pps0width(self) -> Reg<Pps0width, RW> { unsafe { Reg::new(self.address + 0x764) } }
    pub const fn pps1targettimeseconds(self) -> Reg<Pps1targettimeseconds, RW> { unsafe { Reg::new(self.address + 0x780) } }
    pub const fn pps1targettimenanoseconds(self) -> Reg<Pps1targettimenanoseconds, RW> { unsafe { Reg::new(self.address + 0x784) } }
    pub const fn macaddress32high(self) -> Reg<Macaddress32high, RW> { unsafe { Reg::new(self.address + 0x880) } }
    pub const fn busmode(self) -> Reg<Busmode, RW> { unsafe { Reg::new(self.address + 0x1000) } }
    pub const fn transmitpolldemand(self) -> Reg<Transmitpolldemand, R> { unsafe { Reg::new(self.address + 0x1004) } }
    pub const fn receivepolldemand(self) -> Reg<Receivepolldemand, R> { unsafe { Reg::new(self.address + 0x1008) } }
    pub const fn receivedescriptorlistaddress(self) -> Reg<Receivedescriptorlistaddress, RW> { unsafe { Reg::new(self.address + 0x100c) } }
    pub const fn transmitdescriptorlistaddress(self) -> Reg<Transmitdescriptorlistaddress, RW> { unsafe { Reg::new(self.address + 0x1010) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x1014) } }
    pub const fn operationmode(self) -> Reg<Operationmode, RW> { unsafe { Reg::new(self.address + 0x1018) } }
    pub const fn interruptenable(self) -> Reg<Interruptenable, RW> { unsafe { Reg::new(self.address + 0x101c) } }
    pub const fn missedframeandbufferoverflowcounter(self) -> Reg<Missedframeandbufferoverflowcounter, RW> { unsafe { Reg::new(self.address + 0x1020) } }
    pub const fn receiveinterruptwatchdogtimer(self) -> Reg<Receiveinterruptwatchdogtimer, RW> { unsafe { Reg::new(self.address + 0x1024) } }
    pub const fn axibusmode(self) -> Reg<Axibusmode, RW> { unsafe { Reg::new(self.address + 0x1028) } }
    pub const fn ahboraxistatus(self) -> Reg<Ahboraxistatus, R> { unsafe { Reg::new(self.address + 0x102c) } }
    pub const fn currenthosttransmitdescriptor(self) -> Reg<Currenthosttransmitdescriptor, R> { unsafe { Reg::new(self.address + 0x1048) } }
    pub const fn currenthostreceivedescriptor(self) -> Reg<Currenthostreceivedescriptor, R> { unsafe { Reg::new(self.address + 0x104c) } }
    pub const fn currenthosttransmitbufferaddress(self) -> Reg<Currenthosttransmitbufferaddress, R> { unsafe { Reg::new(self.address + 0x1050) } }
    pub const fn currenthostreceivebufferaddress(self) -> Reg<Currenthostreceivebufferaddress, R> { unsafe { Reg::new(self.address + 0x1054) } }
    pub const fn hwfeature(self) -> Reg<Hwfeature, R> { unsafe { Reg::new(self.address + 0x1058) } }
    pub const fn channel1busmode(self) -> Reg<Channel1busmode, RW> { unsafe { Reg::new(self.address + 0x1100) } }
    pub const fn channeltransmitpolldemand(self, n: usize) -> Reg<Channeltransmitpolldemand, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1104 + (n - 1) * 0x100) } }
    pub const fn channelreceivepolldemand(self, n: usize) -> Reg<Channelreceivepolldemand, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1108 + (n - 1) * 0x100) } }
    pub const fn channelreceivedescriptorlistaddress(self, n: usize) -> Reg<Channelreceivedescriptorlistaddress, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x110c + (n - 1) * 0x100) } }
    pub const fn channeltransmitdescriptorlistaddress(self, n: usize) -> Reg<Channeltransmitdescriptorlistaddress, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1110 + (n - 1) * 0x100) } }
    pub const fn channelstatus(self, n: usize) -> Reg<Channelstatus, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1114 + (n - 1) * 0x100) } }
    pub const fn channel1operationmode(self) -> Reg<Channel1operationmode, RW> { unsafe { Reg::new(self.address + 0x1118) } }
    pub const fn channelinterruptenable(self, n: usize) -> Reg<Channelinterruptenable, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x111c + (n - 1) * 0x100) } }
    pub const fn channelmissedframeandbufferoverflowcounter(self, n: usize) -> Reg<Channelmissedframeandbufferoverflowcounter, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1120 + (n - 1) * 0x100) } }
    pub const fn channelreceiveinterruptwatchdogtimer(self, n: usize) -> Reg<Channelreceiveinterruptwatchdogtimer, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1124 + (n - 1) * 0x100) } }
    pub const fn channel1slotfunctioncontrolandstatus(self) -> Reg<Channel1slotfunctioncontrolandstatus, RW> { unsafe { Reg::new(self.address + 0x1130) } }
    pub const fn channelcurrenthosttransmitdescriptor(self, n: usize) -> Reg<Channelcurrenthosttransmitdescriptor, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1148 + (n - 1) * 0x100) } }
    pub const fn channelcurrenthostreceivedescriptor(self, n: usize) -> Reg<Channelcurrenthostreceivedescriptor, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x114c + (n - 1) * 0x100) } }
    pub const fn channelcurrenthosttransmitbufferaddress(self, n: usize) -> Reg<Channelcurrenthosttransmitbufferaddress, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1150 + (n - 1) * 0x100) } }
    pub const fn channelcurrenthostreceivebufferaddress(self, n: usize) -> Reg<Channelcurrenthostreceivebufferaddress, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1154 + (n - 1) * 0x100) } }
    pub const fn channelcbscontrol(self, n: usize) -> Reg<Channelcbscontrol, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1160 + (n - 1) * 0x100) } }
    pub const fn channelcbsstatus(self, n: usize) -> Reg<Channelcbsstatus, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1164 + (n - 1) * 0x100) } }
    pub const fn channelidleslopecredit(self, n: usize) -> Reg<Channelidleslopecredit, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1168 + (n - 1) * 0x100) } }
    pub const fn channelsendslopecredit(self, n: usize) -> Reg<Channelsendslopecredit, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x116c + (n - 1) * 0x100) } }
    pub const fn channelhicredit(self, n: usize) -> Reg<Channelhicredit, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1170 + (n - 1) * 0x100) } }
    pub const fn channellocredit(self, n: usize) -> Reg<Channellocredit, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x1174 + (n - 1) * 0x100) } }
    pub const fn channel2busmode(self) -> Reg<Channel2busmode, RW> { unsafe { Reg::new(self.address + 0x1200) } }
    pub const fn channel2operationmode(self) -> Reg<Channel2operationmode, RW> { unsafe { Reg::new(self.address + 0x1218) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macconfiguration(pub u32);

impl Macconfiguration {
    pub const fn prelen(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_prelen(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn re(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_re(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn te(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_te(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dc(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dc(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn bl(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_bl(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn acs(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_acs(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lud(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lud(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dr(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_dr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ipc(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ipc(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn dm(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_dm(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn lm(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_lm(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn r#do(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_do(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fes(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fes(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ps(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ps(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn dcrs(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_dcrs(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ifg(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_ifg(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn je(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_je(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn be(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_be(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn jd(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_jd(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn wd(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_wd(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn tc(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_tc(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn cst(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_cst(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn sfterr(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_sfterr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn twokpe(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_twokpe(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sarc(self) -> u32 { get(self.0, 28, 3) }
    pub const fn set_sarc(&mut self, value: u32) { set(&mut self.0, 28, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macframefilter(pub u32);

impl Macframefilter {
    pub const fn promiscuous_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_promiscuous_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn huc(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_huc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hmc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hmc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn daif(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_daif(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pm(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pm(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dbf(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dbf(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pcf(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_pcf(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn saif(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_saif(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn saf(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_saf(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn hpf(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hpf(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn vtfe(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_vtfe(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ipfe(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ipfe(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn dntu(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_dntu(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ra(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ra(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hashtablehigh(pub u32);

impl Hashtablehigh {
    pub const fn hth(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hth(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hashtablelow(pub u32);

impl Hashtablelow {
    pub const fn htl(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_htl(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Gmiiaddress(pub u32);

impl Gmiiaddress {
    pub const fn gb(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cr(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_cr(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
    pub const fn gr(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_gr(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn pa(self) -> u32 { get(self.0, 11, 5) }
    pub const fn set_pa(&mut self, value: u32) { set(&mut self.0, 11, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Gmiidata(pub u32);

impl Gmiidata {
    pub const fn gd(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_gd(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Flowcontrol(pub u32);

impl Flowcontrol {
    pub const fn fcb_bpa(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tfe(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tfe(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn receive_flow_ctrl_e(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_receive_flow_ctrl_e(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn up(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_up(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn plt(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_plt(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn dzpq(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dzpq(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn pt(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_pt(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vlantag(pub u32);

impl Vlantag {
    pub const fn vl(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_vl(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn etv(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etv(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn vtim(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_vtim(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn esvl(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_esvl(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn vthm(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_vthm(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn snpsver(self) -> u32 { get(self.0, 0, 8) }
    pub const fn userver(self) -> u32 { get(self.0, 8, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Debug(pub u32);

impl Debug {
    pub const fn rpests(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rfcfcsts(self) -> u32 { get(self.0, 1, 2) }
    pub const fn rwcsts(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn rrcsts(self) -> u32 { get(self.0, 5, 2) }
    pub const fn rxfsts(self) -> u32 { get(self.0, 8, 2) }
    pub const fn tpests(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn tfcsts(self) -> u32 { get(self.0, 17, 2) }
    pub const fn txpaused(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn trcsts(self) -> u32 { get(self.0, 20, 2) }
    pub const fn twcsts(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn txfsts(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn txstsfsts(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Remotewakeupframefilter(pub u32);

impl Remotewakeupframefilter {
    pub const fn wkupfrm_filter(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wkupfrm_filter(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pmtcontrolandstatus(pub u32);

impl Pmtcontrolandstatus {
    pub const fn pwrdwn(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn mgkpkten(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mgkpkten(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rwkpkten(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rwkpkten(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mgkprcvd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mgkprcvd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rwkprcvd(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rwkprcvd(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn glblucast(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_glblucast(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn rwkptr(self) -> u32 { get(self.0, 24, 5) }
    pub const fn rwkfiltrst(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lpicontrolandstatus(pub u32);

impl Lpicontrolandstatus {
    pub const fn tlpien(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tlpien(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tlpiex(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tlpiex(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rlpien(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rlpien(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rlpiex(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rlpiex(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tlpist(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn rlpist(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn lpien(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_lpien(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn pls(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_pls(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn plsen(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_plsen(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn lpitxa(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_lpitxa(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lpitimerscontrol(pub u32);

impl Lpitimerscontrol {
    pub const fn twt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_twt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn lst(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_lst(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Interruptstatus(pub u32);

impl Interruptstatus {
    pub const fn rgsmiiis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn pcslchgis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn pcsancis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn pmtis(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn mmcis(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn mmcrxis(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn mmctxis(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn mmcrxipis(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn tsis(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn lpiis(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpiis(self) -> bool { get(self.0, 11, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Interruptmask(pub u32);

impl Interruptmask {
    pub const fn rgsmiiim(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rgsmiiim(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pcslchgim(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pcslchgim(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pcsancim(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pcsancim(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pmtim(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pmtim(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tsim(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tsim(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lpiim(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lpiim(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress0high(pub u32);

impl Macaddress0high {
    pub const fn addrhi_0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi_0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn ae_0(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress0low(pub u32);

impl Macaddress0low {
    pub const fn addrlo_0(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_0(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddresshigh(pub u32);

impl Macaddresshigh {
    pub const fn addrhi(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mbc(self) -> u32 { get(self.0, 24, 6) }
    pub const fn set_mbc(&mut self, value: u32) { set(&mut self.0, 24, 6, value) }
    pub const fn sa(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sa(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ae(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress1low(pub u32);

impl Macaddress1low {
    pub const fn addrlo_1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress2low(pub u32);

impl Macaddress2low {
    pub const fn addrlo_2(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_2(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
    pub const fn addrhi_3(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi_3(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mbc_3(self) -> u32 { get(self.0, 24, 6) }
    pub const fn set_mbc_3(&mut self, value: u32) { set(&mut self.0, 24, 6, value) }
    pub const fn sa_3(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sa_3(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ae_3(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae_3(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress3low(pub u32);

impl Macaddress3low {
    pub const fn addrlo_3(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_3(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress4high(pub u32);

impl Macaddress4high {
    pub const fn addrhi_4(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi_4(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mbc_4(self) -> u32 { get(self.0, 24, 6) }
    pub const fn set_mbc_4(&mut self, value: u32) { set(&mut self.0, 24, 6, value) }
    pub const fn sa_4(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sa_4(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ae_4(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae_4(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress4low(pub u32);

impl Macaddress4low {
    pub const fn addrlo_4(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_4(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress5high(pub u32);

impl Macaddress5high {
    pub const fn addrhi_5(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi_5(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mbc_5(self) -> u32 { get(self.0, 24, 6) }
    pub const fn set_mbc_5(&mut self, value: u32) { set(&mut self.0, 24, 6, value) }
    pub const fn sa_5(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sa_5(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ae_5(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae_5(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress5low(pub u32);

impl Macaddress5low {
    pub const fn addrlo_5(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_5(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
    pub const fn addrhi_6(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi_6(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mbc_6(self) -> u32 { get(self.0, 24, 6) }
    pub const fn set_mbc_6(&mut self, value: u32) { set(&mut self.0, 24, 6, value) }
    pub const fn sa_6(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sa_6(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ae_6(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae_6(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress6low(pub u32);

impl Macaddress6low {
    pub const fn addrlo_6(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_6(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
    pub const fn addrhi_7(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi_7(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mbc_7(self) -> u32 { get(self.0, 24, 6) }
    pub const fn set_mbc_7(&mut self, value: u32) { set(&mut self.0, 24, 6, value) }
    pub const fn sa_7(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sa_7(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ae_7(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae_7(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress7low(pub u32);

impl Macaddress7low {
    pub const fn addrlo_7(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_addrlo_7(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ancontrol(pub u32);

impl Ancontrol {
    pub const fn ran(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ane(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ane(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ele(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ele(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ecd(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ecd(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn lr(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_lr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn sgmral(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_sgmral(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Anstatus(pub u32);

impl Anstatus {
    pub const fn ls(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ana(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn anc(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn es(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Autonegotiationadvertisement(pub u32);

impl Autonegotiationadvertisement {
    pub const fn fd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_fd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn hd(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_hd(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn pse(self) -> u32 { get(self.0, 7, 2) }
    pub const fn set_pse(&mut self, value: u32) { set(&mut self.0, 7, 2, value) }
    pub const fn rfe(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_rfe(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn np(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Autonegotiationlinkpartnerability(pub u32);

impl Autonegotiationlinkpartnerability {
    pub const fn fd_ability(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn hd_ability(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn pse_ability(self) -> u32 { get(self.0, 7, 2) }
    pub const fn rfe_ability(self) -> u32 { get(self.0, 12, 2) }
    pub const fn ack(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn no(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Autonegotiationexpansion(pub u32);

impl Autonegotiationexpansion {
    pub const fn npr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn npa(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tbiextendedstatus(pub u32);

impl Tbiextendedstatus {
    pub const fn ghd(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gfd(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SgmiiRgmiiSmiicontrolandstatus(pub u32);

impl SgmiiRgmiiSmiicontrolandstatus {
    pub const fn lnkmod(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn lnkspeed(self) -> u32 { get(self.0, 1, 2) }
    pub const fn lnksts(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn jabto(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn falscardet(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn smidrxs(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_smidrxs(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Watchdogtimeout(pub u32);

impl Watchdogtimeout {
    pub const fn wto(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_wto(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn pwe(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_pwe(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Generalpurposeio(pub u32);

impl Generalpurposeio {
    pub const fn gpis(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_gpis(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn gpo(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_gpo(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn gpie(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_gpie(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn gpit(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_gpit(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Layer3andlayer4controlregister0(pub u32);

impl Layer3andlayer4controlregister0 {
    pub const fn l3pen0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l3pen0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l3sam0(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l3sam0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l3saim0(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l3saim0(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l3dam0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l3dam0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l3daim0(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l3daim0(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l3hsbm0(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_l3hsbm0(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn l3hdbm0(self) -> u32 { get(self.0, 11, 5) }
    pub const fn set_l3hdbm0(&mut self, value: u32) { set(&mut self.0, 11, 5, value) }
    pub const fn l4pen0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l4pen0(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn l4spm0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_l4spm0(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn l4spim0(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_l4spim0(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn l4dpm0(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_l4dpm0(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l4dpim0(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_l4dpim0(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Layer4addressregister0(pub u32);

impl Layer4addressregister0 {
    pub const fn l4sp0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_l4sp0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn l4dp0(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_l4dp0(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Layer3address0register0(pub u32);

impl Layer3address0register0 {
    pub const fn l3a00(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l3a00(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Layer3address1register0(pub u32);

impl Layer3address1register0 {
    pub const fn l3a10(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l3a10(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Layer3address2register0(pub u32);

impl Layer3address2register0 {
    pub const fn l3a20(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l3a20(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Layer3address3register0(pub u32);

impl Layer3address3register0 {
    pub const fn l3a30(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l3a30(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hashtableregister0(pub u32);

impl Hashtableregister0 {
    pub const fn ht31t0(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ht31t0(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vlantaginclusionorreplacement(pub u32);

impl Vlantaginclusionorreplacement {
    pub const fn vlt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_vlt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn vlc(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_vlc(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn vlp(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_vlp(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn csvl(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_csvl(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vlanhashtable(pub u32);

impl Vlanhashtable {
    pub const fn vlht(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_vlht(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timestampcontrol(pub u32);

impl Timestampcontrol {
    pub const fn tsena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tsena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tscfupdt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tscfupdt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tsinit(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn tsupdt(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn tstrig(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn tsaddreg(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn tsenall(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tsenall(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn tsctrlssr(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tsctrlssr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn tsver2ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_tsver2ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn tsipena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_tsipena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn tsipv6ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_tsipv6ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tsipv4ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tsipv4ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tsevntena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_tsevntena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn tsmstrena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_tsmstrena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn snaptypsel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_snaptypsel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn tsenmacaddr(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_tsenmacaddr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn atsfc(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn atsen0(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_atsen0(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn atsen1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_atsen1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn atsen2(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_atsen2(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn atsen3(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_atsen3(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Subsecondincrement(pub u32);

impl Subsecondincrement {
    pub const fn ssinc(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ssinc(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Systemtimeseconds(pub u32);

impl Systemtimeseconds {
    pub const fn tss_ro(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Systemtimenanoseconds(pub u32);

impl Systemtimenanoseconds {
    pub const fn tsss_ro(self) -> u32 { get(self.0, 0, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Systemtimesecondsupdate(pub u32);

impl Systemtimesecondsupdate {
    pub const fn tss(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tss(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Systemtimenanosecondsupdate(pub u32);

impl Systemtimenanosecondsupdate {
    pub const fn tsss(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_tsss(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn addsub(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_addsub(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timestampaddend(pub u32);

impl Timestampaddend {
    pub const fn tsar(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tsar(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Targettimeseconds(pub u32);

impl Targettimeseconds {
    pub const fn tstr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tstr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Targettimenanoseconds(pub u32);

impl Targettimenanoseconds {
    pub const fn ttslo(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_ttslo(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn trgtbusy(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Systemtimehigherwordseconds(pub u32);

impl Systemtimehigherwordseconds {
    pub const fn tshwr(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_tshwr(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timestampstatus(pub u32);

impl Timestampstatus {
    pub const fn tssovf(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tssovf(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tstargt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tstargt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn auxtstrig(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_auxtstrig(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tstrgterr(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tstrgterr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tstargt1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tstargt1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tstrgterr1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tstrgterr1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tstargt2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tstargt2(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tstrgterr2(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tstrgterr2(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tstargt3(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tstargt3(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn tstrgterr3(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tstrgterr3(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn atsstn(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_atsstn(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn atsstm(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn atsns(self) -> u32 { get(self.0, 25, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ppscontrol(pub u32);

impl Ppscontrol {
    pub const fn ppsctrl0(self) -> u32 { get(self.0, 0, 4) }
    pub const fn ppsen0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ppsen0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn trgtmodsel0(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_trgtmodsel0(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn ppscmd1(self) -> u32 { get(self.0, 8, 3) }
    pub const fn trgtmodsel1(self) -> u32 { get(self.0, 13, 2) }
    pub const fn set_trgtmodsel1(&mut self, value: u32) { set(&mut self.0, 13, 2, value) }
    pub const fn ppscmd2(self) -> u32 { get(self.0, 16, 3) }
    pub const fn trgtmodsel2(self) -> u32 { get(self.0, 21, 2) }
    pub const fn set_trgtmodsel2(&mut self, value: u32) { set(&mut self.0, 21, 2, value) }
    pub const fn ppscmd3(self) -> u32 { get(self.0, 24, 3) }
    pub const fn trgtmodsel3(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_trgtmodsel3(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Auxiliarytimestampnanoseconds(pub u32);

impl Auxiliarytimestampnanoseconds {
    pub const fn auxtslo(self) -> u32 { get(self.0, 0, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Auxiliarytimestampseconds(pub u32);

impl Auxiliarytimestampseconds {
    pub const fn auxtshi(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Avmaccontrol(pub u32);

impl Avmaccontrol {
    pub const fn avt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_avt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn avp(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_avp(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
    pub const fn vqe(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_vqe(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn avcd(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_avcd(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn avch(self) -> u32 { get(self.0, 21, 2) }
    pub const fn set_avch(&mut self, value: u32) { set(&mut self.0, 21, 2, value) }
    pub const fn ptpch(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_ptpch(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pps0interval(pub u32);

impl Pps0interval {
    pub const fn ppsint(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ppsint(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pps0width(pub u32);

impl Pps0width {
    pub const fn ppswidth(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ppswidth(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pps1targettimeseconds(pub u32);

impl Pps1targettimeseconds {
    pub const fn tstrh1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tstrh1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pps1targettimenanoseconds(pub u32);

impl Pps1targettimenanoseconds {
    pub const fn ttsl1(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_ttsl1(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn trgtbusy1(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Macaddress32high(pub u32);

impl Macaddress32high {
    pub const fn addrhi(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_addrhi(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn ae(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ae(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Busmode(pub u32);

impl Busmode {
    pub const fn da(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_da(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dsl(self) -> u32 { get(self.0, 2, 5) }
    pub const fn set_dsl(&mut self, value: u32) { set(&mut self.0, 2, 5, value) }
    pub const fn atds(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_atds(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn pbl(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_pbl(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn pr(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_pr(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn fb(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_fb(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rpbl(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_rpbl(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn usp(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_usp(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn pblx8(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_pblx8(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn aal(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_aal(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn mb(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_mb(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn txpr(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_txpr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn prwg(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_prwg(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn rib(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rib(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Transmitpolldemand(pub u32);

impl Transmitpolldemand {
    pub const fn tpd(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Receivepolldemand(pub u32);

impl Receivepolldemand {
    pub const fn rpd(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Receivedescriptorlistaddress(pub u32);

impl Receivedescriptorlistaddress {
    pub const fn rdesla(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdesla(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Transmitdescriptorlistaddress(pub u32);

impl Transmitdescriptorlistaddress {
    pub const fn tdesla(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tdesla(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn ti(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ti(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tps(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tps(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tjt(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tjt(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ovf(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ovf(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn unf(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_unf(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ri(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ri(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ru(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ru(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rps(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rps(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rwt(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rwt(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn eti(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_eti(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fbi(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fbi(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn eri(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_eri(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ais(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ais(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn nis(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_nis(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rs(self) -> u32 { get(self.0, 17, 3) }
    pub const fn ts(self) -> u32 { get(self.0, 20, 3) }
    pub const fn eb(self) -> u32 { get(self.0, 23, 3) }
    pub const fn gli(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gmi(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpi(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn tti(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn glpii_gtmsi(self) -> bool { get(self.0, 30, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Operationmode(pub u32);

impl Operationmode {
    pub const fn sr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn osf(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_osf(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rtc(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_rtc(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn dgf(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dgf(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn fuf(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_fuf(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fef(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fef(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn efc(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_efc(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rfa(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_rfa(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn rfd(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_rfd(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ttc(self) -> u32 { get(self.0, 14, 3) }
    pub const fn set_ttc(&mut self, value: u32) { set(&mut self.0, 14, 3, value) }
    pub const fn ftf(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn tsf(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_tsf(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn rfd_2(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_rfd_2(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn rfa_2(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rfa_2(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn dff(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_dff(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn rsf(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rsf(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn dt(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_dt(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Interruptenable(pub u32);

impl Interruptenable {
    pub const fn tie(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tie(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tse(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tse(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tue(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tue(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tje(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tje(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ove(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ove(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn une(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_une(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rie(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rie(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rue(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rue(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rse(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rse(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rwe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rwe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ete(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ete(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fbe(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fbe(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ere(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ere(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn aie(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_aie(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn nie(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_nie(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Missedframeandbufferoverflowcounter(pub u32);

impl Missedframeandbufferoverflowcounter {
    pub const fn misfrmcnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_misfrmcnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn miscntovf(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_miscntovf(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ovffrmcnt(self) -> u32 { get(self.0, 17, 11) }
    pub const fn set_ovffrmcnt(&mut self, value: u32) { set(&mut self.0, 17, 11, value) }
    pub const fn ovfcntovf(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ovfcntovf(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Receiveinterruptwatchdogtimer(pub u32);

impl Receiveinterruptwatchdogtimer {
    pub const fn riwt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_riwt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Axibusmode(pub u32);

impl Axibusmode {
    pub const fn undef(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn blen4(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blen4(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blen8(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_blen8(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn blen16(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_blen16(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn blen32(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_blen32(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn blen64(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_blen64(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn blen128(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_blen128(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn blen256(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_blen256(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn axi_aal(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn onekbbe(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_onekbbe(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn rd_osr_lmt(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_rd_osr_lmt(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn wr_osr_lmt(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_wr_osr_lmt(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn lpi_xit_frm(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lpi_xit_frm(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn en_lpi(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_en_lpi(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ahboraxistatus(pub u32);

impl Ahboraxistatus {
    pub const fn axwhsts(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn axirdsts(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Currenthosttransmitdescriptor(pub u32);

impl Currenthosttransmitdescriptor {
    pub const fn curtdesaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Currenthostreceivedescriptor(pub u32);

impl Currenthostreceivedescriptor {
    pub const fn currdesaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Currenthosttransmitbufferaddress(pub u32);

impl Currenthosttransmitbufferaddress {
    pub const fn curtbufaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Currenthostreceivebufferaddress(pub u32);

impl Currenthostreceivebufferaddress {
    pub const fn currbufaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hwfeature(pub u32);

impl Hwfeature {
    pub const fn miisel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gmiisel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn hdsel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn exthashen(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn hashsel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn addmacadrsel(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn pcssel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l3l4fltren(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn smasel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn rwksel(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn mgksel(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn mmcsel(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn tsver1sel(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn tsver2sel(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn eeesel(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn avsel(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn txcoesel(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn rxtyp1coe(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn rxtyp2coe(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn rxfifosize(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn rxchcnt(self) -> u32 { get(self.0, 20, 2) }
    pub const fn txchcnt(self) -> u32 { get(self.0, 22, 2) }
    pub const fn enhdessel(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn inttsen(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn flexippsen(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn savlanins(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn actphyif(self) -> u32 { get(self.0, 28, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channel1busmode(pub u32);

impl Channel1busmode {
    pub const fn ch1_swr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch1_da(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1_da(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch1_dsl(self) -> u32 { get(self.0, 2, 5) }
    pub const fn set_ch1_dsl(&mut self, value: u32) { set(&mut self.0, 2, 5, value) }
    pub const fn ch1_atds(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch1_atds(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch1_pbl(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_ch1_pbl(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn ch1_pr(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ch1_pr(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ch1_fb(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch1_fb(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch1_rpbl(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_ch1_rpbl(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn ch1_usp(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch1_usp(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch1_pblx8(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch1_pblx8(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch1_aal(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch1_aal(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch1_mb(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch1_mb(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ch1_txpr(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch1_txpr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch1_prwg(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_ch1_prwg(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn ch1_rib(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ch1_rib(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channeltransmitpolldemand(pub u32);

impl Channeltransmitpolldemand {
    pub const fn ch_tpd(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelreceivepolldemand(pub u32);

impl Channelreceivepolldemand {
    pub const fn ch_rpd(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelreceivedescriptorlistaddress(pub u32);

impl Channelreceivedescriptorlistaddress {
    pub const fn ch_rdesla(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_rdesla(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channeltransmitdescriptorlistaddress(pub u32);

impl Channeltransmitdescriptorlistaddress {
    pub const fn ch_tdesla(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_tdesla(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelstatus(pub u32);

impl Channelstatus {
    pub const fn ch_ti(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_ti(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_tps(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_tps(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_tu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_tu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch_tjt(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_tjt(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_ovf(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_ovf(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_unf(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch_unf(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch_ri(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_ri(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_ru(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch_ru(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch_rps(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch_rps(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch_rwt(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch_rwt(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch_eti(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch_eti(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch_fbi(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch_fbi(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch_eri(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch_eri(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch_ais(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch_ais(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch_nis(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_nis(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch_rs(self) -> u32 { get(self.0, 17, 3) }
    pub const fn ch_ts(self) -> u32 { get(self.0, 20, 3) }
    pub const fn ch_eb(self) -> u32 { get(self.0, 23, 3) }
    pub const fn ch_gli(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn ch_gmi(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn ch_gpi(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn ch_tti(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn ch_glpii_gtmsi(self) -> bool { get(self.0, 30, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channel1operationmode(pub u32);

impl Channel1operationmode {
    pub const fn ch1_sr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1_sr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch1_osf(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch1_osf(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch1_rtc(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_ch1_rtc(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn ch1_dgf(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch1_dgf(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch1_fuf(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch1_fuf(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch1_fef(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch1_fef(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch1_efc(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch1_efc(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch1_rfa(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_ch1_rfa(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn ch1_rfd(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_ch1_rfd(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn ch1_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch1_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch1_ttc(self) -> u32 { get(self.0, 14, 3) }
    pub const fn set_ch1_ttc(&mut self, value: u32) { set(&mut self.0, 14, 3, value) }
    pub const fn ch1_ftf(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn ch1_tsf(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch1_tsf(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch1_rfd_2(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ch1_rfd_2(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ch1_rfa_2(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch1_rfa_2(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch1_dff(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch1_dff(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch1_rsf(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch1_rsf(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch1_dt(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch1_dt(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelinterruptenable(pub u32);

impl Channelinterruptenable {
    pub const fn ch_tie(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_tie(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_tse(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_tse(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_tue(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_tue(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch_tje(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_tje(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_ove(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_ove(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_une(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch_une(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch_rie(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_rie(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_rue(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch_rue(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch_rse(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch_rse(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch_rwe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch_rwe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch_ete(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch_ete(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch_fbe(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch_fbe(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch_ere(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch_ere(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch_aie(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch_aie(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch_nie(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_nie(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelmissedframeandbufferoverflowcounter(pub u32);

impl Channelmissedframeandbufferoverflowcounter {
    pub const fn ch_misfrmcnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ch_misfrmcnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn ch_miscntovf(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_miscntovf(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch_ovffrmcnt(self) -> u32 { get(self.0, 17, 11) }
    pub const fn set_ch_ovffrmcnt(&mut self, value: u32) { set(&mut self.0, 17, 11, value) }
    pub const fn ch_ovfcntovf(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ch_ovfcntovf(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelreceiveinterruptwatchdogtimer(pub u32);

impl Channelreceiveinterruptwatchdogtimer {
    pub const fn ch_riwt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ch_riwt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channel1slotfunctioncontrolandstatus(pub u32);

impl Channel1slotfunctioncontrolandstatus {
    pub const fn esc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_esc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn asc(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_asc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rsn(self) -> u32 { get(self.0, 16, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelcurrenthosttransmitdescriptor(pub u32);

impl Channelcurrenthosttransmitdescriptor {
    pub const fn ch_curtdesaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelcurrenthostreceivedescriptor(pub u32);

impl Channelcurrenthostreceivedescriptor {
    pub const fn ch_currdesaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelcurrenthosttransmitbufferaddress(pub u32);

impl Channelcurrenthosttransmitbufferaddress {
    pub const fn ch_curtbufaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelcurrenthostreceivebufferaddress(pub u32);

impl Channelcurrenthostreceivebufferaddress {
    pub const fn ch_currbufaptr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelcbscontrol(pub u32);

impl Channelcbscontrol {
    pub const fn ch_cbsd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_cbsd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_cc(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_cc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_slc(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_ch_slc(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn ch_abpssie(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch_abpssie(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelcbsstatus(pub u32);

impl Channelcbsstatus {
    pub const fn ch_abs(self) -> u32 { get(self.0, 0, 17) }
    pub const fn ch_absu(self) -> bool { get(self.0, 17, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelidleslopecredit(pub u32);

impl Channelidleslopecredit {
    pub const fn ch_isc(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_ch_isc(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelsendslopecredit(pub u32);

impl Channelsendslopecredit {
    pub const fn ch_ssc(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_ch_ssc(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channelhicredit(pub u32);

impl Channelhicredit {
    pub const fn ch_hc(self) -> u32 { get(self.0, 0, 29) }
    pub const fn set_ch_hc(&mut self, value: u32) { set(&mut self.0, 0, 29, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channellocredit(pub u32);

impl Channellocredit {
    pub const fn ch_lc(self) -> u32 { get(self.0, 0, 29) }
    pub const fn set_ch_lc(&mut self, value: u32) { set(&mut self.0, 0, 29, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channel2busmode(pub u32);

impl Channel2busmode {
    pub const fn ch2_swr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch2_swr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch2_da(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch2_da(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2_dsl(self) -> u32 { get(self.0, 2, 5) }
    pub const fn set_ch2_dsl(&mut self, value: u32) { set(&mut self.0, 2, 5, value) }
    pub const fn ch2_atds(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch2_atds(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch2_pbl(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_ch2_pbl(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn ch2_pr(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ch2_pr(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ch2_fb(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch2_fb(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch2_rpbl(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_ch2_rpbl(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn ch2_usp(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch2_usp(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch2_pblx8(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch2_pblx8(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch2_aal(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch2_aal(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch2_mb(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch2_mb(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ch2_txpr(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch2_txpr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch2_prwg(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_ch2_prwg(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn ch2_rib(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ch2_rib(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Channel2operationmode(pub u32);

impl Channel2operationmode {
    pub const fn ch2_sr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch2_sr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2_osf(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2_osf(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch2_rtc(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_ch2_rtc(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn ch2_dgf(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch2_dgf(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch2_fuf(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch2_fuf(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch2_fef(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch2_fef(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch2_efc(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch2_efc(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch2_rfa(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_ch2_rfa(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn ch2_rfd(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_ch2_rfd(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn ch2_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch2_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch2_ttc(self) -> u32 { get(self.0, 14, 3) }
    pub const fn set_ch2_ttc(&mut self, value: u32) { set(&mut self.0, 14, 3, value) }
    pub const fn ch2_ftf(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ch2_ftf(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ch2_tsf(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch2_tsf(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch2_rfd_2(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ch2_rfd_2(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ch2_rfa_2(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch2_rfa_2(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch2_dff(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch2_dff(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch2_rsf(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch2_rsf(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch2_dt(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch2_dt(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}
