/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The messages of the RPCs of esp-hosted 2.12, generated from the names and
 * numbers of esp_hosted_rpc.proto in its repository.
 */

use super::pb;
use alloc::boxed::Box;
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcWifiBw(pub i32);

#[allow(non_upper_case_globals)]
impl RpcWifiBw {
    pub const BW_Invalid: Self = Self(0);
    pub const HT20: Self = Self(1);
    pub const HT40: Self = Self(2);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcWifiPowerSave(pub i32);

#[allow(non_upper_case_globals)]
impl RpcWifiPowerSave {
    pub const PS_Invalid: Self = Self(0);
    pub const MIN_MODEM: Self = Self(1);
    pub const MAX_MODEM: Self = Self(2);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcWifiSecProt(pub i32);

#[allow(non_upper_case_globals)]
impl RpcWifiSecProt {
    pub const Open: Self = Self(0);
    pub const WEP: Self = Self(1);
    pub const WPA_PSK: Self = Self(2);
    pub const WPA2_PSK: Self = Self(3);
    pub const WPA_WPA2_PSK: Self = Self(4);
    pub const WPA2_ENTERPRISE: Self = Self(5);
    pub const WPA3_PSK: Self = Self(6);
    pub const WPA2_WPA3_PSK: Self = Self(7);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcStatus(pub i32);

#[allow(non_upper_case_globals)]
impl RpcStatus {
    pub const Connected: Self = Self(0);
    pub const Not_Connected: Self = Self(1);
    pub const No_AP_Found: Self = Self(2);
    pub const Connection_Fail: Self = Self(3);
    pub const Invalid_Argument: Self = Self(4);
    pub const Out_Of_Range: Self = Self(5);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcCmd(pub i32);

#[allow(non_upper_case_globals)]
impl RpcCmd {
    pub const Invalid: Self = Self(0);
    pub const Get: Self = Self(1);
    pub const Set: Self = Self(2);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcType(pub i32);

#[allow(non_upper_case_globals)]
impl RpcType {
    pub const MsgType_Invalid: Self = Self(0);
    pub const Req: Self = Self(1);
    pub const Resp: Self = Self(2);
    pub const Event: Self = Self(3);
    pub const MsgType_Max: Self = Self(4);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcFeature(pub i32);

#[allow(non_upper_case_globals)]
impl RpcFeature {
    pub const Feature_None: Self = Self(0);
    pub const Feature_Bluetooth: Self = Self(1);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcFeatureCommand(pub i32);

#[allow(non_upper_case_globals)]
impl RpcFeatureCommand {
    pub const Feature_Command_None: Self = Self(0);
    pub const Feature_Command_BT_Init: Self = Self(1);
    pub const Feature_Command_BT_Deinit: Self = Self(2);
    pub const Feature_Command_BT_Enable: Self = Self(3);
    pub const Feature_Command_BT_Disable: Self = Self(4);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcFeatureOption(pub i32);

#[allow(non_upper_case_globals)]
impl RpcFeatureOption {
    pub const Feature_Option_None: Self = Self(0);
    pub const Feature_Option_BT_Deinit_Release_Memory: Self = Self(1);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcId(pub i32);

#[allow(non_upper_case_globals)]
impl RpcId {
    pub const MsgId_Invalid: Self = Self(0);
    pub const Req_Base: Self = Self(256);
    pub const Req_GetMACAddress: Self = Self(257);
    pub const Req_SetMacAddress: Self = Self(258);
    pub const Req_GetWifiMode: Self = Self(259);
    pub const Req_SetWifiMode: Self = Self(260);
    pub const Req_SuppDppInit: Self = Self(261);
    pub const Req_SuppDppDeinit: Self = Self(262);
    pub const Req_SuppDppBootstrapGen: Self = Self(263);
    pub const Req_SuppDppStartListen: Self = Self(264);
    pub const Req_SuppDppStopListen: Self = Self(265);
    pub const Req_OTAActivate: Self = Self(266);
    pub const Req_AppGetDesc: Self = Self(267);
    pub const Req_MemMonitor: Self = Self(268);
    pub const Req_WifiScanParams: Self = Self(269);
    pub const Req_WifiSetPs: Self = Self(270);
    pub const Req_WifiGetPs: Self = Self(271);
    pub const Req_OTABegin: Self = Self(272);
    pub const Req_OTAWrite: Self = Self(273);
    pub const Req_OTAEnd: Self = Self(274);
    pub const Req_WifiSetMaxTxPower: Self = Self(275);
    pub const Req_WifiGetMaxTxPower: Self = Self(276);
    pub const Req_ConfigHeartbeat: Self = Self(277);
    pub const Req_WifiInit: Self = Self(278);
    pub const Req_WifiDeinit: Self = Self(279);
    pub const Req_WifiStart: Self = Self(280);
    pub const Req_WifiStop: Self = Self(281);
    pub const Req_WifiConnect: Self = Self(282);
    pub const Req_WifiDisconnect: Self = Self(283);
    pub const Req_WifiSetConfig: Self = Self(284);
    pub const Req_WifiGetConfig: Self = Self(285);
    pub const Req_WifiScanStart: Self = Self(286);
    pub const Req_WifiScanStop: Self = Self(287);
    pub const Req_WifiScanGetApNum: Self = Self(288);
    pub const Req_WifiScanGetApRecords: Self = Self(289);
    pub const Req_WifiClearApList: Self = Self(290);
    pub const Req_WifiRestore: Self = Self(291);
    pub const Req_WifiClearFastConnect: Self = Self(292);
    pub const Req_WifiDeauthSta: Self = Self(293);
    pub const Req_WifiStaGetApInfo: Self = Self(294);
    pub const Req_WifiSetProtocol: Self = Self(297);
    pub const Req_WifiGetProtocol: Self = Self(298);
    pub const Req_WifiSetBandwidth: Self = Self(299);
    pub const Req_WifiGetBandwidth: Self = Self(300);
    pub const Req_WifiSetChannel: Self = Self(301);
    pub const Req_WifiGetChannel: Self = Self(302);
    pub const Req_WifiSetCountry: Self = Self(303);
    pub const Req_WifiGetCountry: Self = Self(304);
    pub const Req_WifiSetPromiscuous: Self = Self(305);
    pub const Req_WifiGetPromiscuous: Self = Self(306);
    pub const Req_WifiSetPromiscuousFilter: Self = Self(307);
    pub const Req_WifiGetPromiscuousFilter: Self = Self(308);
    pub const Req_WifiSetPromiscuousCtrlFilter: Self = Self(309);
    pub const Req_WifiGetPromiscuousCtrlFilter: Self = Self(310);
    pub const Req_WifiApGetStaList: Self = Self(311);
    pub const Req_WifiApGetStaAid: Self = Self(312);
    pub const Req_WifiSetStorage: Self = Self(313);
    pub const Req_WifiSetVendorIe: Self = Self(314);
    pub const Req_WifiSetEventMask: Self = Self(315);
    pub const Req_WifiGetEventMask: Self = Self(316);
    pub const Req_Wifi80211Tx: Self = Self(317);
    pub const Req_WifiSetCsiConfig: Self = Self(318);
    pub const Req_WifiSetCsi: Self = Self(319);
    pub const Req_WifiSetAntGpio: Self = Self(320);
    pub const Req_WifiGetAntGpio: Self = Self(321);
    pub const Req_WifiSetAnt: Self = Self(322);
    pub const Req_WifiGetAnt: Self = Self(323);
    pub const Req_WifiGetTsfTime: Self = Self(324);
    pub const Req_WifiSetInactiveTime: Self = Self(325);
    pub const Req_WifiGetInactiveTime: Self = Self(326);
    pub const Req_WifiStatisDump: Self = Self(327);
    pub const Req_WifiSetRssiThreshold: Self = Self(328);
    pub const Req_WifiFtmInitiateSession: Self = Self(329);
    pub const Req_WifiFtmEndSession: Self = Self(330);
    pub const Req_WifiFtmRespSetOffset: Self = Self(331);
    pub const Req_WifiConfig11bRate: Self = Self(332);
    pub const Req_WifiConnectionlessModuleSetWakeInterval: Self = Self(333);
    pub const Req_WifiSetCountryCode: Self = Self(334);
    pub const Req_WifiGetCountryCode: Self = Self(335);
    pub const Req_WifiConfig80211TxRate: Self = Self(336);
    pub const Req_WifiDisablePmfConfig: Self = Self(337);
    pub const Req_WifiStaGetAid: Self = Self(338);
    pub const Req_WifiStaGetNegotiatedPhymode: Self = Self(339);
    pub const Req_WifiSetDynamicCs: Self = Self(340);
    pub const Req_WifiStaGetRssi: Self = Self(341);
    pub const Req_WifiSetProtocols: Self = Self(342);
    pub const Req_WifiGetProtocols: Self = Self(343);
    pub const Req_WifiSetBandwidths: Self = Self(344);
    pub const Req_WifiGetBandwidths: Self = Self(345);
    pub const Req_WifiSetBand: Self = Self(346);
    pub const Req_WifiGetBand: Self = Self(347);
    pub const Req_WifiSetBandMode: Self = Self(348);
    pub const Req_WifiGetBandMode: Self = Self(349);
    pub const Req_GetCoprocessorFwVersion: Self = Self(350);
    pub const Req_WifiScanGetApRecord: Self = Self(351);
    pub const Req_SetDhcpDnsStatus: Self = Self(352);
    pub const Req_GetDhcpDnsStatus: Self = Self(353);
    pub const Req_WifiStaTwtConfig: Self = Self(354);
    pub const Req_WifiStaItwtSetup: Self = Self(355);
    pub const Req_WifiStaItwtTeardown: Self = Self(356);
    pub const Req_WifiStaItwtSuspend: Self = Self(357);
    pub const Req_WifiStaItwtGetFlowIdStatus: Self = Self(358);
    pub const Req_WifiStaItwtSendProbeReq: Self = Self(359);
    pub const Req_WifiStaItwtSetTargetWakeTimeOffset: Self = Self(360);
    pub const Req_WifiStaEnterpriseEnable: Self = Self(361);
    pub const Req_WifiStaEnterpriseDisable: Self = Self(362);
    pub const Req_EapSetIdentity: Self = Self(363);
    pub const Req_EapClearIdentity: Self = Self(364);
    pub const Req_EapSetUsername: Self = Self(365);
    pub const Req_EapClearUsername: Self = Self(366);
    pub const Req_EapSetPassword: Self = Self(367);
    pub const Req_EapClearPassword: Self = Self(368);
    pub const Req_EapSetNewPassword: Self = Self(369);
    pub const Req_EapClearNewPassword: Self = Self(370);
    pub const Req_EapSetCaCert: Self = Self(371);
    pub const Req_EapClearCaCert: Self = Self(372);
    pub const Req_EapSetCertificateAndKey: Self = Self(373);
    pub const Req_EapClearCertificateAndKey: Self = Self(374);
    pub const Req_EapGetDisableTimeCheck: Self = Self(375);
    pub const Req_EapSetTtlsPhase2Method: Self = Self(376);
    pub const Req_EapSetSuitebCertification: Self = Self(377);
    pub const Req_EapSetPacFile: Self = Self(378);
    pub const Req_EapSetFastParams: Self = Self(379);
    pub const Req_EapUseDefaultCertBundle: Self = Self(380);
    pub const Req_WifiSetOkcSupport: Self = Self(381);
    pub const Req_EapSetDomainName: Self = Self(382);
    pub const Req_EapSetDisableTimeCheck: Self = Self(383);
    pub const Req_EapSetEapMethods: Self = Self(384);
    pub const Req_IfaceMacAddrSetGet: Self = Self(385);
    pub const Req_IfaceMacAddrLenGet: Self = Self(386);
    pub const Req_FeatureControl: Self = Self(387);
    pub const Req_CustomRpc: Self = Self(388);
    pub const Req_GpioConfig: Self = Self(389);
    pub const Req_GpioResetPin: Self = Self(390);
    pub const Req_GpioSetLevel: Self = Self(391);
    pub const Req_GpioGetLevel: Self = Self(392);
    pub const Req_GpioSetDirection: Self = Self(393);
    pub const Req_GpioInputEnable: Self = Self(394);
    pub const Req_GpioSetPullMode: Self = Self(395);
    pub const Req_ExtCoex: Self = Self(396);
    pub const Req_Max: Self = Self(397);
    pub const Resp_Base: Self = Self(512);
    pub const Resp_GetMACAddress: Self = Self(513);
    pub const Resp_SetMacAddress: Self = Self(514);
    pub const Resp_GetWifiMode: Self = Self(515);
    pub const Resp_SetWifiMode: Self = Self(516);
    pub const Resp_SuppDppInit: Self = Self(517);
    pub const Resp_SuppDppDeinit: Self = Self(518);
    pub const Resp_SuppDppBootstrapGen: Self = Self(519);
    pub const Resp_SuppDppStartListen: Self = Self(520);
    pub const Resp_SuppDppStopListen: Self = Self(521);
    pub const Resp_OTAActivate: Self = Self(522);
    pub const Resp_AppGetDesc: Self = Self(523);
    pub const Resp_MemMonitor: Self = Self(524);
    pub const Resp_WifiScanParams: Self = Self(525);
    pub const Resp_WifiSetPs: Self = Self(526);
    pub const Resp_WifiGetPs: Self = Self(527);
    pub const Resp_OTABegin: Self = Self(528);
    pub const Resp_OTAWrite: Self = Self(529);
    pub const Resp_OTAEnd: Self = Self(530);
    pub const Resp_WifiSetMaxTxPower: Self = Self(531);
    pub const Resp_WifiGetMaxTxPower: Self = Self(532);
    pub const Resp_ConfigHeartbeat: Self = Self(533);
    pub const Resp_WifiInit: Self = Self(534);
    pub const Resp_WifiDeinit: Self = Self(535);
    pub const Resp_WifiStart: Self = Self(536);
    pub const Resp_WifiStop: Self = Self(537);
    pub const Resp_WifiConnect: Self = Self(538);
    pub const Resp_WifiDisconnect: Self = Self(539);
    pub const Resp_WifiSetConfig: Self = Self(540);
    pub const Resp_WifiGetConfig: Self = Self(541);
    pub const Resp_WifiScanStart: Self = Self(542);
    pub const Resp_WifiScanStop: Self = Self(543);
    pub const Resp_WifiScanGetApNum: Self = Self(544);
    pub const Resp_WifiScanGetApRecords: Self = Self(545);
    pub const Resp_WifiClearApList: Self = Self(546);
    pub const Resp_WifiRestore: Self = Self(547);
    pub const Resp_WifiClearFastConnect: Self = Self(548);
    pub const Resp_WifiDeauthSta: Self = Self(549);
    pub const Resp_WifiStaGetApInfo: Self = Self(550);
    pub const Resp_WifiSetProtocol: Self = Self(553);
    pub const Resp_WifiGetProtocol: Self = Self(554);
    pub const Resp_WifiSetBandwidth: Self = Self(555);
    pub const Resp_WifiGetBandwidth: Self = Self(556);
    pub const Resp_WifiSetChannel: Self = Self(557);
    pub const Resp_WifiGetChannel: Self = Self(558);
    pub const Resp_WifiSetCountry: Self = Self(559);
    pub const Resp_WifiGetCountry: Self = Self(560);
    pub const Resp_WifiSetPromiscuous: Self = Self(561);
    pub const Resp_WifiGetPromiscuous: Self = Self(562);
    pub const Resp_WifiSetPromiscuousFilter: Self = Self(563);
    pub const Resp_WifiGetPromiscuousFilter: Self = Self(564);
    pub const Resp_WifiSetPromiscuousCtrlFilter: Self = Self(565);
    pub const Resp_WifiGetPromiscuousCtrlFilter: Self = Self(566);
    pub const Resp_WifiApGetStaList: Self = Self(567);
    pub const Resp_WifiApGetStaAid: Self = Self(568);
    pub const Resp_WifiSetStorage: Self = Self(569);
    pub const Resp_WifiSetVendorIe: Self = Self(570);
    pub const Resp_WifiSetEventMask: Self = Self(571);
    pub const Resp_WifiGetEventMask: Self = Self(572);
    pub const Resp_Wifi80211Tx: Self = Self(573);
    pub const Resp_WifiSetCsiConfig: Self = Self(574);
    pub const Resp_WifiSetCsi: Self = Self(575);
    pub const Resp_WifiSetAntGpio: Self = Self(576);
    pub const Resp_WifiGetAntGpio: Self = Self(577);
    pub const Resp_WifiSetAnt: Self = Self(578);
    pub const Resp_WifiGetAnt: Self = Self(579);
    pub const Resp_WifiGetTsfTime: Self = Self(580);
    pub const Resp_WifiSetInactiveTime: Self = Self(581);
    pub const Resp_WifiGetInactiveTime: Self = Self(582);
    pub const Resp_WifiStatisDump: Self = Self(583);
    pub const Resp_WifiSetRssiThreshold: Self = Self(584);
    pub const Resp_WifiFtmInitiateSession: Self = Self(585);
    pub const Resp_WifiFtmEndSession: Self = Self(586);
    pub const Resp_WifiFtmRespSetOffset: Self = Self(587);
    pub const Resp_WifiConfig11bRate: Self = Self(588);
    pub const Resp_WifiConnectionlessModuleSetWakeInterval: Self = Self(589);
    pub const Resp_WifiSetCountryCode: Self = Self(590);
    pub const Resp_WifiGetCountryCode: Self = Self(591);
    pub const Resp_WifiConfig80211TxRate: Self = Self(592);
    pub const Resp_WifiDisablePmfConfig: Self = Self(593);
    pub const Resp_WifiStaGetAid: Self = Self(594);
    pub const Resp_WifiStaGetNegotiatedPhymode: Self = Self(595);
    pub const Resp_WifiSetDynamicCs: Self = Self(596);
    pub const Resp_WifiStaGetRssi: Self = Self(597);
    pub const Resp_WifiSetProtocols: Self = Self(598);
    pub const Resp_WifiGetProtocols: Self = Self(599);
    pub const Resp_WifiSetBandwidths: Self = Self(600);
    pub const Resp_WifiGetBandwidths: Self = Self(601);
    pub const Resp_WifiSetBand: Self = Self(602);
    pub const Resp_WifiGetBand: Self = Self(603);
    pub const Resp_WifiSetBandMode: Self = Self(604);
    pub const Resp_WifiGetBandMode: Self = Self(605);
    pub const Resp_GetCoprocessorFwVersion: Self = Self(606);
    pub const Resp_WifiScanGetApRecord: Self = Self(607);
    pub const Resp_SetDhcpDnsStatus: Self = Self(608);
    pub const Resp_GetDhcpDnsStatus: Self = Self(609);
    pub const Resp_WifiStaTwtConfig: Self = Self(610);
    pub const Resp_WifiStaItwtSetup: Self = Self(611);
    pub const Resp_WifiStaItwtTeardown: Self = Self(612);
    pub const Resp_WifiStaItwtSuspend: Self = Self(613);
    pub const Resp_WifiStaItwtGetFlowIdStatus: Self = Self(614);
    pub const Resp_WifiStaItwtSendProbeReq: Self = Self(615);
    pub const Resp_WifiStaItwtSetTargetWakeTimeOffset: Self = Self(616);
    pub const Resp_WifiStaEnterpriseEnable: Self = Self(617);
    pub const Resp_WifiStaEnterpriseDisable: Self = Self(618);
    pub const Resp_EapSetIdentity: Self = Self(619);
    pub const Resp_EapClearIdentity: Self = Self(620);
    pub const Resp_EapSetUsername: Self = Self(621);
    pub const Resp_EapClearUsername: Self = Self(622);
    pub const Resp_EapSetPassword: Self = Self(623);
    pub const Resp_EapClearPassword: Self = Self(624);
    pub const Resp_EapSetNewPassword: Self = Self(625);
    pub const Resp_EapClearNewPassword: Self = Self(626);
    pub const Resp_EapSetCaCert: Self = Self(627);
    pub const Resp_EapClearCaCert: Self = Self(628);
    pub const Resp_EapSetCertificateAndKey: Self = Self(629);
    pub const Resp_EapClearCertificateAndKey: Self = Self(630);
    pub const Resp_EapGetDisableTimeCheck: Self = Self(631);
    pub const Resp_EapSetTtlsPhase2Method: Self = Self(632);
    pub const Resp_EapSetSuitebCertification: Self = Self(633);
    pub const Resp_EapSetPacFile: Self = Self(634);
    pub const Resp_EapSetFastParams: Self = Self(635);
    pub const Resp_EapUseDefaultCertBundle: Self = Self(636);
    pub const Resp_WifiSetOkcSupport: Self = Self(637);
    pub const Resp_EapSetDomainName: Self = Self(638);
    pub const Resp_EapSetDisableTimeCheck: Self = Self(639);
    pub const Resp_EapSetEapMethods: Self = Self(640);
    pub const Resp_IfaceMacAddrSetGet: Self = Self(641);
    pub const Resp_IfaceMacAddrLenGet: Self = Self(642);
    pub const Resp_FeatureControl: Self = Self(643);
    pub const Resp_CustomRpc: Self = Self(644);
    pub const Resp_GpioConfig: Self = Self(645);
    pub const Resp_GpioResetPin: Self = Self(646);
    pub const Resp_GpioSetLevel: Self = Self(647);
    pub const Resp_GpioGetLevel: Self = Self(648);
    pub const Resp_GpioSetDirection: Self = Self(649);
    pub const Resp_GpioInputEnable: Self = Self(650);
    pub const Resp_GpioSetPullMode: Self = Self(651);
    pub const Resp_ExtCoex: Self = Self(652);
    pub const Resp_Max: Self = Self(653);
    pub const Event_Base: Self = Self(768);
    pub const Event_ESPInit: Self = Self(769);
    pub const Event_Heartbeat: Self = Self(770);
    pub const Event_AP_StaConnected: Self = Self(771);
    pub const Event_AP_StaDisconnected: Self = Self(772);
    pub const Event_WifiEventNoArgs: Self = Self(773);
    pub const Event_StaScanDone: Self = Self(774);
    pub const Event_StaConnected: Self = Self(775);
    pub const Event_StaDisconnected: Self = Self(776);
    pub const Event_DhcpDnsStatus: Self = Self(777);
    pub const Event_StaItwtSetup: Self = Self(778);
    pub const Event_StaItwtTeardown: Self = Self(779);
    pub const Event_StaItwtSuspend: Self = Self(780);
    pub const Event_StaItwtProbe: Self = Self(781);
    pub const Event_SuppDppUriReady: Self = Self(782);
    pub const Event_SuppDppCfgRecvd: Self = Self(783);
    pub const Event_SuppDppFail: Self = Self(784);
    pub const Event_WifiDppUriReady: Self = Self(785);
    pub const Event_WifiDppCfgRecvd: Self = Self(786);
    pub const Event_WifiDppFail: Self = Self(787);
    pub const Event_CustomRpc: Self = Self(788);
    pub const Event_MemMonitor: Self = Self(789);
    pub const Event_Max: Self = Self(790);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcGpioMode(pub i32);

#[allow(non_upper_case_globals)]
impl RpcGpioMode {
    pub const GPIO_MODE_DISABLE: Self = Self(0);
    pub const GPIO_MODE_INPUT: Self = Self(1);
    pub const GPIO_MODE_OUTPUT: Self = Self(2);
    pub const GPIO_MODE_INPUT_OUTPUT: Self = Self(3);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcGpioPullMode(pub i32);

#[allow(non_upper_case_globals)]
impl RpcGpioPullMode {
    pub const GPIO_PULL_NONE: Self = Self(0);
    pub const GPIO_PULL_UP: Self = Self(1);
    pub const GPIO_PULL_DOWN: Self = Self(2);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcMemMonitorConfig(pub i32);

#[allow(non_upper_case_globals)]
impl RpcMemMonitorConfig {
    pub const MEMMONITOR_NO_CHANGE: Self = Self(0);
    pub const MEMMONITOR_DISABLE: Self = Self(1);
    pub const MEMMONITOR_ENABLE: Self = Self(2);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct RpcExtCoexCmd(pub i32);

#[allow(non_upper_case_globals)]
impl RpcExtCoexCmd {
    pub const SetGpioPin: Self = Self(0);
    pub const Disable: Self = Self(1);
    pub const SetWorkMode: Self = Self(2);
    pub const SetGrantDelay: Self = Self(3);
    pub const SetValidateHigh: Self = Self(4);
}

#[derive(Clone, Default, Debug)]
pub struct WifiInitConfig {
    pub static_rx_buf_num: i32,
    pub dynamic_rx_buf_num: i32,
    pub tx_buf_type: i32,
    pub static_tx_buf_num: i32,
    pub dynamic_tx_buf_num: i32,
    pub cache_tx_buf_num: i32,
    pub csi_enable: i32,
    pub ampdu_rx_enable: i32,
    pub ampdu_tx_enable: i32,
    pub amsdu_tx_enable: i32,
    pub nvs_enable: i32,
    pub nano_enable: i32,
    pub rx_ba_win: i32,
    pub wifi_task_core_id: i32,
    pub beacon_max_len: i32,
    pub mgmt_sbuf_num: i32,
    pub feature_caps: u64,
    pub sta_disconnected_pm: bool,
    pub espnow_max_encrypt_num: i32,
    pub magic: i32,
    pub rx_mgmt_buf_type: i32,
    pub rx_mgmt_buf_num: i32,
    pub tx_hetb_queue_num: i32,
    pub dump_hesigb_enable: i32,
}

impl pb::Encode for WifiInitConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.static_rx_buf_num != 0 { n += pb::len_varint(1, self.static_rx_buf_num as i64 as u64); }
        if self.dynamic_rx_buf_num != 0 { n += pb::len_varint(2, self.dynamic_rx_buf_num as i64 as u64); }
        if self.tx_buf_type != 0 { n += pb::len_varint(3, self.tx_buf_type as i64 as u64); }
        if self.static_tx_buf_num != 0 { n += pb::len_varint(4, self.static_tx_buf_num as i64 as u64); }
        if self.dynamic_tx_buf_num != 0 { n += pb::len_varint(5, self.dynamic_tx_buf_num as i64 as u64); }
        if self.cache_tx_buf_num != 0 { n += pb::len_varint(6, self.cache_tx_buf_num as i64 as u64); }
        if self.csi_enable != 0 { n += pb::len_varint(7, self.csi_enable as i64 as u64); }
        if self.ampdu_rx_enable != 0 { n += pb::len_varint(8, self.ampdu_rx_enable as i64 as u64); }
        if self.ampdu_tx_enable != 0 { n += pb::len_varint(9, self.ampdu_tx_enable as i64 as u64); }
        if self.amsdu_tx_enable != 0 { n += pb::len_varint(10, self.amsdu_tx_enable as i64 as u64); }
        if self.nvs_enable != 0 { n += pb::len_varint(11, self.nvs_enable as i64 as u64); }
        if self.nano_enable != 0 { n += pb::len_varint(12, self.nano_enable as i64 as u64); }
        if self.rx_ba_win != 0 { n += pb::len_varint(13, self.rx_ba_win as i64 as u64); }
        if self.wifi_task_core_id != 0 { n += pb::len_varint(14, self.wifi_task_core_id as i64 as u64); }
        if self.beacon_max_len != 0 { n += pb::len_varint(15, self.beacon_max_len as i64 as u64); }
        if self.mgmt_sbuf_num != 0 { n += pb::len_varint(16, self.mgmt_sbuf_num as i64 as u64); }
        if self.feature_caps != 0 { n += pb::len_varint(17, self.feature_caps); }
        if self.sta_disconnected_pm { n += pb::len_varint(18, u64::from(self.sta_disconnected_pm)); }
        if self.espnow_max_encrypt_num != 0 { n += pb::len_varint(19, self.espnow_max_encrypt_num as i64 as u64); }
        if self.magic != 0 { n += pb::len_varint(20, self.magic as i64 as u64); }
        if self.rx_mgmt_buf_type != 0 { n += pb::len_varint(21, self.rx_mgmt_buf_type as i64 as u64); }
        if self.rx_mgmt_buf_num != 0 { n += pb::len_varint(22, self.rx_mgmt_buf_num as i64 as u64); }
        if self.tx_hetb_queue_num != 0 { n += pb::len_varint(23, self.tx_hetb_queue_num as i64 as u64); }
        if self.dump_hesigb_enable != 0 { n += pb::len_varint(24, self.dump_hesigb_enable as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.static_rx_buf_num != 0 { w.varint(1, self.static_rx_buf_num as i64 as u64); }
        if self.dynamic_rx_buf_num != 0 { w.varint(2, self.dynamic_rx_buf_num as i64 as u64); }
        if self.tx_buf_type != 0 { w.varint(3, self.tx_buf_type as i64 as u64); }
        if self.static_tx_buf_num != 0 { w.varint(4, self.static_tx_buf_num as i64 as u64); }
        if self.dynamic_tx_buf_num != 0 { w.varint(5, self.dynamic_tx_buf_num as i64 as u64); }
        if self.cache_tx_buf_num != 0 { w.varint(6, self.cache_tx_buf_num as i64 as u64); }
        if self.csi_enable != 0 { w.varint(7, self.csi_enable as i64 as u64); }
        if self.ampdu_rx_enable != 0 { w.varint(8, self.ampdu_rx_enable as i64 as u64); }
        if self.ampdu_tx_enable != 0 { w.varint(9, self.ampdu_tx_enable as i64 as u64); }
        if self.amsdu_tx_enable != 0 { w.varint(10, self.amsdu_tx_enable as i64 as u64); }
        if self.nvs_enable != 0 { w.varint(11, self.nvs_enable as i64 as u64); }
        if self.nano_enable != 0 { w.varint(12, self.nano_enable as i64 as u64); }
        if self.rx_ba_win != 0 { w.varint(13, self.rx_ba_win as i64 as u64); }
        if self.wifi_task_core_id != 0 { w.varint(14, self.wifi_task_core_id as i64 as u64); }
        if self.beacon_max_len != 0 { w.varint(15, self.beacon_max_len as i64 as u64); }
        if self.mgmt_sbuf_num != 0 { w.varint(16, self.mgmt_sbuf_num as i64 as u64); }
        if self.feature_caps != 0 { w.varint(17, self.feature_caps); }
        if self.sta_disconnected_pm { w.varint(18, u64::from(self.sta_disconnected_pm)); }
        if self.espnow_max_encrypt_num != 0 { w.varint(19, self.espnow_max_encrypt_num as i64 as u64); }
        if self.magic != 0 { w.varint(20, self.magic as i64 as u64); }
        if self.rx_mgmt_buf_type != 0 { w.varint(21, self.rx_mgmt_buf_type as i64 as u64); }
        if self.rx_mgmt_buf_num != 0 { w.varint(22, self.rx_mgmt_buf_num as i64 as u64); }
        if self.tx_hetb_queue_num != 0 { w.varint(23, self.tx_hetb_queue_num as i64 as u64); }
        if self.dump_hesigb_enable != 0 { w.varint(24, self.dump_hesigb_enable as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiInitConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.static_rx_buf_num = field.int32()?,
            2 => self.dynamic_rx_buf_num = field.int32()?,
            3 => self.tx_buf_type = field.int32()?,
            4 => self.static_tx_buf_num = field.int32()?,
            5 => self.dynamic_tx_buf_num = field.int32()?,
            6 => self.cache_tx_buf_num = field.int32()?,
            7 => self.csi_enable = field.int32()?,
            8 => self.ampdu_rx_enable = field.int32()?,
            9 => self.ampdu_tx_enable = field.int32()?,
            10 => self.amsdu_tx_enable = field.int32()?,
            11 => self.nvs_enable = field.int32()?,
            12 => self.nano_enable = field.int32()?,
            13 => self.rx_ba_win = field.int32()?,
            14 => self.wifi_task_core_id = field.int32()?,
            15 => self.beacon_max_len = field.int32()?,
            16 => self.mgmt_sbuf_num = field.int32()?,
            17 => self.feature_caps = field.uint64()?,
            18 => self.sta_disconnected_pm = field.bool()?,
            19 => self.espnow_max_encrypt_num = field.int32()?,
            20 => self.magic = field.int32()?,
            21 => self.rx_mgmt_buf_type = field.int32()?,
            22 => self.rx_mgmt_buf_num = field.int32()?,
            23 => self.tx_hetb_queue_num = field.int32()?,
            24 => self.dump_hesigb_enable = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiCountry<'a> {
    pub cc: &'a [u8],
    pub schan: u32,
    pub nchan: u32,
    pub max_tx_power: i32,
    pub policy: i32,
}

impl pb::Encode for WifiCountry<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.cc.is_empty() { n += pb::len_bytes(1, self.cc.len()); }
        if self.schan != 0 { n += pb::len_varint(2, u64::from(self.schan)); }
        if self.nchan != 0 { n += pb::len_varint(3, u64::from(self.nchan)); }
        if self.max_tx_power != 0 { n += pb::len_varint(4, self.max_tx_power as i64 as u64); }
        if self.policy != 0 { n += pb::len_varint(5, self.policy as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.cc.is_empty() { w.bytes(1, self.cc); }
        if self.schan != 0 { w.varint(2, u64::from(self.schan)); }
        if self.nchan != 0 { w.varint(3, u64::from(self.nchan)); }
        if self.max_tx_power != 0 { w.varint(4, self.max_tx_power as i64 as u64); }
        if self.policy != 0 { w.varint(5, self.policy as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiCountry<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.cc = field.bytes()?,
            2 => self.schan = field.uint32()?,
            3 => self.nchan = field.uint32()?,
            4 => self.max_tx_power = field.int32()?,
            5 => self.policy = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiActiveScanTime {
    pub min: u32,
    pub max: u32,
}

impl pb::Encode for WifiActiveScanTime {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.min != 0 { n += pb::len_varint(1, u64::from(self.min)); }
        if self.max != 0 { n += pb::len_varint(2, u64::from(self.max)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.min != 0 { w.varint(1, u64::from(self.min)); }
        if self.max != 0 { w.varint(2, u64::from(self.max)); }
    }
}

impl<'a> pb::Message<'a> for WifiActiveScanTime {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.min = field.uint32()?,
            2 => self.max = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiScanTime {
    pub active: Option<Box<WifiActiveScanTime>>,
    pub passive: u32,
}

impl pb::Encode for WifiScanTime {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.active { n += pb::len_message(1, &**v); }
        if self.passive != 0 { n += pb::len_varint(2, u64::from(self.passive)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.active { w.message(1, &**v); }
        if self.passive != 0 { w.varint(2, u64::from(self.passive)); }
    }
}

impl<'a> pb::Message<'a> for WifiScanTime {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.active = Some(Box::new(field.message()?)),
            2 => self.passive = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiScanChannelBitmap {
    pub ghz_2_channels: u32,
    pub ghz_5_channels: u32,
}

impl pb::Encode for WifiScanChannelBitmap {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ghz_2_channels != 0 { n += pb::len_varint(1, u64::from(self.ghz_2_channels)); }
        if self.ghz_5_channels != 0 { n += pb::len_varint(2, u64::from(self.ghz_5_channels)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ghz_2_channels != 0 { w.varint(1, u64::from(self.ghz_2_channels)); }
        if self.ghz_5_channels != 0 { w.varint(2, u64::from(self.ghz_5_channels)); }
    }
}

impl<'a> pb::Message<'a> for WifiScanChannelBitmap {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ghz_2_channels = field.uint32()?,
            2 => self.ghz_5_channels = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiScanConfig<'a> {
    pub ssid: &'a [u8],
    pub bssid: &'a [u8],
    pub channel: u32,
    pub show_hidden: bool,
    pub scan_type: i32,
    pub scan_time: Option<Box<WifiScanTime>>,
    pub home_chan_dwell_time: u32,
    pub channel_bitmap: Option<Box<WifiScanChannelBitmap>>,
}

impl pb::Encode for WifiScanConfig<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ssid.is_empty() { n += pb::len_bytes(1, self.ssid.len()); }
        if !self.bssid.is_empty() { n += pb::len_bytes(2, self.bssid.len()); }
        if self.channel != 0 { n += pb::len_varint(3, u64::from(self.channel)); }
        if self.show_hidden { n += pb::len_varint(4, u64::from(self.show_hidden)); }
        if self.scan_type != 0 { n += pb::len_varint(5, self.scan_type as i64 as u64); }
        if let Some(v) = &self.scan_time { n += pb::len_message(6, &**v); }
        if self.home_chan_dwell_time != 0 { n += pb::len_varint(7, u64::from(self.home_chan_dwell_time)); }
        if let Some(v) = &self.channel_bitmap { n += pb::len_message(8, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ssid.is_empty() { w.bytes(1, self.ssid); }
        if !self.bssid.is_empty() { w.bytes(2, self.bssid); }
        if self.channel != 0 { w.varint(3, u64::from(self.channel)); }
        if self.show_hidden { w.varint(4, u64::from(self.show_hidden)); }
        if self.scan_type != 0 { w.varint(5, self.scan_type as i64 as u64); }
        if let Some(v) = &self.scan_time { w.message(6, &**v); }
        if self.home_chan_dwell_time != 0 { w.varint(7, u64::from(self.home_chan_dwell_time)); }
        if let Some(v) = &self.channel_bitmap { w.message(8, &**v); }
    }
}

impl<'a> pb::Message<'a> for WifiScanConfig<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ssid = field.bytes()?,
            2 => self.bssid = field.bytes()?,
            3 => self.channel = field.uint32()?,
            4 => self.show_hidden = field.bool()?,
            5 => self.scan_type = field.int32()?,
            6 => self.scan_time = Some(Box::new(field.message()?)),
            7 => self.home_chan_dwell_time = field.uint32()?,
            8 => self.channel_bitmap = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiScanDefaultParams {
    pub scan_time: Option<Box<WifiScanTime>>,
    pub home_chan_dwell_time: u32,
}

impl pb::Encode for WifiScanDefaultParams {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.scan_time { n += pb::len_message(1, &**v); }
        if self.home_chan_dwell_time != 0 { n += pb::len_varint(2, u64::from(self.home_chan_dwell_time)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.scan_time { w.message(1, &**v); }
        if self.home_chan_dwell_time != 0 { w.varint(2, u64::from(self.home_chan_dwell_time)); }
    }
}

impl<'a> pb::Message<'a> for WifiScanDefaultParams {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.scan_time = Some(Box::new(field.message()?)),
            2 => self.home_chan_dwell_time = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiHeApInfo {
    pub bitmask: u32,
    pub bssid_index: u32,
}

impl pb::Encode for WifiHeApInfo {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.bitmask != 0 { n += pb::len_varint(1, u64::from(self.bitmask)); }
        if self.bssid_index != 0 { n += pb::len_varint(2, u64::from(self.bssid_index)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.bitmask != 0 { w.varint(1, u64::from(self.bitmask)); }
        if self.bssid_index != 0 { w.varint(2, u64::from(self.bssid_index)); }
    }
}

impl<'a> pb::Message<'a> for WifiHeApInfo {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.bitmask = field.uint32()?,
            2 => self.bssid_index = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiApRecord<'a> {
    pub bssid: &'a [u8],
    pub ssid: &'a [u8],
    pub primary: u32,
    pub second: i32,
    pub rssi: i32,
    pub authmode: i32,
    pub pairwise_cipher: i32,
    pub group_cipher: i32,
    pub ant: i32,
    pub bitmask: u32,
    pub country: Option<Box<WifiCountry<'a>>>,
    pub he_ap: Option<Box<WifiHeApInfo>>,
    pub bandwidth: u32,
    pub vht_ch_freq1: u32,
    pub vht_ch_freq2: u32,
}

impl pb::Encode for WifiApRecord<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.bssid.is_empty() { n += pb::len_bytes(1, self.bssid.len()); }
        if !self.ssid.is_empty() { n += pb::len_bytes(2, self.ssid.len()); }
        if self.primary != 0 { n += pb::len_varint(3, u64::from(self.primary)); }
        if self.second != 0 { n += pb::len_varint(4, self.second as i64 as u64); }
        if self.rssi != 0 { n += pb::len_varint(5, self.rssi as i64 as u64); }
        if self.authmode != 0 { n += pb::len_varint(6, self.authmode as i64 as u64); }
        if self.pairwise_cipher != 0 { n += pb::len_varint(7, self.pairwise_cipher as i64 as u64); }
        if self.group_cipher != 0 { n += pb::len_varint(8, self.group_cipher as i64 as u64); }
        if self.ant != 0 { n += pb::len_varint(9, self.ant as i64 as u64); }
        if self.bitmask != 0 { n += pb::len_varint(10, u64::from(self.bitmask)); }
        if let Some(v) = &self.country { n += pb::len_message(11, &**v); }
        if let Some(v) = &self.he_ap { n += pb::len_message(12, &**v); }
        if self.bandwidth != 0 { n += pb::len_varint(13, u64::from(self.bandwidth)); }
        if self.vht_ch_freq1 != 0 { n += pb::len_varint(14, u64::from(self.vht_ch_freq1)); }
        if self.vht_ch_freq2 != 0 { n += pb::len_varint(15, u64::from(self.vht_ch_freq2)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.bssid.is_empty() { w.bytes(1, self.bssid); }
        if !self.ssid.is_empty() { w.bytes(2, self.ssid); }
        if self.primary != 0 { w.varint(3, u64::from(self.primary)); }
        if self.second != 0 { w.varint(4, self.second as i64 as u64); }
        if self.rssi != 0 { w.varint(5, self.rssi as i64 as u64); }
        if self.authmode != 0 { w.varint(6, self.authmode as i64 as u64); }
        if self.pairwise_cipher != 0 { w.varint(7, self.pairwise_cipher as i64 as u64); }
        if self.group_cipher != 0 { w.varint(8, self.group_cipher as i64 as u64); }
        if self.ant != 0 { w.varint(9, self.ant as i64 as u64); }
        if self.bitmask != 0 { w.varint(10, u64::from(self.bitmask)); }
        if let Some(v) = &self.country { w.message(11, &**v); }
        if let Some(v) = &self.he_ap { w.message(12, &**v); }
        if self.bandwidth != 0 { w.varint(13, u64::from(self.bandwidth)); }
        if self.vht_ch_freq1 != 0 { w.varint(14, u64::from(self.vht_ch_freq1)); }
        if self.vht_ch_freq2 != 0 { w.varint(15, u64::from(self.vht_ch_freq2)); }
    }
}

impl<'a> pb::Message<'a> for WifiApRecord<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.bssid = field.bytes()?,
            2 => self.ssid = field.bytes()?,
            3 => self.primary = field.uint32()?,
            4 => self.second = field.int32()?,
            5 => self.rssi = field.int32()?,
            6 => self.authmode = field.int32()?,
            7 => self.pairwise_cipher = field.int32()?,
            8 => self.group_cipher = field.int32()?,
            9 => self.ant = field.int32()?,
            10 => self.bitmask = field.uint32()?,
            11 => self.country = Some(Box::new(field.message()?)),
            12 => self.he_ap = Some(Box::new(field.message()?)),
            13 => self.bandwidth = field.uint32()?,
            14 => self.vht_ch_freq1 = field.uint32()?,
            15 => self.vht_ch_freq2 = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiScanThreshold {
    pub rssi: i32,
    pub authmode: i32,
    pub rssi_5g_adjustment: u32,
}

impl pb::Encode for WifiScanThreshold {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.rssi != 0 { n += pb::len_varint(1, self.rssi as i64 as u64); }
        if self.authmode != 0 { n += pb::len_varint(2, self.authmode as i64 as u64); }
        if self.rssi_5g_adjustment != 0 { n += pb::len_varint(3, u64::from(self.rssi_5g_adjustment)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.rssi != 0 { w.varint(1, self.rssi as i64 as u64); }
        if self.authmode != 0 { w.varint(2, self.authmode as i64 as u64); }
        if self.rssi_5g_adjustment != 0 { w.varint(3, u64::from(self.rssi_5g_adjustment)); }
    }
}

impl<'a> pb::Message<'a> for WifiScanThreshold {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rssi = field.int32()?,
            2 => self.authmode = field.int32()?,
            3 => self.rssi_5g_adjustment = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiPmfConfig {
    pub capable: bool,
    pub required: bool,
}

impl pb::Encode for WifiPmfConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.capable { n += pb::len_varint(1, u64::from(self.capable)); }
        if self.required { n += pb::len_varint(2, u64::from(self.required)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.capable { w.varint(1, u64::from(self.capable)); }
        if self.required { w.varint(2, u64::from(self.required)); }
    }
}

impl<'a> pb::Message<'a> for WifiPmfConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.capable = field.bool()?,
            2 => self.required = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiBssMaxIdleConfig {
    pub period: u32,
    pub protected_keep_alive: bool,
}

impl pb::Encode for WifiBssMaxIdleConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.period != 0 { n += pb::len_varint(1, u64::from(self.period)); }
        if self.protected_keep_alive { n += pb::len_varint(2, u64::from(self.protected_keep_alive)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.period != 0 { w.varint(1, u64::from(self.period)); }
        if self.protected_keep_alive { w.varint(2, u64::from(self.protected_keep_alive)); }
    }
}

impl<'a> pb::Message<'a> for WifiBssMaxIdleConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.period = field.uint32()?,
            2 => self.protected_keep_alive = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiApConfig<'a> {
    pub ssid: &'a [u8],
    pub password: &'a [u8],
    pub ssid_len: u32,
    pub channel: u32,
    pub authmode: i32,
    pub ssid_hidden: u32,
    pub max_connection: u32,
    pub beacon_interval: u32,
    pub pairwise_cipher: i32,
    pub ftm_responder: bool,
    pub pmf_cfg: Option<Box<WifiPmfConfig>>,
    pub sae_pwe_h2e: i32,
    pub csa_count: u32,
    pub dtim_period: u32,
    pub transition_disable: u32,
    pub sae_ext: u32,
    pub bss_max_idle_cfg: Option<Box<WifiBssMaxIdleConfig>>,
    pub gtk_rekey_interval: u32,
}

impl pb::Encode for WifiApConfig<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ssid.is_empty() { n += pb::len_bytes(1, self.ssid.len()); }
        if !self.password.is_empty() { n += pb::len_bytes(2, self.password.len()); }
        if self.ssid_len != 0 { n += pb::len_varint(3, u64::from(self.ssid_len)); }
        if self.channel != 0 { n += pb::len_varint(4, u64::from(self.channel)); }
        if self.authmode != 0 { n += pb::len_varint(5, self.authmode as i64 as u64); }
        if self.ssid_hidden != 0 { n += pb::len_varint(6, u64::from(self.ssid_hidden)); }
        if self.max_connection != 0 { n += pb::len_varint(7, u64::from(self.max_connection)); }
        if self.beacon_interval != 0 { n += pb::len_varint(8, u64::from(self.beacon_interval)); }
        if self.pairwise_cipher != 0 { n += pb::len_varint(9, self.pairwise_cipher as i64 as u64); }
        if self.ftm_responder { n += pb::len_varint(10, u64::from(self.ftm_responder)); }
        if let Some(v) = &self.pmf_cfg { n += pb::len_message(11, &**v); }
        if self.sae_pwe_h2e != 0 { n += pb::len_varint(12, self.sae_pwe_h2e as i64 as u64); }
        if self.csa_count != 0 { n += pb::len_varint(13, u64::from(self.csa_count)); }
        if self.dtim_period != 0 { n += pb::len_varint(14, u64::from(self.dtim_period)); }
        if self.transition_disable != 0 { n += pb::len_varint(15, u64::from(self.transition_disable)); }
        if self.sae_ext != 0 { n += pb::len_varint(16, u64::from(self.sae_ext)); }
        if let Some(v) = &self.bss_max_idle_cfg { n += pb::len_message(17, &**v); }
        if self.gtk_rekey_interval != 0 { n += pb::len_varint(18, u64::from(self.gtk_rekey_interval)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ssid.is_empty() { w.bytes(1, self.ssid); }
        if !self.password.is_empty() { w.bytes(2, self.password); }
        if self.ssid_len != 0 { w.varint(3, u64::from(self.ssid_len)); }
        if self.channel != 0 { w.varint(4, u64::from(self.channel)); }
        if self.authmode != 0 { w.varint(5, self.authmode as i64 as u64); }
        if self.ssid_hidden != 0 { w.varint(6, u64::from(self.ssid_hidden)); }
        if self.max_connection != 0 { w.varint(7, u64::from(self.max_connection)); }
        if self.beacon_interval != 0 { w.varint(8, u64::from(self.beacon_interval)); }
        if self.pairwise_cipher != 0 { w.varint(9, self.pairwise_cipher as i64 as u64); }
        if self.ftm_responder { w.varint(10, u64::from(self.ftm_responder)); }
        if let Some(v) = &self.pmf_cfg { w.message(11, &**v); }
        if self.sae_pwe_h2e != 0 { w.varint(12, self.sae_pwe_h2e as i64 as u64); }
        if self.csa_count != 0 { w.varint(13, u64::from(self.csa_count)); }
        if self.dtim_period != 0 { w.varint(14, u64::from(self.dtim_period)); }
        if self.transition_disable != 0 { w.varint(15, u64::from(self.transition_disable)); }
        if self.sae_ext != 0 { w.varint(16, u64::from(self.sae_ext)); }
        if let Some(v) = &self.bss_max_idle_cfg { w.message(17, &**v); }
        if self.gtk_rekey_interval != 0 { w.varint(18, u64::from(self.gtk_rekey_interval)); }
    }
}

impl<'a> pb::Message<'a> for WifiApConfig<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ssid = field.bytes()?,
            2 => self.password = field.bytes()?,
            3 => self.ssid_len = field.uint32()?,
            4 => self.channel = field.uint32()?,
            5 => self.authmode = field.int32()?,
            6 => self.ssid_hidden = field.uint32()?,
            7 => self.max_connection = field.uint32()?,
            8 => self.beacon_interval = field.uint32()?,
            9 => self.pairwise_cipher = field.int32()?,
            10 => self.ftm_responder = field.bool()?,
            11 => self.pmf_cfg = Some(Box::new(field.message()?)),
            12 => self.sae_pwe_h2e = field.int32()?,
            13 => self.csa_count = field.uint32()?,
            14 => self.dtim_period = field.uint32()?,
            15 => self.transition_disable = field.uint32()?,
            16 => self.sae_ext = field.uint32()?,
            17 => self.bss_max_idle_cfg = Some(Box::new(field.message()?)),
            18 => self.gtk_rekey_interval = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiStaConfig<'a> {
    pub ssid: &'a [u8],
    pub password: &'a [u8],
    pub scan_method: i32,
    pub bssid_set: bool,
    pub bssid: &'a [u8],
    pub channel: u32,
    pub listen_interval: u32,
    pub sort_method: i32,
    pub threshold: Option<Box<WifiScanThreshold>>,
    pub pmf_cfg: Option<Box<WifiPmfConfig>>,
    pub bitmask: u32,
    pub sae_pwe_h2e: i32,
    pub failure_retry_cnt: u32,
    pub he_bitmask: u32,
    pub sae_h2e_identifier: &'a [u8],
    pub sae_pk_mode: u32,
}

impl pb::Encode for WifiStaConfig<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ssid.is_empty() { n += pb::len_bytes(1, self.ssid.len()); }
        if !self.password.is_empty() { n += pb::len_bytes(2, self.password.len()); }
        if self.scan_method != 0 { n += pb::len_varint(3, self.scan_method as i64 as u64); }
        if self.bssid_set { n += pb::len_varint(4, u64::from(self.bssid_set)); }
        if !self.bssid.is_empty() { n += pb::len_bytes(5, self.bssid.len()); }
        if self.channel != 0 { n += pb::len_varint(6, u64::from(self.channel)); }
        if self.listen_interval != 0 { n += pb::len_varint(7, u64::from(self.listen_interval)); }
        if self.sort_method != 0 { n += pb::len_varint(8, self.sort_method as i64 as u64); }
        if let Some(v) = &self.threshold { n += pb::len_message(9, &**v); }
        if let Some(v) = &self.pmf_cfg { n += pb::len_message(10, &**v); }
        if self.bitmask != 0 { n += pb::len_varint(11, u64::from(self.bitmask)); }
        if self.sae_pwe_h2e != 0 { n += pb::len_varint(12, self.sae_pwe_h2e as i64 as u64); }
        if self.failure_retry_cnt != 0 { n += pb::len_varint(13, u64::from(self.failure_retry_cnt)); }
        if self.he_bitmask != 0 { n += pb::len_varint(14, u64::from(self.he_bitmask)); }
        if !self.sae_h2e_identifier.is_empty() { n += pb::len_bytes(15, self.sae_h2e_identifier.len()); }
        if self.sae_pk_mode != 0 { n += pb::len_varint(16, u64::from(self.sae_pk_mode)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ssid.is_empty() { w.bytes(1, self.ssid); }
        if !self.password.is_empty() { w.bytes(2, self.password); }
        if self.scan_method != 0 { w.varint(3, self.scan_method as i64 as u64); }
        if self.bssid_set { w.varint(4, u64::from(self.bssid_set)); }
        if !self.bssid.is_empty() { w.bytes(5, self.bssid); }
        if self.channel != 0 { w.varint(6, u64::from(self.channel)); }
        if self.listen_interval != 0 { w.varint(7, u64::from(self.listen_interval)); }
        if self.sort_method != 0 { w.varint(8, self.sort_method as i64 as u64); }
        if let Some(v) = &self.threshold { w.message(9, &**v); }
        if let Some(v) = &self.pmf_cfg { w.message(10, &**v); }
        if self.bitmask != 0 { w.varint(11, u64::from(self.bitmask)); }
        if self.sae_pwe_h2e != 0 { w.varint(12, self.sae_pwe_h2e as i64 as u64); }
        if self.failure_retry_cnt != 0 { w.varint(13, u64::from(self.failure_retry_cnt)); }
        if self.he_bitmask != 0 { w.varint(14, u64::from(self.he_bitmask)); }
        if !self.sae_h2e_identifier.is_empty() { w.bytes(15, self.sae_h2e_identifier); }
        if self.sae_pk_mode != 0 { w.varint(16, u64::from(self.sae_pk_mode)); }
    }
}

impl<'a> pb::Message<'a> for WifiStaConfig<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ssid = field.bytes()?,
            2 => self.password = field.bytes()?,
            3 => self.scan_method = field.int32()?,
            4 => self.bssid_set = field.bool()?,
            5 => self.bssid = field.bytes()?,
            6 => self.channel = field.uint32()?,
            7 => self.listen_interval = field.uint32()?,
            8 => self.sort_method = field.int32()?,
            9 => self.threshold = Some(Box::new(field.message()?)),
            10 => self.pmf_cfg = Some(Box::new(field.message()?)),
            11 => self.bitmask = field.uint32()?,
            12 => self.sae_pwe_h2e = field.int32()?,
            13 => self.failure_retry_cnt = field.uint32()?,
            14 => self.he_bitmask = field.uint32()?,
            15 => self.sae_h2e_identifier = field.bytes()?,
            16 => self.sae_pk_mode = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub enum WifiConfigU<'a> {
    Ap(pb::Lazy<'a, WifiApConfig<'a>>),
    Sta(pb::Lazy<'a, WifiStaConfig<'a>>),
}

impl<'a> WifiConfigU<'a> {
    pub fn number(&self) -> u32 {
        match self {
            Self::Ap(_) => 1,
            Self::Sta(_) => 2,
        }
    }

    fn encoded_len(&self) -> usize {
        match self {
            Self::Ap(v) => pb::len_lazy(1, v),
            Self::Sta(v) => pb::len_lazy(2, v),
        }
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        match self {
            Self::Ap(v) => w.lazy(1, v),
            Self::Sta(v) => w.lazy(2, v),
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiConfig<'a> {
    pub u: Option<WifiConfigU<'a>>,
}

impl pb::Encode for WifiConfig<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(o) = &self.u { n += o.encoded_len(); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(o) = &self.u { o.encode_fields(w); }
    }
}

impl<'a> pb::Message<'a> for WifiConfig<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.u = Some(WifiConfigU::Ap(field.lazy()?)),
            2 => self.u = Some(WifiConfigU::Sta(field.lazy()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiStaInfo<'a> {
    pub mac: &'a [u8],
    pub rssi: i32,
    pub bitmask: u32,
}

impl pb::Encode for WifiStaInfo<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.mac.is_empty() { n += pb::len_bytes(1, self.mac.len()); }
        if self.rssi != 0 { n += pb::len_varint(2, self.rssi as i64 as u64); }
        if self.bitmask != 0 { n += pb::len_varint(3, u64::from(self.bitmask)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.mac.is_empty() { w.bytes(1, self.mac); }
        if self.rssi != 0 { w.varint(2, self.rssi as i64 as u64); }
        if self.bitmask != 0 { w.varint(3, u64::from(self.bitmask)); }
    }
}

impl<'a> pb::Message<'a> for WifiStaInfo<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mac = field.bytes()?,
            2 => self.rssi = field.int32()?,
            3 => self.bitmask = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiStaList<'a> {
    pub sta: Vec<WifiStaInfo<'a>>,
    pub num: i32,
}

impl pb::Encode for WifiStaList<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        n += self.sta.iter().map(|v| pb::len_message(1, v)).sum::<usize>();
        if self.num != 0 { n += pb::len_varint(2, self.num as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        for v in &self.sta { w.message(1, v); }
        if self.num != 0 { w.varint(2, self.num as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiStaList<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.sta.push(field.message()?),
            2 => self.num = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiPktRxCtrl {
    pub rssi: i32,
    pub rate: u32,
    pub sig_mode: u32,
    pub mcs: u32,
    pub cwb: u32,
    pub smoothing: u32,
    pub not_sounding: u32,
    pub aggregation: u32,
    pub stbc: u32,
    pub fec_coding: u32,
    pub sgi: u32,
    pub noise_floor: i32,
    pub ampdu_cnt: u32,
    pub channel: u32,
    pub secondary_channel: u32,
    pub timestamp: u32,
    pub ant: u32,
    pub sig_len: u32,
    pub rx_state: u32,
}

impl pb::Encode for WifiPktRxCtrl {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.rssi != 0 { n += pb::len_varint(1, self.rssi as i64 as u64); }
        if self.rate != 0 { n += pb::len_varint(2, u64::from(self.rate)); }
        if self.sig_mode != 0 { n += pb::len_varint(3, u64::from(self.sig_mode)); }
        if self.mcs != 0 { n += pb::len_varint(4, u64::from(self.mcs)); }
        if self.cwb != 0 { n += pb::len_varint(5, u64::from(self.cwb)); }
        if self.smoothing != 0 { n += pb::len_varint(6, u64::from(self.smoothing)); }
        if self.not_sounding != 0 { n += pb::len_varint(7, u64::from(self.not_sounding)); }
        if self.aggregation != 0 { n += pb::len_varint(8, u64::from(self.aggregation)); }
        if self.stbc != 0 { n += pb::len_varint(9, u64::from(self.stbc)); }
        if self.fec_coding != 0 { n += pb::len_varint(10, u64::from(self.fec_coding)); }
        if self.sgi != 0 { n += pb::len_varint(11, u64::from(self.sgi)); }
        if self.noise_floor != 0 { n += pb::len_varint(12, self.noise_floor as i64 as u64); }
        if self.ampdu_cnt != 0 { n += pb::len_varint(13, u64::from(self.ampdu_cnt)); }
        if self.channel != 0 { n += pb::len_varint(14, u64::from(self.channel)); }
        if self.secondary_channel != 0 { n += pb::len_varint(15, u64::from(self.secondary_channel)); }
        if self.timestamp != 0 { n += pb::len_varint(16, u64::from(self.timestamp)); }
        if self.ant != 0 { n += pb::len_varint(17, u64::from(self.ant)); }
        if self.sig_len != 0 { n += pb::len_varint(18, u64::from(self.sig_len)); }
        if self.rx_state != 0 { n += pb::len_varint(19, u64::from(self.rx_state)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.rssi != 0 { w.varint(1, self.rssi as i64 as u64); }
        if self.rate != 0 { w.varint(2, u64::from(self.rate)); }
        if self.sig_mode != 0 { w.varint(3, u64::from(self.sig_mode)); }
        if self.mcs != 0 { w.varint(4, u64::from(self.mcs)); }
        if self.cwb != 0 { w.varint(5, u64::from(self.cwb)); }
        if self.smoothing != 0 { w.varint(6, u64::from(self.smoothing)); }
        if self.not_sounding != 0 { w.varint(7, u64::from(self.not_sounding)); }
        if self.aggregation != 0 { w.varint(8, u64::from(self.aggregation)); }
        if self.stbc != 0 { w.varint(9, u64::from(self.stbc)); }
        if self.fec_coding != 0 { w.varint(10, u64::from(self.fec_coding)); }
        if self.sgi != 0 { w.varint(11, u64::from(self.sgi)); }
        if self.noise_floor != 0 { w.varint(12, self.noise_floor as i64 as u64); }
        if self.ampdu_cnt != 0 { w.varint(13, u64::from(self.ampdu_cnt)); }
        if self.channel != 0 { w.varint(14, u64::from(self.channel)); }
        if self.secondary_channel != 0 { w.varint(15, u64::from(self.secondary_channel)); }
        if self.timestamp != 0 { w.varint(16, u64::from(self.timestamp)); }
        if self.ant != 0 { w.varint(17, u64::from(self.ant)); }
        if self.sig_len != 0 { w.varint(18, u64::from(self.sig_len)); }
        if self.rx_state != 0 { w.varint(19, u64::from(self.rx_state)); }
    }
}

impl<'a> pb::Message<'a> for WifiPktRxCtrl {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rssi = field.int32()?,
            2 => self.rate = field.uint32()?,
            3 => self.sig_mode = field.uint32()?,
            4 => self.mcs = field.uint32()?,
            5 => self.cwb = field.uint32()?,
            6 => self.smoothing = field.uint32()?,
            7 => self.not_sounding = field.uint32()?,
            8 => self.aggregation = field.uint32()?,
            9 => self.stbc = field.uint32()?,
            10 => self.fec_coding = field.uint32()?,
            11 => self.sgi = field.uint32()?,
            12 => self.noise_floor = field.int32()?,
            13 => self.ampdu_cnt = field.uint32()?,
            14 => self.channel = field.uint32()?,
            15 => self.secondary_channel = field.uint32()?,
            16 => self.timestamp = field.uint32()?,
            17 => self.ant = field.uint32()?,
            18 => self.sig_len = field.uint32()?,
            19 => self.rx_state = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiPromiscuousPkt<'a> {
    pub rx_ctrl: Option<Box<WifiPktRxCtrl>>,
    pub payload: &'a [u8],
}

impl pb::Encode for WifiPromiscuousPkt<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.rx_ctrl { n += pb::len_message(1, &**v); }
        if !self.payload.is_empty() { n += pb::len_bytes(2, self.payload.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.rx_ctrl { w.message(1, &**v); }
        if !self.payload.is_empty() { w.bytes(2, self.payload); }
    }
}

impl<'a> pb::Message<'a> for WifiPromiscuousPkt<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rx_ctrl = Some(Box::new(field.message()?)),
            2 => self.payload = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiPromiscuousFilter {
    pub filter_mask: u32,
}

impl pb::Encode for WifiPromiscuousFilter {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.filter_mask != 0 { n += pb::len_varint(1, u64::from(self.filter_mask)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.filter_mask != 0 { w.varint(1, u64::from(self.filter_mask)); }
    }
}

impl<'a> pb::Message<'a> for WifiPromiscuousFilter {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.filter_mask = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiCsiConfig {
    pub lltf_en: bool,
    pub htltf_en: bool,
    pub stbc_htltf2_en: bool,
    pub ltf_merge_en: bool,
    pub channel_filter_en: bool,
    pub manu_scale: bool,
    pub shift: u32,
}

impl pb::Encode for WifiCsiConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.lltf_en { n += pb::len_varint(1, u64::from(self.lltf_en)); }
        if self.htltf_en { n += pb::len_varint(2, u64::from(self.htltf_en)); }
        if self.stbc_htltf2_en { n += pb::len_varint(3, u64::from(self.stbc_htltf2_en)); }
        if self.ltf_merge_en { n += pb::len_varint(4, u64::from(self.ltf_merge_en)); }
        if self.channel_filter_en { n += pb::len_varint(5, u64::from(self.channel_filter_en)); }
        if self.manu_scale { n += pb::len_varint(6, u64::from(self.manu_scale)); }
        if self.shift != 0 { n += pb::len_varint(7, u64::from(self.shift)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.lltf_en { w.varint(1, u64::from(self.lltf_en)); }
        if self.htltf_en { w.varint(2, u64::from(self.htltf_en)); }
        if self.stbc_htltf2_en { w.varint(3, u64::from(self.stbc_htltf2_en)); }
        if self.ltf_merge_en { w.varint(4, u64::from(self.ltf_merge_en)); }
        if self.channel_filter_en { w.varint(5, u64::from(self.channel_filter_en)); }
        if self.manu_scale { w.varint(6, u64::from(self.manu_scale)); }
        if self.shift != 0 { w.varint(7, u64::from(self.shift)); }
    }
}

impl<'a> pb::Message<'a> for WifiCsiConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.lltf_en = field.bool()?,
            2 => self.htltf_en = field.bool()?,
            3 => self.stbc_htltf2_en = field.bool()?,
            4 => self.ltf_merge_en = field.bool()?,
            5 => self.channel_filter_en = field.bool()?,
            6 => self.manu_scale = field.bool()?,
            7 => self.shift = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiCsiInfo<'a> {
    pub rx_ctrl: Option<Box<WifiPktRxCtrl>>,
    pub mac: &'a [u8],
    pub dmac: &'a [u8],
    pub first_word_invalid: bool,
    pub buf: &'a [u8],
    pub len: u32,
}

impl pb::Encode for WifiCsiInfo<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.rx_ctrl { n += pb::len_message(1, &**v); }
        if !self.mac.is_empty() { n += pb::len_bytes(2, self.mac.len()); }
        if !self.dmac.is_empty() { n += pb::len_bytes(3, self.dmac.len()); }
        if self.first_word_invalid { n += pb::len_varint(4, u64::from(self.first_word_invalid)); }
        if !self.buf.is_empty() { n += pb::len_bytes(5, self.buf.len()); }
        if self.len != 0 { n += pb::len_varint(6, u64::from(self.len)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.rx_ctrl { w.message(1, &**v); }
        if !self.mac.is_empty() { w.bytes(2, self.mac); }
        if !self.dmac.is_empty() { w.bytes(3, self.dmac); }
        if self.first_word_invalid { w.varint(4, u64::from(self.first_word_invalid)); }
        if !self.buf.is_empty() { w.bytes(5, self.buf); }
        if self.len != 0 { w.varint(6, u64::from(self.len)); }
    }
}

impl<'a> pb::Message<'a> for WifiCsiInfo<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rx_ctrl = Some(Box::new(field.message()?)),
            2 => self.mac = field.bytes()?,
            3 => self.dmac = field.bytes()?,
            4 => self.first_word_invalid = field.bool()?,
            5 => self.buf = field.bytes()?,
            6 => self.len = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiAntGpio {
    pub gpio_select: u32,
    pub gpio_num: u32,
}

impl pb::Encode for WifiAntGpio {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_select != 0 { n += pb::len_varint(1, u64::from(self.gpio_select)); }
        if self.gpio_num != 0 { n += pb::len_varint(2, u64::from(self.gpio_num)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_select != 0 { w.varint(1, u64::from(self.gpio_select)); }
        if self.gpio_num != 0 { w.varint(2, u64::from(self.gpio_num)); }
    }
}

impl<'a> pb::Message<'a> for WifiAntGpio {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_select = field.uint32()?,
            2 => self.gpio_num = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiAntGpioConfig {
    pub gpio_cfgs: Vec<WifiAntGpio>,
}

impl pb::Encode for WifiAntGpioConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        n += self.gpio_cfgs.iter().map(|v| pb::len_message(1, v)).sum::<usize>();
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        for v in &self.gpio_cfgs { w.message(1, v); }
    }
}

impl<'a> pb::Message<'a> for WifiAntGpioConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_cfgs.push(field.message()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiAntConfig {
    pub rx_ant_mode: i32,
    pub rx_ant_default: i32,
    pub tx_ant_mode: i32,
    pub enabled_ant0: u32,
    pub enabled_ant1: u32,
}

impl pb::Encode for WifiAntConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.rx_ant_mode != 0 { n += pb::len_varint(1, self.rx_ant_mode as i64 as u64); }
        if self.rx_ant_default != 0 { n += pb::len_varint(2, self.rx_ant_default as i64 as u64); }
        if self.tx_ant_mode != 0 { n += pb::len_varint(3, self.tx_ant_mode as i64 as u64); }
        if self.enabled_ant0 != 0 { n += pb::len_varint(4, u64::from(self.enabled_ant0)); }
        if self.enabled_ant1 != 0 { n += pb::len_varint(5, u64::from(self.enabled_ant1)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.rx_ant_mode != 0 { w.varint(1, self.rx_ant_mode as i64 as u64); }
        if self.rx_ant_default != 0 { w.varint(2, self.rx_ant_default as i64 as u64); }
        if self.tx_ant_mode != 0 { w.varint(3, self.tx_ant_mode as i64 as u64); }
        if self.enabled_ant0 != 0 { w.varint(4, u64::from(self.enabled_ant0)); }
        if self.enabled_ant1 != 0 { w.varint(5, u64::from(self.enabled_ant1)); }
    }
}

impl<'a> pb::Message<'a> for WifiAntConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rx_ant_mode = field.int32()?,
            2 => self.rx_ant_default = field.int32()?,
            3 => self.tx_ant_mode = field.int32()?,
            4 => self.enabled_ant0 = field.uint32()?,
            5 => self.enabled_ant1 = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiActionTxReq<'a> {
    pub ifx: i32,
    pub dest_mac: &'a [u8],
    pub no_ack: bool,
    pub data_len: u32,
    pub data: &'a [u8],
}

impl pb::Encode for WifiActionTxReq<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        if !self.dest_mac.is_empty() { n += pb::len_bytes(2, self.dest_mac.len()); }
        if self.no_ack { n += pb::len_varint(3, u64::from(self.no_ack)); }
        if self.data_len != 0 { n += pb::len_varint(4, u64::from(self.data_len)); }
        if !self.data.is_empty() { n += pb::len_bytes(5, self.data.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
        if !self.dest_mac.is_empty() { w.bytes(2, self.dest_mac); }
        if self.no_ack { w.varint(3, u64::from(self.no_ack)); }
        if self.data_len != 0 { w.varint(4, u64::from(self.data_len)); }
        if !self.data.is_empty() { w.bytes(5, self.data); }
    }
}

impl<'a> pb::Message<'a> for WifiActionTxReq<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            2 => self.dest_mac = field.bytes()?,
            3 => self.no_ack = field.bool()?,
            4 => self.data_len = field.uint32()?,
            5 => self.data = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiFtmInitiatorCfg<'a> {
    pub resp_mac: &'a [u8],
    pub channel: u32,
    pub frm_count: u32,
    pub burst_period: u32,
}

impl pb::Encode for WifiFtmInitiatorCfg<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.resp_mac.is_empty() { n += pb::len_bytes(1, self.resp_mac.len()); }
        if self.channel != 0 { n += pb::len_varint(2, u64::from(self.channel)); }
        if self.frm_count != 0 { n += pb::len_varint(3, u64::from(self.frm_count)); }
        if self.burst_period != 0 { n += pb::len_varint(4, u64::from(self.burst_period)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.resp_mac.is_empty() { w.bytes(1, self.resp_mac); }
        if self.channel != 0 { w.varint(2, u64::from(self.channel)); }
        if self.frm_count != 0 { w.varint(3, u64::from(self.frm_count)); }
        if self.burst_period != 0 { w.varint(4, u64::from(self.burst_period)); }
    }
}

impl<'a> pb::Message<'a> for WifiFtmInitiatorCfg<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp_mac = field.bytes()?,
            2 => self.channel = field.uint32()?,
            3 => self.frm_count = field.uint32()?,
            4 => self.burst_period = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventStaScanDone {
    pub status: u32,
    pub number: u32,
    pub scan_id: u32,
}

impl pb::Encode for WifiEventStaScanDone {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.status != 0 { n += pb::len_varint(1, u64::from(self.status)); }
        if self.number != 0 { n += pb::len_varint(2, u64::from(self.number)); }
        if self.scan_id != 0 { n += pb::len_varint(3, u64::from(self.scan_id)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.status != 0 { w.varint(1, u64::from(self.status)); }
        if self.number != 0 { w.varint(2, u64::from(self.number)); }
        if self.scan_id != 0 { w.varint(3, u64::from(self.scan_id)); }
    }
}

impl<'a> pb::Message<'a> for WifiEventStaScanDone {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.status = field.uint32()?,
            2 => self.number = field.uint32()?,
            3 => self.scan_id = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventStaConnected<'a> {
    pub ssid: &'a [u8],
    pub ssid_len: u32,
    pub bssid: &'a [u8],
    pub channel: u32,
    pub authmode: i32,
    pub aid: i32,
}

impl pb::Encode for WifiEventStaConnected<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ssid.is_empty() { n += pb::len_bytes(1, self.ssid.len()); }
        if self.ssid_len != 0 { n += pb::len_varint(2, u64::from(self.ssid_len)); }
        if !self.bssid.is_empty() { n += pb::len_bytes(3, self.bssid.len()); }
        if self.channel != 0 { n += pb::len_varint(4, u64::from(self.channel)); }
        if self.authmode != 0 { n += pb::len_varint(5, self.authmode as i64 as u64); }
        if self.aid != 0 { n += pb::len_varint(6, self.aid as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ssid.is_empty() { w.bytes(1, self.ssid); }
        if self.ssid_len != 0 { w.varint(2, u64::from(self.ssid_len)); }
        if !self.bssid.is_empty() { w.bytes(3, self.bssid); }
        if self.channel != 0 { w.varint(4, u64::from(self.channel)); }
        if self.authmode != 0 { w.varint(5, self.authmode as i64 as u64); }
        if self.aid != 0 { w.varint(6, self.aid as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiEventStaConnected<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ssid = field.bytes()?,
            2 => self.ssid_len = field.uint32()?,
            3 => self.bssid = field.bytes()?,
            4 => self.channel = field.uint32()?,
            5 => self.authmode = field.int32()?,
            6 => self.aid = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventStaDisconnected<'a> {
    pub ssid: &'a [u8],
    pub ssid_len: u32,
    pub bssid: &'a [u8],
    pub reason: u32,
    pub rssi: i32,
}

impl pb::Encode for WifiEventStaDisconnected<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ssid.is_empty() { n += pb::len_bytes(1, self.ssid.len()); }
        if self.ssid_len != 0 { n += pb::len_varint(2, u64::from(self.ssid_len)); }
        if !self.bssid.is_empty() { n += pb::len_bytes(3, self.bssid.len()); }
        if self.reason != 0 { n += pb::len_varint(4, u64::from(self.reason)); }
        if self.rssi != 0 { n += pb::len_varint(5, self.rssi as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ssid.is_empty() { w.bytes(1, self.ssid); }
        if self.ssid_len != 0 { w.varint(2, u64::from(self.ssid_len)); }
        if !self.bssid.is_empty() { w.bytes(3, self.bssid); }
        if self.reason != 0 { w.varint(4, u64::from(self.reason)); }
        if self.rssi != 0 { w.varint(5, self.rssi as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiEventStaDisconnected<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ssid = field.bytes()?,
            2 => self.ssid_len = field.uint32()?,
            3 => self.bssid = field.bytes()?,
            4 => self.reason = field.uint32()?,
            5 => self.rssi = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventStaAuthmodeChange {
    pub old_mode: i32,
    pub new_mode: i32,
}

impl pb::Encode for WifiEventStaAuthmodeChange {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.old_mode != 0 { n += pb::len_varint(1, self.old_mode as i64 as u64); }
        if self.new_mode != 0 { n += pb::len_varint(2, self.new_mode as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.old_mode != 0 { w.varint(1, self.old_mode as i64 as u64); }
        if self.new_mode != 0 { w.varint(2, self.new_mode as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiEventStaAuthmodeChange {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.old_mode = field.int32()?,
            2 => self.new_mode = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventStaWpsErPin<'a> {
    pub pin_code: &'a [u8],
}

impl pb::Encode for WifiEventStaWpsErPin<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.pin_code.is_empty() { n += pb::len_bytes(1, self.pin_code.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.pin_code.is_empty() { w.bytes(1, self.pin_code); }
    }
}

impl<'a> pb::Message<'a> for WifiEventStaWpsErPin<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.pin_code = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct ApCred<'a> {
    pub ssid: &'a [u8],
    pub passphrase: &'a [u8],
}

impl pb::Encode for ApCred<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ssid.is_empty() { n += pb::len_bytes(1, self.ssid.len()); }
        if !self.passphrase.is_empty() { n += pb::len_bytes(2, self.passphrase.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ssid.is_empty() { w.bytes(1, self.ssid); }
        if !self.passphrase.is_empty() { w.bytes(2, self.passphrase); }
    }
}

impl<'a> pb::Message<'a> for ApCred<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ssid = field.bytes()?,
            2 => self.passphrase = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventStaWpsErSuccess<'a> {
    pub ap_cred_cnt: u32,
    pub ap_creds: Vec<ApCred<'a>>,
}

impl pb::Encode for WifiEventStaWpsErSuccess<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ap_cred_cnt != 0 { n += pb::len_varint(1, u64::from(self.ap_cred_cnt)); }
        n += self.ap_creds.iter().map(|v| pb::len_message(2, v)).sum::<usize>();
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ap_cred_cnt != 0 { w.varint(1, u64::from(self.ap_cred_cnt)); }
        for v in &self.ap_creds { w.message(2, v); }
    }
}

impl<'a> pb::Message<'a> for WifiEventStaWpsErSuccess<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ap_cred_cnt = field.uint32()?,
            2 => self.ap_creds.push(field.message()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventApProbeReqRx {
    pub rssi: i32,
    pub mac: u32,
}

impl pb::Encode for WifiEventApProbeReqRx {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.rssi != 0 { n += pb::len_varint(1, self.rssi as i64 as u64); }
        if self.mac != 0 { n += pb::len_varint(2, u64::from(self.mac)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.rssi != 0 { w.varint(1, self.rssi as i64 as u64); }
        if self.mac != 0 { w.varint(2, u64::from(self.mac)); }
    }
}

impl<'a> pb::Message<'a> for WifiEventApProbeReqRx {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rssi = field.int32()?,
            2 => self.mac = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventBssRssiLow {
    pub rssi: i32,
}

impl pb::Encode for WifiEventBssRssiLow {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.rssi != 0 { n += pb::len_varint(1, self.rssi as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.rssi != 0 { w.varint(1, self.rssi as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for WifiEventBssRssiLow {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.rssi = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiFtmReportEntry {
    pub dlog_token: u32,
    pub rssi: i32,
    pub rtt: u32,
    pub t1: u64,
    pub t2: u64,
    pub t3: u64,
    pub t4: u64,
}

impl pb::Encode for WifiFtmReportEntry {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.dlog_token != 0 { n += pb::len_varint(1, u64::from(self.dlog_token)); }
        if self.rssi != 0 { n += pb::len_varint(2, self.rssi as i64 as u64); }
        if self.rtt != 0 { n += pb::len_varint(3, u64::from(self.rtt)); }
        if self.t1 != 0 { n += pb::len_varint(4, self.t1); }
        if self.t2 != 0 { n += pb::len_varint(5, self.t2); }
        if self.t3 != 0 { n += pb::len_varint(6, self.t3); }
        if self.t4 != 0 { n += pb::len_varint(7, self.t4); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.dlog_token != 0 { w.varint(1, u64::from(self.dlog_token)); }
        if self.rssi != 0 { w.varint(2, self.rssi as i64 as u64); }
        if self.rtt != 0 { w.varint(3, u64::from(self.rtt)); }
        if self.t1 != 0 { w.varint(4, self.t1); }
        if self.t2 != 0 { w.varint(5, self.t2); }
        if self.t3 != 0 { w.varint(6, self.t3); }
        if self.t4 != 0 { w.varint(7, self.t4); }
    }
}

impl<'a> pb::Message<'a> for WifiFtmReportEntry {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.dlog_token = field.uint32()?,
            2 => self.rssi = field.int32()?,
            3 => self.rtt = field.uint32()?,
            4 => self.t1 = field.uint64()?,
            5 => self.t2 = field.uint64()?,
            6 => self.t3 = field.uint64()?,
            7 => self.t4 = field.uint64()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventFtmReport<'a> {
    pub peer_mac: &'a [u8],
    pub status: i32,
    pub rtt_raw: u32,
    pub rtt_est: u32,
    pub dist_est: u32,
    pub ftm_report_data: Vec<WifiFtmReportEntry>,
    pub ftm_report_num_entries: u32,
}

impl pb::Encode for WifiEventFtmReport<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.peer_mac.is_empty() { n += pb::len_bytes(1, self.peer_mac.len()); }
        if self.status != 0 { n += pb::len_varint(2, self.status as i64 as u64); }
        if self.rtt_raw != 0 { n += pb::len_varint(3, u64::from(self.rtt_raw)); }
        if self.rtt_est != 0 { n += pb::len_varint(4, u64::from(self.rtt_est)); }
        if self.dist_est != 0 { n += pb::len_varint(5, u64::from(self.dist_est)); }
        n += self.ftm_report_data.iter().map(|v| pb::len_message(6, v)).sum::<usize>();
        if self.ftm_report_num_entries != 0 { n += pb::len_varint(7, u64::from(self.ftm_report_num_entries)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.peer_mac.is_empty() { w.bytes(1, self.peer_mac); }
        if self.status != 0 { w.varint(2, self.status as i64 as u64); }
        if self.rtt_raw != 0 { w.varint(3, u64::from(self.rtt_raw)); }
        if self.rtt_est != 0 { w.varint(4, u64::from(self.rtt_est)); }
        if self.dist_est != 0 { w.varint(5, u64::from(self.dist_est)); }
        for v in &self.ftm_report_data { w.message(6, v); }
        if self.ftm_report_num_entries != 0 { w.varint(7, u64::from(self.ftm_report_num_entries)); }
    }
}

impl<'a> pb::Message<'a> for WifiEventFtmReport<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.peer_mac = field.bytes()?,
            2 => self.status = field.int32()?,
            3 => self.rtt_raw = field.uint32()?,
            4 => self.rtt_est = field.uint32()?,
            5 => self.dist_est = field.uint32()?,
            6 => self.ftm_report_data.push(field.message()?),
            7 => self.ftm_report_num_entries = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventActionTxStatus<'a> {
    pub ifx: i32,
    pub context: u32,
    pub da: &'a [u8],
    pub status: u32,
}

impl pb::Encode for WifiEventActionTxStatus<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        if self.context != 0 { n += pb::len_varint(2, u64::from(self.context)); }
        if !self.da.is_empty() { n += pb::len_bytes(3, self.da.len()); }
        if self.status != 0 { n += pb::len_varint(4, u64::from(self.status)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
        if self.context != 0 { w.varint(2, u64::from(self.context)); }
        if !self.da.is_empty() { w.bytes(3, self.da); }
        if self.status != 0 { w.varint(4, u64::from(self.status)); }
    }
}

impl<'a> pb::Message<'a> for WifiEventActionTxStatus<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            2 => self.context = field.uint32()?,
            3 => self.da = field.bytes()?,
            4 => self.status = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventRocDone {
    pub context: u32,
}

impl pb::Encode for WifiEventRocDone {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.context != 0 { n += pb::len_varint(1, u64::from(self.context)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.context != 0 { w.varint(1, u64::from(self.context)); }
    }
}

impl<'a> pb::Message<'a> for WifiEventRocDone {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.context = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventApWpsRgPin<'a> {
    pub pin_code: &'a [u8],
}

impl pb::Encode for WifiEventApWpsRgPin<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.pin_code.is_empty() { n += pb::len_bytes(1, self.pin_code.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.pin_code.is_empty() { w.bytes(1, self.pin_code); }
    }
}

impl<'a> pb::Message<'a> for WifiEventApWpsRgPin<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.pin_code = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventApWpsRgFailReason<'a> {
    pub reason: i32,
    pub peer_macaddr: &'a [u8],
}

impl pb::Encode for WifiEventApWpsRgFailReason<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.reason != 0 { n += pb::len_varint(1, self.reason as i64 as u64); }
        if !self.peer_macaddr.is_empty() { n += pb::len_bytes(2, self.peer_macaddr.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.reason != 0 { w.varint(1, self.reason as i64 as u64); }
        if !self.peer_macaddr.is_empty() { w.bytes(2, self.peer_macaddr); }
    }
}

impl<'a> pb::Message<'a> for WifiEventApWpsRgFailReason<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.reason = field.int32()?,
            2 => self.peer_macaddr = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiEventApWpsRgSuccess<'a> {
    pub peer_macaddr: &'a [u8],
}

impl pb::Encode for WifiEventApWpsRgSuccess<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.peer_macaddr.is_empty() { n += pb::len_bytes(1, self.peer_macaddr.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.peer_macaddr.is_empty() { w.bytes(1, self.peer_macaddr); }
    }
}

impl<'a> pb::Message<'a> for WifiEventApWpsRgSuccess<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.peer_macaddr = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiProtocols {
    pub ghz_2g: u32,
    pub ghz_5g: u32,
}

impl pb::Encode for WifiProtocols {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ghz_2g != 0 { n += pb::len_varint(1, u64::from(self.ghz_2g)); }
        if self.ghz_5g != 0 { n += pb::len_varint(2, u64::from(self.ghz_5g)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ghz_2g != 0 { w.varint(1, u64::from(self.ghz_2g)); }
        if self.ghz_5g != 0 { w.varint(2, u64::from(self.ghz_5g)); }
    }
}

impl<'a> pb::Message<'a> for WifiProtocols {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ghz_2g = field.uint32()?,
            2 => self.ghz_5g = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiBandwidths {
    pub ghz_2g: u32,
    pub ghz_5g: u32,
}

impl pb::Encode for WifiBandwidths {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ghz_2g != 0 { n += pb::len_varint(1, u64::from(self.ghz_2g)); }
        if self.ghz_5g != 0 { n += pb::len_varint(2, u64::from(self.ghz_5g)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ghz_2g != 0 { w.varint(1, u64::from(self.ghz_2g)); }
        if self.ghz_5g != 0 { w.varint(2, u64::from(self.ghz_5g)); }
    }
}

impl<'a> pb::Message<'a> for WifiBandwidths {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ghz_2g = field.uint32()?,
            2 => self.ghz_5g = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiItwtSetupConfig {
    pub setup_cmd: u32,
    pub bitmask_1: u32,
    pub min_wake_dura: u32,
    pub wake_invl_mant: u32,
    pub twt_id: u32,
    pub timeout_time_ms: u32,
}

impl pb::Encode for WifiItwtSetupConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.setup_cmd != 0 { n += pb::len_varint(1, u64::from(self.setup_cmd)); }
        if self.bitmask_1 != 0 { n += pb::len_varint(2, u64::from(self.bitmask_1)); }
        if self.min_wake_dura != 0 { n += pb::len_varint(3, u64::from(self.min_wake_dura)); }
        if self.wake_invl_mant != 0 { n += pb::len_varint(4, u64::from(self.wake_invl_mant)); }
        if self.twt_id != 0 { n += pb::len_varint(5, u64::from(self.twt_id)); }
        if self.timeout_time_ms != 0 { n += pb::len_varint(6, u64::from(self.timeout_time_ms)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.setup_cmd != 0 { w.varint(1, u64::from(self.setup_cmd)); }
        if self.bitmask_1 != 0 { w.varint(2, u64::from(self.bitmask_1)); }
        if self.min_wake_dura != 0 { w.varint(3, u64::from(self.min_wake_dura)); }
        if self.wake_invl_mant != 0 { w.varint(4, u64::from(self.wake_invl_mant)); }
        if self.twt_id != 0 { w.varint(5, u64::from(self.twt_id)); }
        if self.timeout_time_ms != 0 { w.varint(6, u64::from(self.timeout_time_ms)); }
    }
}

impl<'a> pb::Message<'a> for WifiItwtSetupConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.setup_cmd = field.uint32()?,
            2 => self.bitmask_1 = field.uint32()?,
            3 => self.min_wake_dura = field.uint32()?,
            4 => self.wake_invl_mant = field.uint32()?,
            5 => self.twt_id = field.uint32()?,
            6 => self.timeout_time_ms = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct WifiTwtConfig {
    pub post_wakeup_event: bool,
    pub twt_enable_keep_alive: bool,
}

impl pb::Encode for WifiTwtConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.post_wakeup_event { n += pb::len_varint(1, u64::from(self.post_wakeup_event)); }
        if self.twt_enable_keep_alive { n += pb::len_varint(2, u64::from(self.twt_enable_keep_alive)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.post_wakeup_event { w.varint(1, u64::from(self.post_wakeup_event)); }
        if self.twt_enable_keep_alive { w.varint(2, u64::from(self.twt_enable_keep_alive)); }
    }
}

impl<'a> pb::Message<'a> for WifiTwtConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.post_wakeup_event = field.bool()?,
            2 => self.twt_enable_keep_alive = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct EspAppDesc<'a> {
    pub magic_word: u32,
    pub secure_version: u32,
    pub reserv1: &'a [u8],
    pub version: &'a [u8],
    pub project_name: &'a [u8],
    pub time: &'a [u8],
    pub date: &'a [u8],
    pub idf_ver: &'a [u8],
    pub app_elf_sha256: &'a [u8],
    pub min_efuse_blk_rev_full: u32,
    pub max_efuse_blk_rev_full: u32,
    pub mmu_page_size: u32,
    pub reserv3: &'a [u8],
    pub reserv2: &'a [u8],
}

impl pb::Encode for EspAppDesc<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.magic_word != 0 { n += pb::len_varint(1, u64::from(self.magic_word)); }
        if self.secure_version != 0 { n += pb::len_varint(2, u64::from(self.secure_version)); }
        if !self.reserv1.is_empty() { n += pb::len_bytes(3, self.reserv1.len()); }
        if !self.version.is_empty() { n += pb::len_bytes(4, self.version.len()); }
        if !self.project_name.is_empty() { n += pb::len_bytes(5, self.project_name.len()); }
        if !self.time.is_empty() { n += pb::len_bytes(6, self.time.len()); }
        if !self.date.is_empty() { n += pb::len_bytes(7, self.date.len()); }
        if !self.idf_ver.is_empty() { n += pb::len_bytes(8, self.idf_ver.len()); }
        if !self.app_elf_sha256.is_empty() { n += pb::len_bytes(9, self.app_elf_sha256.len()); }
        if self.min_efuse_blk_rev_full != 0 { n += pb::len_varint(10, u64::from(self.min_efuse_blk_rev_full)); }
        if self.max_efuse_blk_rev_full != 0 { n += pb::len_varint(11, u64::from(self.max_efuse_blk_rev_full)); }
        if self.mmu_page_size != 0 { n += pb::len_varint(12, u64::from(self.mmu_page_size)); }
        if !self.reserv3.is_empty() { n += pb::len_bytes(13, self.reserv3.len()); }
        if !self.reserv2.is_empty() { n += pb::len_bytes(14, self.reserv2.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.magic_word != 0 { w.varint(1, u64::from(self.magic_word)); }
        if self.secure_version != 0 { w.varint(2, u64::from(self.secure_version)); }
        if !self.reserv1.is_empty() { w.bytes(3, self.reserv1); }
        if !self.version.is_empty() { w.bytes(4, self.version); }
        if !self.project_name.is_empty() { w.bytes(5, self.project_name); }
        if !self.time.is_empty() { w.bytes(6, self.time); }
        if !self.date.is_empty() { w.bytes(7, self.date); }
        if !self.idf_ver.is_empty() { w.bytes(8, self.idf_ver); }
        if !self.app_elf_sha256.is_empty() { w.bytes(9, self.app_elf_sha256); }
        if self.min_efuse_blk_rev_full != 0 { w.varint(10, u64::from(self.min_efuse_blk_rev_full)); }
        if self.max_efuse_blk_rev_full != 0 { w.varint(11, u64::from(self.max_efuse_blk_rev_full)); }
        if self.mmu_page_size != 0 { w.varint(12, u64::from(self.mmu_page_size)); }
        if !self.reserv3.is_empty() { w.bytes(13, self.reserv3); }
        if !self.reserv2.is_empty() { w.bytes(14, self.reserv2); }
    }
}

impl<'a> pb::Message<'a> for EspAppDesc<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.magic_word = field.uint32()?,
            2 => self.secure_version = field.uint32()?,
            3 => self.reserv1 = field.bytes()?,
            4 => self.version = field.bytes()?,
            5 => self.project_name = field.bytes()?,
            6 => self.time = field.bytes()?,
            7 => self.date = field.bytes()?,
            8 => self.idf_ver = field.bytes()?,
            9 => self.app_elf_sha256 = field.bytes()?,
            10 => self.min_efuse_blk_rev_full = field.uint32()?,
            11 => self.max_efuse_blk_rev_full = field.uint32()?,
            12 => self.mmu_page_size = field.uint32()?,
            13 => self.reserv3 = field.bytes()?,
            14 => self.reserv2 = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct HeapSizeThreshold {
    pub threshold_mem_dma: u32,
    pub threshold_mem_8bit: u32,
}

impl pb::Encode for HeapSizeThreshold {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.threshold_mem_dma != 0 { n += pb::len_varint(1, u64::from(self.threshold_mem_dma)); }
        if self.threshold_mem_8bit != 0 { n += pb::len_varint(2, u64::from(self.threshold_mem_8bit)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.threshold_mem_dma != 0 { w.varint(1, u64::from(self.threshold_mem_dma)); }
        if self.threshold_mem_8bit != 0 { w.varint(2, u64::from(self.threshold_mem_8bit)); }
    }
}

impl<'a> pb::Message<'a> for HeapSizeThreshold {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.threshold_mem_dma = field.uint32()?,
            2 => self.threshold_mem_8bit = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct MemInfo {
    pub free_size: u32,
    pub largest_free_block: u32,
}

impl pb::Encode for MemInfo {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.free_size != 0 { n += pb::len_varint(1, u64::from(self.free_size)); }
        if self.largest_free_block != 0 { n += pb::len_varint(2, u64::from(self.largest_free_block)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.free_size != 0 { w.varint(1, u64::from(self.free_size)); }
        if self.largest_free_block != 0 { w.varint(2, u64::from(self.largest_free_block)); }
    }
}

impl<'a> pb::Message<'a> for MemInfo {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.free_size = field.uint32()?,
            2 => self.largest_free_block = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct HeapInfo {
    pub mem_dma: Option<Box<MemInfo>>,
    pub mem_8bit: Option<Box<MemInfo>>,
}

impl pb::Encode for HeapInfo {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.mem_dma { n += pb::len_message(1, &**v); }
        if let Some(v) = &self.mem_8bit { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.mem_dma { w.message(1, &**v); }
        if let Some(v) = &self.mem_8bit { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for HeapInfo {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mem_dma = Some(Box::new(field.message()?)),
            2 => self.mem_8bit = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct ConnectedSTAList<'a> {
    pub mac: &'a [u8],
    pub rssi: i32,
}

impl pb::Encode for ConnectedSTAList<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.mac.is_empty() { n += pb::len_bytes(1, self.mac.len()); }
        if self.rssi != 0 { n += pb::len_varint(2, self.rssi as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.mac.is_empty() { w.bytes(1, self.mac); }
        if self.rssi != 0 { w.varint(2, self.rssi as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for ConnectedSTAList<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mac = field.bytes()?,
            2 => self.rssi = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct EapFastConfig {
    pub fast_provisioning: i32,
    pub fast_max_pac_list_len: i32,
    pub fast_pac_format_binary: bool,
}

impl pb::Encode for EapFastConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.fast_provisioning != 0 { n += pb::len_varint(1, self.fast_provisioning as i64 as u64); }
        if self.fast_max_pac_list_len != 0 { n += pb::len_varint(2, self.fast_max_pac_list_len as i64 as u64); }
        if self.fast_pac_format_binary { n += pb::len_varint(3, u64::from(self.fast_pac_format_binary)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.fast_provisioning != 0 { w.varint(1, self.fast_provisioning as i64 as u64); }
        if self.fast_max_pac_list_len != 0 { w.varint(2, self.fast_max_pac_list_len as i64 as u64); }
        if self.fast_pac_format_binary { w.varint(3, u64::from(self.fast_pac_format_binary)); }
    }
}

impl<'a> pb::Message<'a> for EapFastConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.fast_provisioning = field.int32()?,
            2 => self.fast_max_pac_list_len = field.int32()?,
            3 => self.fast_pac_format_binary = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGetMacAddress {
    pub mode: i32,
}

impl pb::Encode for RpcReqGetMacAddress {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.mode != 0 { n += pb::len_varint(1, self.mode as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.mode != 0 { w.varint(1, self.mode as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGetMacAddress {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mode = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGetMacAddress<'a> {
    pub mac: &'a [u8],
    pub resp: i32,
}

impl pb::Encode for RpcRespGetMacAddress<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.mac.is_empty() { n += pb::len_bytes(1, self.mac.len()); }
        if self.resp != 0 { n += pb::len_varint(2, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.mac.is_empty() { w.bytes(1, self.mac); }
        if self.resp != 0 { w.varint(2, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGetMacAddress<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mac = field.bytes()?,
            2 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGetMode {
}

impl pb::Encode for RpcReqGetMode {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqGetMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGetMode {
    pub mode: i32,
    pub resp: i32,
}

impl pb::Encode for RpcRespGetMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.mode != 0 { n += pb::len_varint(1, self.mode as i64 as u64); }
        if self.resp != 0 { n += pb::len_varint(2, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.mode != 0 { w.varint(1, self.mode as i64 as u64); }
        if self.resp != 0 { w.varint(2, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGetMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mode = field.int32()?,
            2 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSetMode {
    pub mode: i32,
}

impl pb::Encode for RpcReqSetMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.mode != 0 { n += pb::len_varint(1, self.mode as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.mode != 0 { w.varint(1, self.mode as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqSetMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mode = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSetMode {
    pub resp: i32,
}

impl pb::Encode for RpcRespSetMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSetMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGetPs {
}

impl pb::Encode for RpcReqGetPs {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqGetPs {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGetPs {
    pub resp: i32,
    pub r#type: i32,
}

impl pb::Encode for RpcRespGetPs {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.r#type != 0 { n += pb::len_varint(2, self.r#type as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.r#type != 0 { w.varint(2, self.r#type as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGetPs {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.r#type = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSetPs {
    pub r#type: i32,
}

impl pb::Encode for RpcReqSetPs {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.r#type != 0 { n += pb::len_varint(1, self.r#type as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.r#type != 0 { w.varint(1, self.r#type as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqSetPs {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.r#type = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSetPs {
    pub resp: i32,
}

impl pb::Encode for RpcRespSetPs {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSetPs {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSetMacAddress<'a> {
    pub mac: &'a [u8],
    pub mode: i32,
}

impl pb::Encode for RpcReqSetMacAddress<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.mac.is_empty() { n += pb::len_bytes(1, self.mac.len()); }
        if self.mode != 0 { n += pb::len_varint(2, self.mode as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.mac.is_empty() { w.bytes(1, self.mac); }
        if self.mode != 0 { w.varint(2, self.mode as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqSetMacAddress<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mac = field.bytes()?,
            2 => self.mode = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSetMacAddress {
    pub resp: i32,
}

impl pb::Encode for RpcRespSetMacAddress {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSetMacAddress {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqOTABegin {
}

impl pb::Encode for RpcReqOTABegin {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqOTABegin {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespOTABegin {
    pub resp: i32,
}

impl pb::Encode for RpcRespOTABegin {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespOTABegin {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqOTAWrite<'a> {
    pub ota_data: &'a [u8],
}

impl pb::Encode for RpcReqOTAWrite<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ota_data.is_empty() { n += pb::len_bytes(1, self.ota_data.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ota_data.is_empty() { w.bytes(1, self.ota_data); }
    }
}

impl<'a> pb::Message<'a> for RpcReqOTAWrite<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ota_data = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespOTAWrite {
    pub resp: i32,
}

impl pb::Encode for RpcRespOTAWrite {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespOTAWrite {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqOTAEnd {
}

impl pb::Encode for RpcReqOTAEnd {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqOTAEnd {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespOTAEnd {
    pub resp: i32,
}

impl pb::Encode for RpcRespOTAEnd {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespOTAEnd {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqOTAActivate {
}

impl pb::Encode for RpcReqOTAActivate {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqOTAActivate {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespOTAActivate {
    pub resp: i32,
}

impl pb::Encode for RpcRespOTAActivate {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespOTAActivate {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqAppGetDesc {
}

impl pb::Encode for RpcReqAppGetDesc {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqAppGetDesc {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespAppGetDesc<'a> {
    pub resp: i32,
    pub app_desc: Option<Box<EspAppDesc<'a>>>,
}

impl pb::Encode for RpcRespAppGetDesc<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.app_desc { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.app_desc { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespAppGetDesc<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.app_desc = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetMaxTxPower {
    pub power: i32,
}

impl pb::Encode for RpcReqWifiSetMaxTxPower {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.power != 0 { n += pb::len_varint(1, self.power as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.power != 0 { w.varint(1, self.power as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetMaxTxPower {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.power = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetMaxTxPower {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetMaxTxPower {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetMaxTxPower {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetMaxTxPower {
}

impl pb::Encode for RpcReqWifiGetMaxTxPower {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetMaxTxPower {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetMaxTxPower {
    pub power: i32,
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiGetMaxTxPower {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.power != 0 { n += pb::len_varint(1, self.power as i64 as u64); }
        if self.resp != 0 { n += pb::len_varint(2, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.power != 0 { w.varint(1, self.power as i64 as u64); }
        if self.resp != 0 { w.varint(2, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetMaxTxPower {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.power = field.int32()?,
            2 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqConfigHeartbeat {
    pub enable: bool,
    pub duration: i32,
}

impl pb::Encode for RpcReqConfigHeartbeat {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.enable { n += pb::len_varint(1, u64::from(self.enable)); }
        if self.duration != 0 { n += pb::len_varint(2, self.duration as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.enable { w.varint(1, u64::from(self.enable)); }
        if self.duration != 0 { w.varint(2, self.duration as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqConfigHeartbeat {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.enable = field.bool()?,
            2 => self.duration = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespConfigHeartbeat {
    pub resp: i32,
}

impl pb::Encode for RpcRespConfigHeartbeat {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespConfigHeartbeat {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiInit {
    pub cfg: Option<Box<WifiInitConfig>>,
}

impl pb::Encode for RpcReqWifiInit {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.cfg { n += pb::len_message(1, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.cfg { w.message(1, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiInit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.cfg = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiInit {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiInit {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiInit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiDeinit {
}

impl pb::Encode for RpcReqWifiDeinit {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiDeinit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiDeinit {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiDeinit {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiDeinit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetConfig<'a> {
    pub iface: i32,
    pub cfg: Option<Box<WifiConfig<'a>>>,
}

impl pb::Encode for RpcReqWifiSetConfig<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.iface != 0 { n += pb::len_varint(1, self.iface as i64 as u64); }
        if let Some(v) = &self.cfg { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.iface != 0 { w.varint(1, self.iface as i64 as u64); }
        if let Some(v) = &self.cfg { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetConfig<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.iface = field.int32()?,
            2 => self.cfg = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetConfig {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetConfig {
    pub iface: i32,
}

impl pb::Encode for RpcReqWifiGetConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.iface != 0 { n += pb::len_varint(1, self.iface as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.iface != 0 { w.varint(1, self.iface as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.iface = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetConfig<'a> {
    pub resp: i32,
    pub iface: i32,
    pub cfg: Option<Box<WifiConfig<'a>>>,
}

impl pb::Encode for RpcRespWifiGetConfig<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.iface != 0 { n += pb::len_varint(2, self.iface as i64 as u64); }
        if let Some(v) = &self.cfg { n += pb::len_message(3, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.iface != 0 { w.varint(2, self.iface as i64 as u64); }
        if let Some(v) = &self.cfg { w.message(3, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetConfig<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.iface = field.int32()?,
            3 => self.cfg = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiConnect {
}

impl pb::Encode for RpcReqWifiConnect {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiConnect {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiConnect {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiConnect {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiConnect {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiDisconnect {
}

impl pb::Encode for RpcReqWifiDisconnect {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiDisconnect {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiDisconnect {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiDisconnect {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiDisconnect {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStart {
}

impl pb::Encode for RpcReqWifiStart {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStart {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStart {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStart {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStart {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStop {
}

impl pb::Encode for RpcReqWifiStop {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStop {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStop {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStop {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStop {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiScanStart<'a> {
    pub config: Option<Box<WifiScanConfig<'a>>>,
    pub block: bool,
    pub config_set: i32,
}

impl pb::Encode for RpcReqWifiScanStart<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.config { n += pb::len_message(1, &**v); }
        if self.block { n += pb::len_varint(2, u64::from(self.block)); }
        if self.config_set != 0 { n += pb::len_varint(3, self.config_set as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.config { w.message(1, &**v); }
        if self.block { w.varint(2, u64::from(self.block)); }
        if self.config_set != 0 { w.varint(3, self.config_set as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiScanStart<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.config = Some(Box::new(field.message()?)),
            2 => self.block = field.bool()?,
            3 => self.config_set = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiScanStart {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiScanStart {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiScanStart {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiScanStop {
}

impl pb::Encode for RpcReqWifiScanStop {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiScanStop {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiScanStop {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiScanStop {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiScanStop {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiScanGetApNum {
}

impl pb::Encode for RpcReqWifiScanGetApNum {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiScanGetApNum {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiScanGetApNum {
    pub resp: i32,
    pub number: i32,
}

impl pb::Encode for RpcRespWifiScanGetApNum {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.number != 0 { n += pb::len_varint(2, self.number as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.number != 0 { w.varint(2, self.number as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiScanGetApNum {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.number = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiScanGetApRecords {
    pub number: i32,
}

impl pb::Encode for RpcReqWifiScanGetApRecords {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.number != 0 { n += pb::len_varint(1, self.number as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.number != 0 { w.varint(1, self.number as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiScanGetApRecords {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.number = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiScanGetApRecords<'a> {
    pub resp: i32,
    pub number: i32,
    pub ap_records: Vec<WifiApRecord<'a>>,
}

impl pb::Encode for RpcRespWifiScanGetApRecords<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.number != 0 { n += pb::len_varint(2, self.number as i64 as u64); }
        n += self.ap_records.iter().map(|v| pb::len_message(3, v)).sum::<usize>();
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.number != 0 { w.varint(2, self.number as i64 as u64); }
        for v in &self.ap_records { w.message(3, v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiScanGetApRecords<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.number = field.int32()?,
            3 => self.ap_records.push(field.message()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiScanGetApRecord {
}

impl pb::Encode for RpcReqWifiScanGetApRecord {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiScanGetApRecord {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiScanGetApRecord<'a> {
    pub resp: i32,
    pub ap_record: Option<Box<WifiApRecord<'a>>>,
}

impl pb::Encode for RpcRespWifiScanGetApRecord<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.ap_record { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.ap_record { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiScanGetApRecord<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.ap_record = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiClearApList {
}

impl pb::Encode for RpcReqWifiClearApList {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiClearApList {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiClearApList {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiClearApList {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiClearApList {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiRestore {
}

impl pb::Encode for RpcReqWifiRestore {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiRestore {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiRestore {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiRestore {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiRestore {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiClearFastConnect {
}

impl pb::Encode for RpcReqWifiClearFastConnect {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiClearFastConnect {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiClearFastConnect {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiClearFastConnect {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiClearFastConnect {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiDeauthSta {
    pub aid: i32,
}

impl pb::Encode for RpcReqWifiDeauthSta {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.aid != 0 { n += pb::len_varint(1, self.aid as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.aid != 0 { w.varint(1, self.aid as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiDeauthSta {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.aid = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiDeauthSta {
    pub resp: i32,
    pub aid: i32,
}

impl pb::Encode for RpcRespWifiDeauthSta {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.aid != 0 { n += pb::len_varint(2, self.aid as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.aid != 0 { w.varint(2, self.aid as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiDeauthSta {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.aid = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaGetApInfo {
}

impl pb::Encode for RpcReqWifiStaGetApInfo {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaGetApInfo {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaGetApInfo<'a> {
    pub resp: i32,
    pub ap_record: Option<Box<WifiApRecord<'a>>>,
}

impl pb::Encode for RpcRespWifiStaGetApInfo<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.ap_record { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.ap_record { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaGetApInfo<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.ap_record = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetProtocol {
    pub ifx: i32,
    pub protocol_bitmap: i32,
}

impl pb::Encode for RpcReqWifiSetProtocol {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        if self.protocol_bitmap != 0 { n += pb::len_varint(2, self.protocol_bitmap as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
        if self.protocol_bitmap != 0 { w.varint(2, self.protocol_bitmap as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetProtocol {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            2 => self.protocol_bitmap = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetProtocol {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetProtocol {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetProtocol {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetProtocol {
    pub ifx: i32,
}

impl pb::Encode for RpcReqWifiGetProtocol {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetProtocol {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetProtocol {
    pub resp: i32,
    pub protocol_bitmap: i32,
}

impl pb::Encode for RpcRespWifiGetProtocol {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.protocol_bitmap != 0 { n += pb::len_varint(2, self.protocol_bitmap as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.protocol_bitmap != 0 { w.varint(2, self.protocol_bitmap as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetProtocol {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.protocol_bitmap = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetBandwidth {
    pub ifx: i32,
    pub bw: i32,
}

impl pb::Encode for RpcReqWifiSetBandwidth {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        if self.bw != 0 { n += pb::len_varint(2, self.bw as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
        if self.bw != 0 { w.varint(2, self.bw as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetBandwidth {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            2 => self.bw = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetBandwidth {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetBandwidth {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetBandwidth {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetBandwidth {
    pub ifx: i32,
}

impl pb::Encode for RpcReqWifiGetBandwidth {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetBandwidth {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetBandwidth {
    pub resp: i32,
    pub bw: i32,
}

impl pb::Encode for RpcRespWifiGetBandwidth {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.bw != 0 { n += pb::len_varint(2, self.bw as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.bw != 0 { w.varint(2, self.bw as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetBandwidth {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.bw = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetChannel {
    pub primary: i32,
    pub second: i32,
}

impl pb::Encode for RpcReqWifiSetChannel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.primary != 0 { n += pb::len_varint(1, self.primary as i64 as u64); }
        if self.second != 0 { n += pb::len_varint(2, self.second as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.primary != 0 { w.varint(1, self.primary as i64 as u64); }
        if self.second != 0 { w.varint(2, self.second as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetChannel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.primary = field.int32()?,
            2 => self.second = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetChannel {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetChannel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetChannel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetChannel {
}

impl pb::Encode for RpcReqWifiGetChannel {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetChannel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetChannel {
    pub resp: i32,
    pub primary: i32,
    pub second: i32,
}

impl pb::Encode for RpcRespWifiGetChannel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.primary != 0 { n += pb::len_varint(2, self.primary as i64 as u64); }
        if self.second != 0 { n += pb::len_varint(3, self.second as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.primary != 0 { w.varint(2, self.primary as i64 as u64); }
        if self.second != 0 { w.varint(3, self.second as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetChannel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.primary = field.int32()?,
            3 => self.second = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetStorage {
    pub storage: i32,
}

impl pb::Encode for RpcReqWifiSetStorage {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.storage != 0 { n += pb::len_varint(1, self.storage as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.storage != 0 { w.varint(1, self.storage as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetStorage {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.storage = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetStorage {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetStorage {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetStorage {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetCountryCode<'a> {
    pub country: &'a [u8],
    pub ieee80211d_enabled: bool,
}

impl pb::Encode for RpcReqWifiSetCountryCode<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.country.is_empty() { n += pb::len_bytes(1, self.country.len()); }
        if self.ieee80211d_enabled { n += pb::len_varint(2, u64::from(self.ieee80211d_enabled)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.country.is_empty() { w.bytes(1, self.country); }
        if self.ieee80211d_enabled { w.varint(2, u64::from(self.ieee80211d_enabled)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetCountryCode<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.country = field.bytes()?,
            2 => self.ieee80211d_enabled = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetCountryCode {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetCountryCode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetCountryCode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetCountryCode {
}

impl pb::Encode for RpcReqWifiGetCountryCode {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetCountryCode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetCountryCode<'a> {
    pub resp: i32,
    pub country: &'a [u8],
}

impl pb::Encode for RpcRespWifiGetCountryCode<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if !self.country.is_empty() { n += pb::len_bytes(2, self.country.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if !self.country.is_empty() { w.bytes(2, self.country); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetCountryCode<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.country = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetCountry<'a> {
    pub country: Option<Box<WifiCountry<'a>>>,
}

impl pb::Encode for RpcReqWifiSetCountry<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.country { n += pb::len_message(1, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.country { w.message(1, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetCountry<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.country = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetCountry {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetCountry {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetCountry {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetCountry {
}

impl pb::Encode for RpcReqWifiGetCountry {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetCountry {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetCountry<'a> {
    pub resp: i32,
    pub country: Option<Box<WifiCountry<'a>>>,
}

impl pb::Encode for RpcRespWifiGetCountry<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.country { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.country { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetCountry<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.country = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiApGetStaList {
}

impl pb::Encode for RpcReqWifiApGetStaList {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiApGetStaList {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiApGetStaList<'a> {
    pub resp: i32,
    pub sta_list: Option<Box<WifiStaList<'a>>>,
}

impl pb::Encode for RpcRespWifiApGetStaList<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.sta_list { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.sta_list { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiApGetStaList<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.sta_list = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiApGetStaAid<'a> {
    pub mac: &'a [u8],
}

impl pb::Encode for RpcReqWifiApGetStaAid<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.mac.is_empty() { n += pb::len_bytes(1, self.mac.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.mac.is_empty() { w.bytes(1, self.mac); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiApGetStaAid<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.mac = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaGetNegotiatedPhymode {
}

impl pb::Encode for RpcReqWifiStaGetNegotiatedPhymode {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaGetNegotiatedPhymode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaGetNegotiatedPhymode {
    pub resp: i32,
    pub phymode: u32,
}

impl pb::Encode for RpcRespWifiStaGetNegotiatedPhymode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.phymode != 0 { n += pb::len_varint(2, u64::from(self.phymode)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.phymode != 0 { w.varint(2, u64::from(self.phymode)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaGetNegotiatedPhymode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.phymode = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiApGetStaAid {
    pub resp: i32,
    pub aid: u32,
}

impl pb::Encode for RpcRespWifiApGetStaAid {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.aid != 0 { n += pb::len_varint(2, u64::from(self.aid)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.aid != 0 { w.varint(2, u64::from(self.aid)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiApGetStaAid {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.aid = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaGetRssi {
}

impl pb::Encode for RpcReqWifiStaGetRssi {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaGetRssi {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaGetRssi {
    pub resp: i32,
    pub rssi: i32,
}

impl pb::Encode for RpcRespWifiStaGetRssi {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.rssi != 0 { n += pb::len_varint(2, self.rssi as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.rssi != 0 { w.varint(2, self.rssi as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaGetRssi {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.rssi = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiScanParams {
    pub cmd: RpcCmd,
    pub config: Option<Box<WifiScanDefaultParams>>,
    pub is_config_null: bool,
}

impl pb::Encode for RpcReqWifiScanParams {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.cmd.0 != 0 { n += pb::len_varint(1, self.cmd.0 as i64 as u64); }
        if let Some(v) = &self.config { n += pb::len_message(2, &**v); }
        if self.is_config_null { n += pb::len_varint(3, u64::from(self.is_config_null)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.cmd.0 != 0 { w.varint(1, self.cmd.0 as i64 as u64); }
        if let Some(v) = &self.config { w.message(2, &**v); }
        if self.is_config_null { w.varint(3, u64::from(self.is_config_null)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiScanParams {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.cmd = RpcCmd(field.int32()?),
            2 => self.config = Some(Box::new(field.message()?)),
            3 => self.is_config_null = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiScanParams {
    pub resp: i32,
    pub config: Option<Box<WifiScanDefaultParams>>,
}

impl pb::Encode for RpcRespWifiScanParams {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.config { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.config { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiScanParams {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.config = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaGetAid {
}

impl pb::Encode for RpcReqWifiStaGetAid {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaGetAid {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaGetAid {
    pub resp: i32,
    pub aid: u32,
}

impl pb::Encode for RpcRespWifiStaGetAid {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.aid != 0 { n += pb::len_varint(2, u64::from(self.aid)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.aid != 0 { w.varint(2, u64::from(self.aid)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaGetAid {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.aid = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetProtocols {
    pub ifx: i32,
    pub protocols: Option<Box<WifiProtocols>>,
}

impl pb::Encode for RpcReqWifiSetProtocols {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        if let Some(v) = &self.protocols { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
        if let Some(v) = &self.protocols { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetProtocols {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            2 => self.protocols = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetProtocols {
    pub resp: i32,
    pub ifx: u32,
}

impl pb::Encode for RpcRespWifiSetProtocols {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { n += pb::len_varint(2, u64::from(self.ifx)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { w.varint(2, u64::from(self.ifx)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetProtocols {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.ifx = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetProtocols {
    pub ifx: i32,
}

impl pb::Encode for RpcReqWifiGetProtocols {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetProtocols {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetProtocols {
    pub resp: i32,
    pub ifx: i32,
    pub protocols: Option<Box<WifiProtocols>>,
}

impl pb::Encode for RpcRespWifiGetProtocols {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { n += pb::len_varint(2, self.ifx as i64 as u64); }
        if let Some(v) = &self.protocols { n += pb::len_message(3, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { w.varint(2, self.ifx as i64 as u64); }
        if let Some(v) = &self.protocols { w.message(3, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetProtocols {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.ifx = field.int32()?,
            3 => self.protocols = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetBandwidths {
    pub ifx: i32,
    pub bandwidths: Option<Box<WifiBandwidths>>,
}

impl pb::Encode for RpcReqWifiSetBandwidths {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        if let Some(v) = &self.bandwidths { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
        if let Some(v) = &self.bandwidths { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetBandwidths {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            2 => self.bandwidths = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetBandwidths {
    pub resp: i32,
    pub ifx: i32,
}

impl pb::Encode for RpcRespWifiSetBandwidths {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { n += pb::len_varint(2, self.ifx as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { w.varint(2, self.ifx as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetBandwidths {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.ifx = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetBandwidths {
    pub ifx: i32,
}

impl pb::Encode for RpcReqWifiGetBandwidths {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, self.ifx as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, self.ifx as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetBandwidths {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetBandwidths {
    pub resp: i32,
    pub ifx: i32,
    pub bandwidths: Option<Box<WifiBandwidths>>,
}

impl pb::Encode for RpcRespWifiGetBandwidths {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { n += pb::len_varint(2, self.ifx as i64 as u64); }
        if let Some(v) = &self.bandwidths { n += pb::len_message(3, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.ifx != 0 { w.varint(2, self.ifx as i64 as u64); }
        if let Some(v) = &self.bandwidths { w.message(3, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetBandwidths {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.ifx = field.int32()?,
            3 => self.bandwidths = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetBand {
    pub band: u32,
}

impl pb::Encode for RpcReqWifiSetBand {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.band != 0 { n += pb::len_varint(1, u64::from(self.band)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.band != 0 { w.varint(1, u64::from(self.band)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetBand {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.band = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetBand {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetBand {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetBand {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetBand {
}

impl pb::Encode for RpcReqWifiGetBand {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetBand {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetBand {
    pub resp: i32,
    pub band: u32,
}

impl pb::Encode for RpcRespWifiGetBand {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.band != 0 { n += pb::len_varint(2, u64::from(self.band)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.band != 0 { w.varint(2, u64::from(self.band)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetBand {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.band = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetBandMode {
    pub bandmode: u32,
}

impl pb::Encode for RpcReqWifiSetBandMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.bandmode != 0 { n += pb::len_varint(1, u64::from(self.bandmode)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.bandmode != 0 { w.varint(1, u64::from(self.bandmode)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetBandMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.bandmode = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetBandMode {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetBandMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetBandMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetBandMode {
}

impl pb::Encode for RpcReqWifiGetBandMode {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetBandMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetBandMode {
    pub resp: i32,
    pub bandmode: u32,
}

impl pb::Encode for RpcRespWifiGetBandMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.bandmode != 0 { n += pb::len_varint(2, u64::from(self.bandmode)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.bandmode != 0 { w.varint(2, u64::from(self.bandmode)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetBandMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.bandmode = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetInactiveTime {
    pub ifx: u32,
    pub sec: u32,
}

impl pb::Encode for RpcReqWifiSetInactiveTime {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, u64::from(self.ifx)); }
        if self.sec != 0 { n += pb::len_varint(2, u64::from(self.sec)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, u64::from(self.ifx)); }
        if self.sec != 0 { w.varint(2, u64::from(self.sec)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetInactiveTime {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.uint32()?,
            2 => self.sec = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetInactiveTime {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetInactiveTime {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetInactiveTime {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiGetInactiveTime {
    pub ifx: u32,
}

impl pb::Encode for RpcReqWifiGetInactiveTime {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.ifx != 0 { n += pb::len_varint(1, u64::from(self.ifx)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.ifx != 0 { w.varint(1, u64::from(self.ifx)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiGetInactiveTime {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ifx = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiGetInactiveTime {
    pub resp: i32,
    pub sec: u32,
}

impl pb::Encode for RpcRespWifiGetInactiveTime {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.sec != 0 { n += pb::len_varint(2, u64::from(self.sec)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.sec != 0 { w.varint(2, u64::from(self.sec)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiGetInactiveTime {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.sec = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaItwtSetup {
    pub setup_config: Option<Box<WifiItwtSetupConfig>>,
}

impl pb::Encode for RpcReqWifiStaItwtSetup {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.setup_config { n += pb::len_message(1, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.setup_config { w.message(1, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaItwtSetup {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.setup_config = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaItwtSetup {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaItwtSetup {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaItwtSetup {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaItwtTeardown {
    pub flow_id: i32,
}

impl pb::Encode for RpcReqWifiStaItwtTeardown {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.flow_id != 0 { n += pb::len_varint(1, self.flow_id as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.flow_id != 0 { w.varint(1, self.flow_id as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaItwtTeardown {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.flow_id = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaItwtTeardown {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaItwtTeardown {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaItwtTeardown {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaItwtSuspend {
    pub flow_id: i32,
    pub suspend_time_ms: i32,
}

impl pb::Encode for RpcReqWifiStaItwtSuspend {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.flow_id != 0 { n += pb::len_varint(1, self.flow_id as i64 as u64); }
        if self.suspend_time_ms != 0 { n += pb::len_varint(2, self.suspend_time_ms as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.flow_id != 0 { w.varint(1, self.flow_id as i64 as u64); }
        if self.suspend_time_ms != 0 { w.varint(2, self.suspend_time_ms as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaItwtSuspend {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.flow_id = field.int32()?,
            2 => self.suspend_time_ms = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaItwtSuspend {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaItwtSuspend {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaItwtSuspend {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaItwtGetFlowIdStatus {
}

impl pb::Encode for RpcReqWifiStaItwtGetFlowIdStatus {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaItwtGetFlowIdStatus {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaItwtGetFlowIdStatus {
    pub resp: i32,
    pub flow_id_bitmap: i32,
}

impl pb::Encode for RpcRespWifiStaItwtGetFlowIdStatus {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.flow_id_bitmap != 0 { n += pb::len_varint(2, self.flow_id_bitmap as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.flow_id_bitmap != 0 { w.varint(2, self.flow_id_bitmap as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaItwtGetFlowIdStatus {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.flow_id_bitmap = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaItwtSendProbeReq {
    pub timeout_ms: i32,
}

impl pb::Encode for RpcReqWifiStaItwtSendProbeReq {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.timeout_ms != 0 { n += pb::len_varint(1, self.timeout_ms as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.timeout_ms != 0 { w.varint(1, self.timeout_ms as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaItwtSendProbeReq {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.timeout_ms = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaItwtSendProbeReq {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaItwtSendProbeReq {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaItwtSendProbeReq {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaItwtSetTargetWakeTimeOffset {
    pub offset_us: i32,
}

impl pb::Encode for RpcReqWifiStaItwtSetTargetWakeTimeOffset {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.offset_us != 0 { n += pb::len_varint(1, self.offset_us as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.offset_us != 0 { w.varint(1, self.offset_us as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaItwtSetTargetWakeTimeOffset {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.offset_us = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaItwtSetTargetWakeTimeOffset {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaItwtSetTargetWakeTimeOffset {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaItwtSetTargetWakeTimeOffset {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaTwtConfig {
    pub config: Option<Box<WifiTwtConfig>>,
}

impl pb::Encode for RpcReqWifiStaTwtConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.config { n += pb::len_message(1, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.config { w.message(1, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaTwtConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.config = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaTwtConfig {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaTwtConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaTwtConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGetCoprocessorFwVersion {
}

impl pb::Encode for RpcReqGetCoprocessorFwVersion {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqGetCoprocessorFwVersion {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGetCoprocessorFwVersion<'a> {
    pub resp: i32,
    pub major1: u32,
    pub minor1: u32,
    pub patch1: u32,
    pub revision: i32,
    pub prerelease: i32,
    pub build: i32,
    pub chip_id: u32,
    pub idf_target: &'a [u8],
}

impl pb::Encode for RpcRespGetCoprocessorFwVersion<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.major1 != 0 { n += pb::len_varint(2, u64::from(self.major1)); }
        if self.minor1 != 0 { n += pb::len_varint(3, u64::from(self.minor1)); }
        if self.patch1 != 0 { n += pb::len_varint(4, u64::from(self.patch1)); }
        if self.revision != 0 { n += pb::len_varint(5, self.revision as i64 as u64); }
        if self.prerelease != 0 { n += pb::len_varint(6, self.prerelease as i64 as u64); }
        if self.build != 0 { n += pb::len_varint(7, self.build as i64 as u64); }
        if self.chip_id != 0 { n += pb::len_varint(8, u64::from(self.chip_id)); }
        if !self.idf_target.is_empty() { n += pb::len_bytes(9, self.idf_target.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.major1 != 0 { w.varint(2, u64::from(self.major1)); }
        if self.minor1 != 0 { w.varint(3, u64::from(self.minor1)); }
        if self.patch1 != 0 { w.varint(4, u64::from(self.patch1)); }
        if self.revision != 0 { w.varint(5, self.revision as i64 as u64); }
        if self.prerelease != 0 { w.varint(6, self.prerelease as i64 as u64); }
        if self.build != 0 { w.varint(7, self.build as i64 as u64); }
        if self.chip_id != 0 { w.varint(8, u64::from(self.chip_id)); }
        if !self.idf_target.is_empty() { w.bytes(9, self.idf_target); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGetCoprocessorFwVersion<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.major1 = field.uint32()?,
            3 => self.minor1 = field.uint32()?,
            4 => self.patch1 = field.uint32()?,
            5 => self.revision = field.int32()?,
            6 => self.prerelease = field.int32()?,
            7 => self.build = field.int32()?,
            8 => self.chip_id = field.uint32()?,
            9 => self.idf_target = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSetDhcpDnsStatus<'a> {
    pub iface: i32,
    pub net_link_up: i32,
    pub dhcp_up: i32,
    pub dhcp_ip: &'a [u8],
    pub dhcp_nm: &'a [u8],
    pub dhcp_gw: &'a [u8],
    pub dns_up: i32,
    pub dns_ip: &'a [u8],
    pub dns_type: i32,
}

impl pb::Encode for RpcReqSetDhcpDnsStatus<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.iface != 0 { n += pb::len_varint(1, self.iface as i64 as u64); }
        if self.net_link_up != 0 { n += pb::len_varint(2, self.net_link_up as i64 as u64); }
        if self.dhcp_up != 0 { n += pb::len_varint(3, self.dhcp_up as i64 as u64); }
        if !self.dhcp_ip.is_empty() { n += pb::len_bytes(4, self.dhcp_ip.len()); }
        if !self.dhcp_nm.is_empty() { n += pb::len_bytes(5, self.dhcp_nm.len()); }
        if !self.dhcp_gw.is_empty() { n += pb::len_bytes(6, self.dhcp_gw.len()); }
        if self.dns_up != 0 { n += pb::len_varint(7, self.dns_up as i64 as u64); }
        if !self.dns_ip.is_empty() { n += pb::len_bytes(8, self.dns_ip.len()); }
        if self.dns_type != 0 { n += pb::len_varint(9, self.dns_type as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.iface != 0 { w.varint(1, self.iface as i64 as u64); }
        if self.net_link_up != 0 { w.varint(2, self.net_link_up as i64 as u64); }
        if self.dhcp_up != 0 { w.varint(3, self.dhcp_up as i64 as u64); }
        if !self.dhcp_ip.is_empty() { w.bytes(4, self.dhcp_ip); }
        if !self.dhcp_nm.is_empty() { w.bytes(5, self.dhcp_nm); }
        if !self.dhcp_gw.is_empty() { w.bytes(6, self.dhcp_gw); }
        if self.dns_up != 0 { w.varint(7, self.dns_up as i64 as u64); }
        if !self.dns_ip.is_empty() { w.bytes(8, self.dns_ip); }
        if self.dns_type != 0 { w.varint(9, self.dns_type as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqSetDhcpDnsStatus<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.iface = field.int32()?,
            2 => self.net_link_up = field.int32()?,
            3 => self.dhcp_up = field.int32()?,
            4 => self.dhcp_ip = field.bytes()?,
            5 => self.dhcp_nm = field.bytes()?,
            6 => self.dhcp_gw = field.bytes()?,
            7 => self.dns_up = field.int32()?,
            8 => self.dns_ip = field.bytes()?,
            9 => self.dns_type = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSetDhcpDnsStatus {
    pub resp: i32,
}

impl pb::Encode for RpcRespSetDhcpDnsStatus {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSetDhcpDnsStatus {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGetDhcpDnsStatus {
    pub iface: i32,
}

impl pb::Encode for RpcReqGetDhcpDnsStatus {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.iface != 0 { n += pb::len_varint(1, self.iface as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.iface != 0 { w.varint(1, self.iface as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGetDhcpDnsStatus {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.iface = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGetDhcpDnsStatus<'a> {
    pub iface: i32,
    pub net_link_up: i32,
    pub dhcp_up: i32,
    pub dhcp_ip: &'a [u8],
    pub dhcp_nm: &'a [u8],
    pub dhcp_gw: &'a [u8],
    pub dns_up: i32,
    pub dns_ip: &'a [u8],
    pub dns_type: i32,
    pub resp: i32,
}

impl pb::Encode for RpcRespGetDhcpDnsStatus<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.iface != 0 { n += pb::len_varint(1, self.iface as i64 as u64); }
        if self.net_link_up != 0 { n += pb::len_varint(2, self.net_link_up as i64 as u64); }
        if self.dhcp_up != 0 { n += pb::len_varint(3, self.dhcp_up as i64 as u64); }
        if !self.dhcp_ip.is_empty() { n += pb::len_bytes(4, self.dhcp_ip.len()); }
        if !self.dhcp_nm.is_empty() { n += pb::len_bytes(5, self.dhcp_nm.len()); }
        if !self.dhcp_gw.is_empty() { n += pb::len_bytes(6, self.dhcp_gw.len()); }
        if self.dns_up != 0 { n += pb::len_varint(7, self.dns_up as i64 as u64); }
        if !self.dns_ip.is_empty() { n += pb::len_bytes(8, self.dns_ip.len()); }
        if self.dns_type != 0 { n += pb::len_varint(9, self.dns_type as i64 as u64); }
        if self.resp != 0 { n += pb::len_varint(10, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.iface != 0 { w.varint(1, self.iface as i64 as u64); }
        if self.net_link_up != 0 { w.varint(2, self.net_link_up as i64 as u64); }
        if self.dhcp_up != 0 { w.varint(3, self.dhcp_up as i64 as u64); }
        if !self.dhcp_ip.is_empty() { w.bytes(4, self.dhcp_ip); }
        if !self.dhcp_nm.is_empty() { w.bytes(5, self.dhcp_nm); }
        if !self.dhcp_gw.is_empty() { w.bytes(6, self.dhcp_gw); }
        if self.dns_up != 0 { w.varint(7, self.dns_up as i64 as u64); }
        if !self.dns_ip.is_empty() { w.bytes(8, self.dns_ip); }
        if self.dns_type != 0 { w.varint(9, self.dns_type as i64 as u64); }
        if self.resp != 0 { w.varint(10, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGetDhcpDnsStatus<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.iface = field.int32()?,
            2 => self.net_link_up = field.int32()?,
            3 => self.dhcp_up = field.int32()?,
            4 => self.dhcp_ip = field.bytes()?,
            5 => self.dhcp_nm = field.bytes()?,
            6 => self.dhcp_gw = field.bytes()?,
            7 => self.dns_up = field.int32()?,
            8 => self.dns_ip = field.bytes()?,
            9 => self.dns_type = field.int32()?,
            10 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSuppDppInit {
    pub cb: bool,
}

impl pb::Encode for RpcReqSuppDppInit {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.cb { n += pb::len_varint(1, u64::from(self.cb)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.cb { w.varint(1, u64::from(self.cb)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqSuppDppInit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.cb = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSuppDppInit {
    pub resp: i32,
}

impl pb::Encode for RpcRespSuppDppInit {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSuppDppInit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSuppDppDeinit {
}

impl pb::Encode for RpcReqSuppDppDeinit {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqSuppDppDeinit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSuppDppDeinit {
    pub resp: i32,
}

impl pb::Encode for RpcRespSuppDppDeinit {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSuppDppDeinit {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSuppDppBootstrapGen<'a> {
    pub chan_list: &'a [u8],
    pub r#type: i32,
    pub key: &'a [u8],
    pub info: &'a [u8],
}

impl pb::Encode for RpcReqSuppDppBootstrapGen<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.chan_list.is_empty() { n += pb::len_bytes(1, self.chan_list.len()); }
        if self.r#type != 0 { n += pb::len_varint(2, self.r#type as i64 as u64); }
        if !self.key.is_empty() { n += pb::len_bytes(3, self.key.len()); }
        if !self.info.is_empty() { n += pb::len_bytes(4, self.info.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.chan_list.is_empty() { w.bytes(1, self.chan_list); }
        if self.r#type != 0 { w.varint(2, self.r#type as i64 as u64); }
        if !self.key.is_empty() { w.bytes(3, self.key); }
        if !self.info.is_empty() { w.bytes(4, self.info); }
    }
}

impl<'a> pb::Message<'a> for RpcReqSuppDppBootstrapGen<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.chan_list = field.bytes()?,
            2 => self.r#type = field.int32()?,
            3 => self.key = field.bytes()?,
            4 => self.info = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSuppDppBootstrapGen {
    pub resp: i32,
}

impl pb::Encode for RpcRespSuppDppBootstrapGen {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSuppDppBootstrapGen {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSuppDppStartListen {
}

impl pb::Encode for RpcReqSuppDppStartListen {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqSuppDppStartListen {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSuppDppStartListen {
    pub resp: i32,
}

impl pb::Encode for RpcRespSuppDppStartListen {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSuppDppStartListen {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqSuppDppStopListen {
}

impl pb::Encode for RpcReqSuppDppStopListen {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqSuppDppStopListen {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespSuppDppStopListen {
    pub resp: i32,
}

impl pb::Encode for RpcRespSuppDppStopListen {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespSuppDppStopListen {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqIfaceMacAddrSetGet<'a> {
    pub set: bool,
    pub r#type: u32,
    pub mac: &'a [u8],
}

impl pb::Encode for RpcReqIfaceMacAddrSetGet<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.set { n += pb::len_varint(1, u64::from(self.set)); }
        if self.r#type != 0 { n += pb::len_varint(2, u64::from(self.r#type)); }
        if !self.mac.is_empty() { n += pb::len_bytes(3, self.mac.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.set { w.varint(1, u64::from(self.set)); }
        if self.r#type != 0 { w.varint(2, u64::from(self.r#type)); }
        if !self.mac.is_empty() { w.bytes(3, self.mac); }
    }
}

impl<'a> pb::Message<'a> for RpcReqIfaceMacAddrSetGet<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.set = field.bool()?,
            2 => self.r#type = field.uint32()?,
            3 => self.mac = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespIfaceMacAddrSetGet<'a> {
    pub resp: i32,
    pub set: bool,
    pub r#type: u32,
    pub mac: &'a [u8],
}

impl pb::Encode for RpcRespIfaceMacAddrSetGet<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.set { n += pb::len_varint(2, u64::from(self.set)); }
        if self.r#type != 0 { n += pb::len_varint(3, u64::from(self.r#type)); }
        if !self.mac.is_empty() { n += pb::len_bytes(4, self.mac.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.set { w.varint(2, u64::from(self.set)); }
        if self.r#type != 0 { w.varint(3, u64::from(self.r#type)); }
        if !self.mac.is_empty() { w.bytes(4, self.mac); }
    }
}

impl<'a> pb::Message<'a> for RpcRespIfaceMacAddrSetGet<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.set = field.bool()?,
            3 => self.r#type = field.uint32()?,
            4 => self.mac = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqIfaceMacAddrLenGet {
    pub r#type: u32,
}

impl pb::Encode for RpcReqIfaceMacAddrLenGet {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.r#type != 0 { n += pb::len_varint(1, u64::from(self.r#type)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.r#type != 0 { w.varint(1, u64::from(self.r#type)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqIfaceMacAddrLenGet {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.r#type = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespIfaceMacAddrLenGet {
    pub resp: i32,
    pub r#type: u32,
    pub len: u32,
}

impl pb::Encode for RpcRespIfaceMacAddrLenGet {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.r#type != 0 { n += pb::len_varint(2, u64::from(self.r#type)); }
        if self.len != 0 { n += pb::len_varint(3, u64::from(self.len)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.r#type != 0 { w.varint(2, u64::from(self.r#type)); }
        if self.len != 0 { w.varint(3, u64::from(self.len)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespIfaceMacAddrLenGet {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.r#type = field.uint32()?,
            3 => self.len = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqFeatureControl {
    pub feature: RpcFeature,
    pub command: RpcFeatureCommand,
    pub option: RpcFeatureOption,
}

impl pb::Encode for RpcReqFeatureControl {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.feature.0 != 0 { n += pb::len_varint(1, self.feature.0 as i64 as u64); }
        if self.command.0 != 0 { n += pb::len_varint(2, self.command.0 as i64 as u64); }
        if self.option.0 != 0 { n += pb::len_varint(3, self.option.0 as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.feature.0 != 0 { w.varint(1, self.feature.0 as i64 as u64); }
        if self.command.0 != 0 { w.varint(2, self.command.0 as i64 as u64); }
        if self.option.0 != 0 { w.varint(3, self.option.0 as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqFeatureControl {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.feature = RpcFeature(field.int32()?),
            2 => self.command = RpcFeatureCommand(field.int32()?),
            3 => self.option = RpcFeatureOption(field.int32()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespFeatureControl {
    pub resp: i32,
    pub feature: RpcFeature,
    pub command: RpcFeatureCommand,
    pub option: RpcFeatureOption,
}

impl pb::Encode for RpcRespFeatureControl {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.feature.0 != 0 { n += pb::len_varint(2, self.feature.0 as i64 as u64); }
        if self.command.0 != 0 { n += pb::len_varint(3, self.command.0 as i64 as u64); }
        if self.option.0 != 0 { n += pb::len_varint(4, self.option.0 as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.feature.0 != 0 { w.varint(2, self.feature.0 as i64 as u64); }
        if self.command.0 != 0 { w.varint(3, self.command.0 as i64 as u64); }
        if self.option.0 != 0 { w.varint(4, self.option.0 as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespFeatureControl {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.feature = RpcFeature(field.int32()?),
            3 => self.command = RpcFeatureCommand(field.int32()?),
            4 => self.option = RpcFeatureOption(field.int32()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqMemMonitor {
    pub config: RpcMemMonitorConfig,
    pub report_always: bool,
    pub interval_sec: u32,
    pub internal: Option<Box<HeapSizeThreshold>>,
    pub external: Option<Box<HeapSizeThreshold>>,
}

impl pb::Encode for RpcReqMemMonitor {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.config.0 != 0 { n += pb::len_varint(1, self.config.0 as i64 as u64); }
        if self.report_always { n += pb::len_varint(2, u64::from(self.report_always)); }
        if self.interval_sec != 0 { n += pb::len_varint(3, u64::from(self.interval_sec)); }
        if let Some(v) = &self.internal { n += pb::len_message(4, &**v); }
        if let Some(v) = &self.external { n += pb::len_message(5, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.config.0 != 0 { w.varint(1, self.config.0 as i64 as u64); }
        if self.report_always { w.varint(2, u64::from(self.report_always)); }
        if self.interval_sec != 0 { w.varint(3, u64::from(self.interval_sec)); }
        if let Some(v) = &self.internal { w.message(4, &**v); }
        if let Some(v) = &self.external { w.message(5, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqMemMonitor {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.config = RpcMemMonitorConfig(field.int32()?),
            2 => self.report_always = field.bool()?,
            3 => self.interval_sec = field.uint32()?,
            4 => self.internal = Some(Box::new(field.message()?)),
            5 => self.external = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespMemMonitor {
    pub resp: i32,
    pub config: RpcMemMonitorConfig,
    pub report_always: bool,
    pub interval_sec: u32,
    pub curr_total_heap_size: u32,
    pub curr_internal: Option<Box<HeapInfo>>,
    pub curr_external: Option<Box<HeapInfo>>,
}

impl pb::Encode for RpcRespMemMonitor {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.config.0 != 0 { n += pb::len_varint(2, self.config.0 as i64 as u64); }
        if self.report_always { n += pb::len_varint(3, u64::from(self.report_always)); }
        if self.interval_sec != 0 { n += pb::len_varint(4, u64::from(self.interval_sec)); }
        if self.curr_total_heap_size != 0 { n += pb::len_varint(5, u64::from(self.curr_total_heap_size)); }
        if let Some(v) = &self.curr_internal { n += pb::len_message(6, &**v); }
        if let Some(v) = &self.curr_external { n += pb::len_message(7, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.config.0 != 0 { w.varint(2, self.config.0 as i64 as u64); }
        if self.report_always { w.varint(3, u64::from(self.report_always)); }
        if self.interval_sec != 0 { w.varint(4, u64::from(self.interval_sec)); }
        if self.curr_total_heap_size != 0 { w.varint(5, u64::from(self.curr_total_heap_size)); }
        if let Some(v) = &self.curr_internal { w.message(6, &**v); }
        if let Some(v) = &self.curr_external { w.message(7, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcRespMemMonitor {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.config = RpcMemMonitorConfig(field.int32()?),
            3 => self.report_always = field.bool()?,
            4 => self.interval_sec = field.uint32()?,
            5 => self.curr_total_heap_size = field.uint32()?,
            6 => self.curr_internal = Some(Box::new(field.message()?)),
            7 => self.curr_external = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventWifiEventNoArgs {
    pub resp: i32,
    pub event_id: i32,
}

impl pb::Encode for RpcEventWifiEventNoArgs {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.event_id != 0 { n += pb::len_varint(2, self.event_id as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.event_id != 0 { w.varint(2, self.event_id as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcEventWifiEventNoArgs {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.event_id = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventESPInit<'a> {
    pub init_data: &'a [u8],
    pub cp_reset_reason: u32,
}

impl pb::Encode for RpcEventESPInit<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.init_data.is_empty() { n += pb::len_bytes(1, self.init_data.len()); }
        if self.cp_reset_reason != 0 { n += pb::len_varint(2, u64::from(self.cp_reset_reason)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.init_data.is_empty() { w.bytes(1, self.init_data); }
        if self.cp_reset_reason != 0 { w.varint(2, u64::from(self.cp_reset_reason)); }
    }
}

impl<'a> pb::Message<'a> for RpcEventESPInit<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.init_data = field.bytes()?,
            2 => self.cp_reset_reason = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventHeartbeat {
    pub hb_num: i32,
}

impl pb::Encode for RpcEventHeartbeat {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.hb_num != 0 { n += pb::len_varint(1, self.hb_num as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.hb_num != 0 { w.varint(1, self.hb_num as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcEventHeartbeat {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.hb_num = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventAPStaDisconnected<'a> {
    pub resp: i32,
    pub mac: &'a [u8],
    pub aid: u32,
    pub is_mesh_child: bool,
    pub reason: u32,
}

impl pb::Encode for RpcEventAPStaDisconnected<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if !self.mac.is_empty() { n += pb::len_bytes(2, self.mac.len()); }
        if self.aid != 0 { n += pb::len_varint(3, u64::from(self.aid)); }
        if self.is_mesh_child { n += pb::len_varint(4, u64::from(self.is_mesh_child)); }
        if self.reason != 0 { n += pb::len_varint(5, u64::from(self.reason)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if !self.mac.is_empty() { w.bytes(2, self.mac); }
        if self.aid != 0 { w.varint(3, u64::from(self.aid)); }
        if self.is_mesh_child { w.varint(4, u64::from(self.is_mesh_child)); }
        if self.reason != 0 { w.varint(5, u64::from(self.reason)); }
    }
}

impl<'a> pb::Message<'a> for RpcEventAPStaDisconnected<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.mac = field.bytes()?,
            3 => self.aid = field.uint32()?,
            4 => self.is_mesh_child = field.bool()?,
            5 => self.reason = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventAPStaConnected<'a> {
    pub resp: i32,
    pub mac: &'a [u8],
    pub aid: u32,
    pub is_mesh_child: bool,
}

impl pb::Encode for RpcEventAPStaConnected<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if !self.mac.is_empty() { n += pb::len_bytes(2, self.mac.len()); }
        if self.aid != 0 { n += pb::len_varint(3, u64::from(self.aid)); }
        if self.is_mesh_child { n += pb::len_varint(4, u64::from(self.is_mesh_child)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if !self.mac.is_empty() { w.bytes(2, self.mac); }
        if self.aid != 0 { w.varint(3, u64::from(self.aid)); }
        if self.is_mesh_child { w.varint(4, u64::from(self.is_mesh_child)); }
    }
}

impl<'a> pb::Message<'a> for RpcEventAPStaConnected<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.mac = field.bytes()?,
            3 => self.aid = field.uint32()?,
            4 => self.is_mesh_child = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaScanDone {
    pub resp: i32,
    pub scan_done: Option<Box<WifiEventStaScanDone>>,
}

impl pb::Encode for RpcEventStaScanDone {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.scan_done { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.scan_done { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcEventStaScanDone {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.scan_done = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaConnected<'a> {
    pub resp: i32,
    pub sta_connected: Option<Box<WifiEventStaConnected<'a>>>,
}

impl pb::Encode for RpcEventStaConnected<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.sta_connected { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.sta_connected { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcEventStaConnected<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.sta_connected = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaDisconnected<'a> {
    pub resp: i32,
    pub sta_disconnected: Option<Box<WifiEventStaDisconnected<'a>>>,
}

impl pb::Encode for RpcEventStaDisconnected<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.sta_disconnected { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.sta_disconnected { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcEventStaDisconnected<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.sta_disconnected = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcGpioConfig {
    pub pin_bit_mask: u64,
    pub mode: RpcGpioMode,
    pub pull_up_en: bool,
    pub pull_down_en: bool,
    pub intr_type: i32,
}

impl pb::Encode for RpcGpioConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.pin_bit_mask != 0 { n += pb::len_varint(1, self.pin_bit_mask); }
        if self.mode.0 != 0 { n += pb::len_varint(2, self.mode.0 as i64 as u64); }
        if self.pull_up_en { n += pb::len_varint(3, u64::from(self.pull_up_en)); }
        if self.pull_down_en { n += pb::len_varint(4, u64::from(self.pull_down_en)); }
        if self.intr_type != 0 { n += pb::len_varint(5, self.intr_type as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.pin_bit_mask != 0 { w.varint(1, self.pin_bit_mask); }
        if self.mode.0 != 0 { w.varint(2, self.mode.0 as i64 as u64); }
        if self.pull_up_en { w.varint(3, u64::from(self.pull_up_en)); }
        if self.pull_down_en { w.varint(4, u64::from(self.pull_down_en)); }
        if self.intr_type != 0 { w.varint(5, self.intr_type as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcGpioConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.pin_bit_mask = field.uint64()?,
            2 => self.mode = RpcGpioMode(field.int32()?),
            3 => self.pull_up_en = field.bool()?,
            4 => self.pull_down_en = field.bool()?,
            5 => self.intr_type = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioConfig {
    pub config: Option<Box<RpcGpioConfig>>,
}

impl pb::Encode for RpcReqGpioConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.config { n += pb::len_message(1, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.config { w.message(1, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.config = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioConfig {
    pub resp: i32,
}

impl pb::Encode for RpcRespGpioConfig {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioConfig {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioResetPin {
    pub gpio_num: i32,
}

impl pb::Encode for RpcReqGpioResetPin {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_num != 0 { n += pb::len_varint(1, self.gpio_num as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_num != 0 { w.varint(1, self.gpio_num as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioResetPin {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_num = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioResetPin {
    pub resp: i32,
}

impl pb::Encode for RpcRespGpioResetPin {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioResetPin {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioSetLevel {
    pub gpio_num: i32,
    pub level: u32,
}

impl pb::Encode for RpcReqGpioSetLevel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_num != 0 { n += pb::len_varint(1, self.gpio_num as i64 as u64); }
        if self.level != 0 { n += pb::len_varint(2, u64::from(self.level)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_num != 0 { w.varint(1, self.gpio_num as i64 as u64); }
        if self.level != 0 { w.varint(2, u64::from(self.level)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioSetLevel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_num = field.int32()?,
            2 => self.level = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioSetLevel {
    pub resp: i32,
}

impl pb::Encode for RpcRespGpioSetLevel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioSetLevel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioGetLevel {
    pub gpio_num: i32,
}

impl pb::Encode for RpcReqGpioGetLevel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_num != 0 { n += pb::len_varint(1, self.gpio_num as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_num != 0 { w.varint(1, self.gpio_num as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioGetLevel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_num = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioGetLevel {
    pub resp: i32,
    pub level: u32,
}

impl pb::Encode for RpcRespGpioGetLevel {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.level != 0 { n += pb::len_varint(2, u64::from(self.level)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.level != 0 { w.varint(2, u64::from(self.level)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioGetLevel {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.level = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioSetDirection {
    pub gpio_num: i32,
    pub mode: RpcGpioMode,
}

impl pb::Encode for RpcReqGpioSetDirection {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_num != 0 { n += pb::len_varint(1, self.gpio_num as i64 as u64); }
        if self.mode.0 != 0 { n += pb::len_varint(2, self.mode.0 as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_num != 0 { w.varint(1, self.gpio_num as i64 as u64); }
        if self.mode.0 != 0 { w.varint(2, self.mode.0 as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioSetDirection {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_num = field.int32()?,
            2 => self.mode = RpcGpioMode(field.int32()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioSetDirection {
    pub resp: i32,
}

impl pb::Encode for RpcRespGpioSetDirection {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioSetDirection {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioInputEnable {
    pub gpio_num: i32,
}

impl pb::Encode for RpcReqGpioInputEnable {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_num != 0 { n += pb::len_varint(1, self.gpio_num as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_num != 0 { w.varint(1, self.gpio_num as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioInputEnable {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_num = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioInputEnable {
    pub resp: i32,
}

impl pb::Encode for RpcRespGpioInputEnable {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioInputEnable {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqGpioSetPullMode {
    pub gpio_num: i32,
    pub pull: RpcGpioPullMode,
}

impl pb::Encode for RpcReqGpioSetPullMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.gpio_num != 0 { n += pb::len_varint(1, self.gpio_num as i64 as u64); }
        if self.pull.0 != 0 { n += pb::len_varint(2, self.pull.0 as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.gpio_num != 0 { w.varint(1, self.gpio_num as i64 as u64); }
        if self.pull.0 != 0 { w.varint(2, self.pull.0 as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqGpioSetPullMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.gpio_num = field.int32()?,
            2 => self.pull = RpcGpioPullMode(field.int32()?),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespGpioSetPullMode {
    pub resp: i32,
}

impl pb::Encode for RpcRespGpioSetPullMode {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespGpioSetPullMode {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqExtCoex {
    pub cmd: u32,
    pub set_gpio_wire_type: u32,
    pub set_gpio_request_pin: i32,
    pub set_gpio_priority_pin: i32,
    pub set_gpio_grant_pin: i32,
    pub set_gpio_tx_line_pin: i32,
    pub set_work_mode: u32,
    pub set_grant_delay_us: u32,
    pub set_validate_high: bool,
}

impl pb::Encode for RpcReqExtCoex {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.cmd != 0 { n += pb::len_varint(1, u64::from(self.cmd)); }
        if self.set_gpio_wire_type != 0 { n += pb::len_varint(2, u64::from(self.set_gpio_wire_type)); }
        if self.set_gpio_request_pin != 0 { n += pb::len_varint(3, self.set_gpio_request_pin as i64 as u64); }
        if self.set_gpio_priority_pin != 0 { n += pb::len_varint(4, self.set_gpio_priority_pin as i64 as u64); }
        if self.set_gpio_grant_pin != 0 { n += pb::len_varint(5, self.set_gpio_grant_pin as i64 as u64); }
        if self.set_gpio_tx_line_pin != 0 { n += pb::len_varint(6, self.set_gpio_tx_line_pin as i64 as u64); }
        if self.set_work_mode != 0 { n += pb::len_varint(7, u64::from(self.set_work_mode)); }
        if self.set_grant_delay_us != 0 { n += pb::len_varint(8, u64::from(self.set_grant_delay_us)); }
        if self.set_validate_high { n += pb::len_varint(9, u64::from(self.set_validate_high)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.cmd != 0 { w.varint(1, u64::from(self.cmd)); }
        if self.set_gpio_wire_type != 0 { w.varint(2, u64::from(self.set_gpio_wire_type)); }
        if self.set_gpio_request_pin != 0 { w.varint(3, self.set_gpio_request_pin as i64 as u64); }
        if self.set_gpio_priority_pin != 0 { w.varint(4, self.set_gpio_priority_pin as i64 as u64); }
        if self.set_gpio_grant_pin != 0 { w.varint(5, self.set_gpio_grant_pin as i64 as u64); }
        if self.set_gpio_tx_line_pin != 0 { w.varint(6, self.set_gpio_tx_line_pin as i64 as u64); }
        if self.set_work_mode != 0 { w.varint(7, u64::from(self.set_work_mode)); }
        if self.set_grant_delay_us != 0 { w.varint(8, u64::from(self.set_grant_delay_us)); }
        if self.set_validate_high { w.varint(9, u64::from(self.set_validate_high)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqExtCoex {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.cmd = field.uint32()?,
            2 => self.set_gpio_wire_type = field.uint32()?,
            3 => self.set_gpio_request_pin = field.int32()?,
            4 => self.set_gpio_priority_pin = field.int32()?,
            5 => self.set_gpio_grant_pin = field.int32()?,
            6 => self.set_gpio_tx_line_pin = field.int32()?,
            7 => self.set_work_mode = field.uint32()?,
            8 => self.set_grant_delay_us = field.uint32()?,
            9 => self.set_validate_high = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespExtCoex {
    pub resp: i32,
}

impl pb::Encode for RpcRespExtCoex {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespExtCoex {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventDhcpDnsStatus<'a> {
    pub iface: i32,
    pub net_link_up: i32,
    pub dhcp_up: i32,
    pub dhcp_ip: &'a [u8],
    pub dhcp_nm: &'a [u8],
    pub dhcp_gw: &'a [u8],
    pub dns_up: i32,
    pub dns_ip: &'a [u8],
    pub dns_type: i32,
    pub resp: i32,
}

impl pb::Encode for RpcEventDhcpDnsStatus<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.iface != 0 { n += pb::len_varint(1, self.iface as i64 as u64); }
        if self.net_link_up != 0 { n += pb::len_varint(2, self.net_link_up as i64 as u64); }
        if self.dhcp_up != 0 { n += pb::len_varint(3, self.dhcp_up as i64 as u64); }
        if !self.dhcp_ip.is_empty() { n += pb::len_bytes(4, self.dhcp_ip.len()); }
        if !self.dhcp_nm.is_empty() { n += pb::len_bytes(5, self.dhcp_nm.len()); }
        if !self.dhcp_gw.is_empty() { n += pb::len_bytes(6, self.dhcp_gw.len()); }
        if self.dns_up != 0 { n += pb::len_varint(7, self.dns_up as i64 as u64); }
        if !self.dns_ip.is_empty() { n += pb::len_bytes(8, self.dns_ip.len()); }
        if self.dns_type != 0 { n += pb::len_varint(9, self.dns_type as i64 as u64); }
        if self.resp != 0 { n += pb::len_varint(10, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.iface != 0 { w.varint(1, self.iface as i64 as u64); }
        if self.net_link_up != 0 { w.varint(2, self.net_link_up as i64 as u64); }
        if self.dhcp_up != 0 { w.varint(3, self.dhcp_up as i64 as u64); }
        if !self.dhcp_ip.is_empty() { w.bytes(4, self.dhcp_ip); }
        if !self.dhcp_nm.is_empty() { w.bytes(5, self.dhcp_nm); }
        if !self.dhcp_gw.is_empty() { w.bytes(6, self.dhcp_gw); }
        if self.dns_up != 0 { w.varint(7, self.dns_up as i64 as u64); }
        if !self.dns_ip.is_empty() { w.bytes(8, self.dns_ip); }
        if self.dns_type != 0 { w.varint(9, self.dns_type as i64 as u64); }
        if self.resp != 0 { w.varint(10, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcEventDhcpDnsStatus<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.iface = field.int32()?,
            2 => self.net_link_up = field.int32()?,
            3 => self.dhcp_up = field.int32()?,
            4 => self.dhcp_ip = field.bytes()?,
            5 => self.dhcp_nm = field.bytes()?,
            6 => self.dhcp_gw = field.bytes()?,
            7 => self.dns_up = field.int32()?,
            8 => self.dns_ip = field.bytes()?,
            9 => self.dns_type = field.int32()?,
            10 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaItwtSetup {
    pub resp: i32,
    pub config: Option<Box<WifiItwtSetupConfig>>,
    pub status: i32,
    pub reason: u32,
    pub target_wake_time: u64,
}

impl pb::Encode for RpcEventStaItwtSetup {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.config { n += pb::len_message(2, &**v); }
        if self.status != 0 { n += pb::len_varint(3, self.status as i64 as u64); }
        if self.reason != 0 { n += pb::len_varint(4, u64::from(self.reason)); }
        if self.target_wake_time != 0 { n += pb::len_varint(5, self.target_wake_time); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.config { w.message(2, &**v); }
        if self.status != 0 { w.varint(3, self.status as i64 as u64); }
        if self.reason != 0 { w.varint(4, u64::from(self.reason)); }
        if self.target_wake_time != 0 { w.varint(5, self.target_wake_time); }
    }
}

impl<'a> pb::Message<'a> for RpcEventStaItwtSetup {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.config = Some(Box::new(field.message()?)),
            3 => self.status = field.int32()?,
            4 => self.reason = field.uint32()?,
            5 => self.target_wake_time = field.uint64()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaItwtTeardown {
    pub resp: i32,
    pub flow_id: u32,
    pub status: u32,
}

impl pb::Encode for RpcEventStaItwtTeardown {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.flow_id != 0 { n += pb::len_varint(2, u64::from(self.flow_id)); }
        if self.status != 0 { n += pb::len_varint(3, u64::from(self.status)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.flow_id != 0 { w.varint(2, u64::from(self.flow_id)); }
        if self.status != 0 { w.varint(3, u64::from(self.status)); }
    }
}

impl<'a> pb::Message<'a> for RpcEventStaItwtTeardown {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.flow_id = field.uint32()?,
            3 => self.status = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaItwtSuspend {
    pub resp: i32,
    pub status: i32,
    pub flow_id_bitmap: u32,
    pub actual_suspend_time_ms: Vec<u32>,
}

impl pb::Encode for RpcEventStaItwtSuspend {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.status != 0 { n += pb::len_varint(2, self.status as i64 as u64); }
        if self.flow_id_bitmap != 0 { n += pb::len_varint(3, u64::from(self.flow_id_bitmap)); }
        n += pb::len_packed(4, &self.actual_suspend_time_ms, |v: u32| u64::from(v));
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.status != 0 { w.varint(2, self.status as i64 as u64); }
        if self.flow_id_bitmap != 0 { w.varint(3, u64::from(self.flow_id_bitmap)); }
        w.packed(4, &self.actual_suspend_time_ms, |v: u32| u64::from(v));
    }
}

impl<'a> pb::Message<'a> for RpcEventStaItwtSuspend {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.status = field.int32()?,
            3 => self.flow_id_bitmap = field.uint32()?,
            4 => field.repeated(&mut self.actual_suspend_time_ms, |v: u64| v as u32)?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventStaItwtProbe {
    pub resp: i32,
    pub status: i32,
    pub reason: u32,
}

impl pb::Encode for RpcEventStaItwtProbe {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.status != 0 { n += pb::len_varint(2, self.status as i64 as u64); }
        if self.reason != 0 { n += pb::len_varint(3, u64::from(self.reason)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.status != 0 { w.varint(2, self.status as i64 as u64); }
        if self.reason != 0 { w.varint(3, u64::from(self.reason)); }
    }
}

impl<'a> pb::Message<'a> for RpcEventStaItwtProbe {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.status = field.int32()?,
            3 => self.reason = field.uint32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaEnterpriseEnable {
}

impl pb::Encode for RpcReqWifiStaEnterpriseEnable {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaEnterpriseEnable {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaEnterpriseEnable {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaEnterpriseEnable {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaEnterpriseEnable {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiStaEnterpriseDisable {
}

impl pb::Encode for RpcReqWifiStaEnterpriseDisable {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiStaEnterpriseDisable {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiStaEnterpriseDisable {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiStaEnterpriseDisable {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiStaEnterpriseDisable {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetIdentity<'a> {
    pub identity: &'a [u8],
    pub len: i32,
}

impl pb::Encode for RpcReqEapSetIdentity<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.identity.is_empty() { n += pb::len_bytes(1, self.identity.len()); }
        if self.len != 0 { n += pb::len_varint(2, self.len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.identity.is_empty() { w.bytes(1, self.identity); }
        if self.len != 0 { w.varint(2, self.len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetIdentity<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.identity = field.bytes()?,
            2 => self.len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetIdentity {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetIdentity {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetIdentity {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapClearIdentity {
}

impl pb::Encode for RpcReqEapClearIdentity {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapClearIdentity {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapClearIdentity {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapClearIdentity {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapClearIdentity {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetUsername<'a> {
    pub username: &'a [u8],
    pub len: i32,
}

impl pb::Encode for RpcReqEapSetUsername<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.username.is_empty() { n += pb::len_bytes(1, self.username.len()); }
        if self.len != 0 { n += pb::len_varint(2, self.len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.username.is_empty() { w.bytes(1, self.username); }
        if self.len != 0 { w.varint(2, self.len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetUsername<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.username = field.bytes()?,
            2 => self.len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetUsername {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetUsername {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetUsername {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapClearUsername {
}

impl pb::Encode for RpcReqEapClearUsername {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapClearUsername {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapClearUsername {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapClearUsername {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapClearUsername {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetPassword<'a> {
    pub password: &'a [u8],
    pub len: i32,
}

impl pb::Encode for RpcReqEapSetPassword<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.password.is_empty() { n += pb::len_bytes(1, self.password.len()); }
        if self.len != 0 { n += pb::len_varint(2, self.len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.password.is_empty() { w.bytes(1, self.password); }
        if self.len != 0 { w.varint(2, self.len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetPassword<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.password = field.bytes()?,
            2 => self.len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetPassword {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetPassword {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetPassword {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapClearPassword {
}

impl pb::Encode for RpcReqEapClearPassword {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapClearPassword {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapClearPassword {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapClearPassword {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapClearPassword {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetNewPassword<'a> {
    pub new_password: &'a [u8],
    pub len: i32,
}

impl pb::Encode for RpcReqEapSetNewPassword<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.new_password.is_empty() { n += pb::len_bytes(1, self.new_password.len()); }
        if self.len != 0 { n += pb::len_varint(2, self.len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.new_password.is_empty() { w.bytes(1, self.new_password); }
        if self.len != 0 { w.varint(2, self.len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetNewPassword<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.new_password = field.bytes()?,
            2 => self.len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetNewPassword {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetNewPassword {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetNewPassword {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapClearNewPassword {
}

impl pb::Encode for RpcReqEapClearNewPassword {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapClearNewPassword {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapClearNewPassword {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapClearNewPassword {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapClearNewPassword {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetCaCert<'a> {
    pub ca_cert: &'a [u8],
    pub ca_cert_len: i32,
}

impl pb::Encode for RpcReqEapSetCaCert<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.ca_cert.is_empty() { n += pb::len_bytes(1, self.ca_cert.len()); }
        if self.ca_cert_len != 0 { n += pb::len_varint(2, self.ca_cert_len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.ca_cert.is_empty() { w.bytes(1, self.ca_cert); }
        if self.ca_cert_len != 0 { w.varint(2, self.ca_cert_len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetCaCert<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.ca_cert = field.bytes()?,
            2 => self.ca_cert_len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetCaCert {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetCaCert {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetCaCert {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapClearCaCert {
}

impl pb::Encode for RpcReqEapClearCaCert {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapClearCaCert {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapClearCaCert {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapClearCaCert {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapClearCaCert {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetCertificateAndKey<'a> {
    pub client_cert: &'a [u8],
    pub client_cert_len: i32,
    pub private_key: &'a [u8],
    pub private_key_len: i32,
    pub private_key_password: &'a [u8],
    pub private_key_passwd_len: i32,
}

impl pb::Encode for RpcReqEapSetCertificateAndKey<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.client_cert.is_empty() { n += pb::len_bytes(1, self.client_cert.len()); }
        if self.client_cert_len != 0 { n += pb::len_varint(2, self.client_cert_len as i64 as u64); }
        if !self.private_key.is_empty() { n += pb::len_bytes(3, self.private_key.len()); }
        if self.private_key_len != 0 { n += pb::len_varint(4, self.private_key_len as i64 as u64); }
        if !self.private_key_password.is_empty() { n += pb::len_bytes(5, self.private_key_password.len()); }
        if self.private_key_passwd_len != 0 { n += pb::len_varint(6, self.private_key_passwd_len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.client_cert.is_empty() { w.bytes(1, self.client_cert); }
        if self.client_cert_len != 0 { w.varint(2, self.client_cert_len as i64 as u64); }
        if !self.private_key.is_empty() { w.bytes(3, self.private_key); }
        if self.private_key_len != 0 { w.varint(4, self.private_key_len as i64 as u64); }
        if !self.private_key_password.is_empty() { w.bytes(5, self.private_key_password); }
        if self.private_key_passwd_len != 0 { w.varint(6, self.private_key_passwd_len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetCertificateAndKey<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.client_cert = field.bytes()?,
            2 => self.client_cert_len = field.int32()?,
            3 => self.private_key = field.bytes()?,
            4 => self.private_key_len = field.int32()?,
            5 => self.private_key_password = field.bytes()?,
            6 => self.private_key_passwd_len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetCertificateAndKey {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetCertificateAndKey {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetCertificateAndKey {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapClearCertificateAndKey {
}

impl pb::Encode for RpcReqEapClearCertificateAndKey {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapClearCertificateAndKey {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapClearCertificateAndKey {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapClearCertificateAndKey {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapClearCertificateAndKey {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetDisableTimeCheck {
    pub disable: bool,
}

impl pb::Encode for RpcReqEapSetDisableTimeCheck {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.disable { n += pb::len_varint(1, u64::from(self.disable)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.disable { w.varint(1, u64::from(self.disable)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetDisableTimeCheck {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.disable = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetDisableTimeCheck {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetDisableTimeCheck {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetDisableTimeCheck {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapGetDisableTimeCheck {
}

impl pb::Encode for RpcReqEapGetDisableTimeCheck {
    fn encoded_len(&self) -> usize {
        0
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        let _ = w;
    }
}

impl<'a> pb::Message<'a> for RpcReqEapGetDisableTimeCheck {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        let _ = field;
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapGetDisableTimeCheck {
    pub resp: i32,
    pub disable: bool,
}

impl pb::Encode for RpcRespEapGetDisableTimeCheck {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.disable { n += pb::len_varint(2, u64::from(self.disable)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.disable { w.varint(2, u64::from(self.disable)); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapGetDisableTimeCheck {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.disable = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetTtlsPhase2Method {
    pub r#type: i32,
}

impl pb::Encode for RpcReqEapSetTtlsPhase2Method {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.r#type != 0 { n += pb::len_varint(1, self.r#type as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.r#type != 0 { w.varint(1, self.r#type as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetTtlsPhase2Method {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.r#type = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetTtlsPhase2Method {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetTtlsPhase2Method {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetTtlsPhase2Method {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetSuiteb192bitCertification {
    pub enable: bool,
}

impl pb::Encode for RpcReqEapSetSuiteb192bitCertification {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.enable { n += pb::len_varint(1, u64::from(self.enable)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.enable { w.varint(1, u64::from(self.enable)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetSuiteb192bitCertification {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.enable = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetSuiteb192bitCertification {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetSuiteb192bitCertification {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetSuiteb192bitCertification {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetPacFile<'a> {
    pub pac_file: &'a [u8],
    pub pac_file_len: i32,
}

impl pb::Encode for RpcReqEapSetPacFile<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.pac_file.is_empty() { n += pb::len_bytes(1, self.pac_file.len()); }
        if self.pac_file_len != 0 { n += pb::len_varint(2, self.pac_file_len as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.pac_file.is_empty() { w.bytes(1, self.pac_file); }
        if self.pac_file_len != 0 { w.varint(2, self.pac_file_len as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetPacFile<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.pac_file = field.bytes()?,
            2 => self.pac_file_len = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetPacFile {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetPacFile {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetPacFile {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetFastParams {
    pub eap_fast_config: Option<Box<EapFastConfig>>,
}

impl pb::Encode for RpcReqEapSetFastParams {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if let Some(v) = &self.eap_fast_config { n += pb::len_message(1, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if let Some(v) = &self.eap_fast_config { w.message(1, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetFastParams {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.eap_fast_config = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetFastParams {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetFastParams {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetFastParams {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapUseDefaultCertBundle {
    pub use_default_bundle: bool,
}

impl pb::Encode for RpcReqEapUseDefaultCertBundle {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.use_default_bundle { n += pb::len_varint(1, u64::from(self.use_default_bundle)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.use_default_bundle { w.varint(1, u64::from(self.use_default_bundle)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapUseDefaultCertBundle {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.use_default_bundle = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapUseDefaultCertBundle {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapUseDefaultCertBundle {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapUseDefaultCertBundle {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqWifiSetOkcSupport {
    pub enable: bool,
}

impl pb::Encode for RpcReqWifiSetOkcSupport {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.enable { n += pb::len_varint(1, u64::from(self.enable)); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.enable { w.varint(1, u64::from(self.enable)); }
    }
}

impl<'a> pb::Message<'a> for RpcReqWifiSetOkcSupport {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.enable = field.bool()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespWifiSetOkcSupport {
    pub resp: i32,
}

impl pb::Encode for RpcRespWifiSetOkcSupport {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespWifiSetOkcSupport {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetDomainName<'a> {
    pub domain_name: &'a [u8],
}

impl pb::Encode for RpcReqEapSetDomainName<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if !self.domain_name.is_empty() { n += pb::len_bytes(1, self.domain_name.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if !self.domain_name.is_empty() { w.bytes(1, self.domain_name); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetDomainName<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.domain_name = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetDomainName {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetDomainName {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetDomainName {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqEapSetEapMethods {
    pub methods: i32,
}

impl pb::Encode for RpcReqEapSetEapMethods {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.methods != 0 { n += pb::len_varint(1, self.methods as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.methods != 0 { w.varint(1, self.methods as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcReqEapSetEapMethods {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.methods = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespEapSetEapMethods {
    pub resp: i32,
}

impl pb::Encode for RpcRespEapSetEapMethods {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcRespEapSetEapMethods {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventSuppDppUriReady<'a> {
    pub resp: i32,
    pub qrcode: &'a [u8],
}

impl pb::Encode for RpcEventSuppDppUriReady<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if !self.qrcode.is_empty() { n += pb::len_bytes(2, self.qrcode.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if !self.qrcode.is_empty() { w.bytes(2, self.qrcode); }
    }
}

impl<'a> pb::Message<'a> for RpcEventSuppDppUriReady<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.qrcode = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventSuppDppCfgRecvd<'a> {
    pub resp: i32,
    pub cfg: Option<Box<WifiConfig<'a>>>,
}

impl pb::Encode for RpcEventSuppDppCfgRecvd<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.cfg { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.cfg { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcEventSuppDppCfgRecvd<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.cfg = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventSuppDppFail {
    pub resp: i32,
    pub reason: i32,
}

impl pb::Encode for RpcEventSuppDppFail {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.reason != 0 { n += pb::len_varint(2, self.reason as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.reason != 0 { w.varint(2, self.reason as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcEventSuppDppFail {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.reason = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventWifiDppUriReady<'a> {
    pub resp: i32,
    pub qrcode: &'a [u8],
}

impl pb::Encode for RpcEventWifiDppUriReady<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if !self.qrcode.is_empty() { n += pb::len_bytes(2, self.qrcode.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if !self.qrcode.is_empty() { w.bytes(2, self.qrcode); }
    }
}

impl<'a> pb::Message<'a> for RpcEventWifiDppUriReady<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.qrcode = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventWifiDppCfgRecvd<'a> {
    pub resp: i32,
    pub cfg: Option<Box<WifiConfig<'a>>>,
}

impl pb::Encode for RpcEventWifiDppCfgRecvd<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.cfg { n += pb::len_message(2, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if let Some(v) = &self.cfg { w.message(2, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcEventWifiDppCfgRecvd<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.cfg = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventWifiDppFail {
    pub resp: i32,
    pub reason: i32,
}

impl pb::Encode for RpcEventWifiDppFail {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.reason != 0 { n += pb::len_varint(2, self.reason as i64 as u64); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.reason != 0 { w.varint(2, self.reason as i64 as u64); }
    }
}

impl<'a> pb::Message<'a> for RpcEventWifiDppFail {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.reason = field.int32()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcReqCustomRpc<'a> {
    pub custom_msg_id: u32,
    pub data: &'a [u8],
}

impl pb::Encode for RpcReqCustomRpc<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.custom_msg_id != 0 { n += pb::len_varint(1, u64::from(self.custom_msg_id)); }
        if !self.data.is_empty() { n += pb::len_bytes(2, self.data.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.custom_msg_id != 0 { w.varint(1, u64::from(self.custom_msg_id)); }
        if !self.data.is_empty() { w.bytes(2, self.data); }
    }
}

impl<'a> pb::Message<'a> for RpcReqCustomRpc<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.custom_msg_id = field.uint32()?,
            2 => self.data = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcRespCustomRpc<'a> {
    pub resp: i32,
    pub custom_msg_id: u32,
    pub data: &'a [u8],
}

impl pb::Encode for RpcRespCustomRpc<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.custom_msg_id != 0 { n += pb::len_varint(2, u64::from(self.custom_msg_id)); }
        if !self.data.is_empty() { n += pb::len_bytes(3, self.data.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.custom_msg_id != 0 { w.varint(2, u64::from(self.custom_msg_id)); }
        if !self.data.is_empty() { w.bytes(3, self.data); }
    }
}

impl<'a> pb::Message<'a> for RpcRespCustomRpc<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.custom_msg_id = field.uint32()?,
            3 => self.data = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventCustomRpc<'a> {
    pub resp: i32,
    pub custom_event_id: u32,
    pub data: &'a [u8],
}

impl pb::Encode for RpcEventCustomRpc<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.custom_event_id != 0 { n += pb::len_varint(2, u64::from(self.custom_event_id)); }
        if !self.data.is_empty() { n += pb::len_bytes(3, self.data.len()); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.custom_event_id != 0 { w.varint(2, u64::from(self.custom_event_id)); }
        if !self.data.is_empty() { w.bytes(3, self.data); }
    }
}

impl<'a> pb::Message<'a> for RpcEventCustomRpc<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.custom_event_id = field.uint32()?,
            3 => self.data = field.bytes()?,
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub struct RpcEventMemMonitor {
    pub resp: i32,
    pub curr_total_free_heap_size: u32,
    pub curr_min_free_heap_size: u32,
    pub curr_internal: Option<Box<HeapInfo>>,
    pub curr_external: Option<Box<HeapInfo>>,
}

impl pb::Encode for RpcEventMemMonitor {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.resp != 0 { n += pb::len_varint(1, self.resp as i64 as u64); }
        if self.curr_total_free_heap_size != 0 { n += pb::len_varint(2, u64::from(self.curr_total_free_heap_size)); }
        if self.curr_min_free_heap_size != 0 { n += pb::len_varint(3, u64::from(self.curr_min_free_heap_size)); }
        if let Some(v) = &self.curr_internal { n += pb::len_message(4, &**v); }
        if let Some(v) = &self.curr_external { n += pb::len_message(5, &**v); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.resp != 0 { w.varint(1, self.resp as i64 as u64); }
        if self.curr_total_free_heap_size != 0 { w.varint(2, u64::from(self.curr_total_free_heap_size)); }
        if self.curr_min_free_heap_size != 0 { w.varint(3, u64::from(self.curr_min_free_heap_size)); }
        if let Some(v) = &self.curr_internal { w.message(4, &**v); }
        if let Some(v) = &self.curr_external { w.message(5, &**v); }
    }
}

impl<'a> pb::Message<'a> for RpcEventMemMonitor {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.resp = field.int32()?,
            2 => self.curr_total_free_heap_size = field.uint32()?,
            3 => self.curr_min_free_heap_size = field.uint32()?,
            4 => self.curr_internal = Some(Box::new(field.message()?)),
            5 => self.curr_external = Some(Box::new(field.message()?)),
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub enum RpcPayload<'a> {
    ReqGetMacAddress(pb::Lazy<'a, RpcReqGetMacAddress>),
    ReqSetMacAddress(pb::Lazy<'a, RpcReqSetMacAddress<'a>>),
    ReqGetWifiMode(pb::Lazy<'a, RpcReqGetMode>),
    ReqSetWifiMode(pb::Lazy<'a, RpcReqSetMode>),
    ReqSuppDppInit(pb::Lazy<'a, RpcReqSuppDppInit>),
    ReqSuppDppDeinit(pb::Lazy<'a, RpcReqSuppDppDeinit>),
    ReqSuppDppBootstrapGen(pb::Lazy<'a, RpcReqSuppDppBootstrapGen<'a>>),
    ReqSuppDppStartListen(pb::Lazy<'a, RpcReqSuppDppStartListen>),
    ReqSuppDppStopListen(pb::Lazy<'a, RpcReqSuppDppStopListen>),
    ReqOtaActivate(pb::Lazy<'a, RpcReqOTAActivate>),
    ReqAppGetDesc(pb::Lazy<'a, RpcReqAppGetDesc>),
    ReqMemMonitor(pb::Lazy<'a, RpcReqMemMonitor>),
    ReqWifiScanParams(pb::Lazy<'a, RpcReqWifiScanParams>),
    ReqWifiSetPs(pb::Lazy<'a, RpcReqSetPs>),
    ReqWifiGetPs(pb::Lazy<'a, RpcReqGetPs>),
    ReqOtaBegin(pb::Lazy<'a, RpcReqOTABegin>),
    ReqOtaWrite(pb::Lazy<'a, RpcReqOTAWrite<'a>>),
    ReqOtaEnd(pb::Lazy<'a, RpcReqOTAEnd>),
    ReqSetWifiMaxTxPower(pb::Lazy<'a, RpcReqWifiSetMaxTxPower>),
    ReqGetWifiMaxTxPower(pb::Lazy<'a, RpcReqWifiGetMaxTxPower>),
    ReqConfigHeartbeat(pb::Lazy<'a, RpcReqConfigHeartbeat>),
    ReqWifiInit(pb::Lazy<'a, RpcReqWifiInit>),
    ReqWifiDeinit(pb::Lazy<'a, RpcReqWifiDeinit>),
    ReqWifiStart(pb::Lazy<'a, RpcReqWifiStart>),
    ReqWifiStop(pb::Lazy<'a, RpcReqWifiStop>),
    ReqWifiConnect(pb::Lazy<'a, RpcReqWifiConnect>),
    ReqWifiDisconnect(pb::Lazy<'a, RpcReqWifiDisconnect>),
    ReqWifiSetConfig(pb::Lazy<'a, RpcReqWifiSetConfig<'a>>),
    ReqWifiGetConfig(pb::Lazy<'a, RpcReqWifiGetConfig>),
    ReqWifiScanStart(pb::Lazy<'a, RpcReqWifiScanStart<'a>>),
    ReqWifiScanStop(pb::Lazy<'a, RpcReqWifiScanStop>),
    ReqWifiScanGetApNum(pb::Lazy<'a, RpcReqWifiScanGetApNum>),
    ReqWifiScanGetApRecords(pb::Lazy<'a, RpcReqWifiScanGetApRecords>),
    ReqWifiClearApList(pb::Lazy<'a, RpcReqWifiClearApList>),
    ReqWifiRestore(pb::Lazy<'a, RpcReqWifiRestore>),
    ReqWifiClearFastConnect(pb::Lazy<'a, RpcReqWifiClearFastConnect>),
    ReqWifiDeauthSta(pb::Lazy<'a, RpcReqWifiDeauthSta>),
    ReqWifiStaGetApInfo(pb::Lazy<'a, RpcReqWifiStaGetApInfo>),
    ReqWifiSetProtocol(pb::Lazy<'a, RpcReqWifiSetProtocol>),
    ReqWifiGetProtocol(pb::Lazy<'a, RpcReqWifiGetProtocol>),
    ReqWifiSetBandwidth(pb::Lazy<'a, RpcReqWifiSetBandwidth>),
    ReqWifiGetBandwidth(pb::Lazy<'a, RpcReqWifiGetBandwidth>),
    ReqWifiSetChannel(pb::Lazy<'a, RpcReqWifiSetChannel>),
    ReqWifiGetChannel(pb::Lazy<'a, RpcReqWifiGetChannel>),
    ReqWifiSetCountry(pb::Lazy<'a, RpcReqWifiSetCountry<'a>>),
    ReqWifiGetCountry(pb::Lazy<'a, RpcReqWifiGetCountry>),
    ReqWifiApGetStaList(pb::Lazy<'a, RpcReqWifiApGetStaList>),
    ReqWifiApGetStaAid(pb::Lazy<'a, RpcReqWifiApGetStaAid<'a>>),
    ReqWifiSetStorage(pb::Lazy<'a, RpcReqWifiSetStorage>),
    ReqWifiSetInactiveTime(pb::Lazy<'a, RpcReqWifiSetInactiveTime>),
    ReqWifiGetInactiveTime(pb::Lazy<'a, RpcReqWifiGetInactiveTime>),
    ReqWifiSetCountryCode(pb::Lazy<'a, RpcReqWifiSetCountryCode<'a>>),
    ReqWifiGetCountryCode(pb::Lazy<'a, RpcReqWifiGetCountryCode>),
    ReqWifiStaGetAid(pb::Lazy<'a, RpcReqWifiStaGetAid>),
    ReqWifiStaGetNegotiatedPhymode(pb::Lazy<'a, RpcReqWifiStaGetNegotiatedPhymode>),
    ReqWifiStaGetRssi(pb::Lazy<'a, RpcReqWifiStaGetRssi>),
    ReqWifiSetProtocols(pb::Lazy<'a, RpcReqWifiSetProtocols>),
    ReqWifiGetProtocols(pb::Lazy<'a, RpcReqWifiGetProtocols>),
    ReqWifiSetBandwidths(pb::Lazy<'a, RpcReqWifiSetBandwidths>),
    ReqWifiGetBandwidths(pb::Lazy<'a, RpcReqWifiGetBandwidths>),
    ReqWifiSetBand(pb::Lazy<'a, RpcReqWifiSetBand>),
    ReqWifiGetBand(pb::Lazy<'a, RpcReqWifiGetBand>),
    ReqWifiSetBandmode(pb::Lazy<'a, RpcReqWifiSetBandMode>),
    ReqWifiGetBandmode(pb::Lazy<'a, RpcReqWifiGetBandMode>),
    ReqGetCoprocessorFwversion(pb::Lazy<'a, RpcReqGetCoprocessorFwVersion>),
    ReqWifiScanGetApRecord(pb::Lazy<'a, RpcReqWifiScanGetApRecord>),
    ReqSetDhcpDns(pb::Lazy<'a, RpcReqSetDhcpDnsStatus<'a>>),
    ReqGetDhcpDns(pb::Lazy<'a, RpcReqGetDhcpDnsStatus>),
    ReqWifiStaTwtConfig(pb::Lazy<'a, RpcReqWifiStaTwtConfig>),
    ReqWifiStaItwtSetup(pb::Lazy<'a, RpcReqWifiStaItwtSetup>),
    ReqWifiStaItwtTeardown(pb::Lazy<'a, RpcReqWifiStaItwtTeardown>),
    ReqWifiStaItwtSuspend(pb::Lazy<'a, RpcReqWifiStaItwtSuspend>),
    ReqWifiStaItwtGetFlowIdStatus(pb::Lazy<'a, RpcReqWifiStaItwtGetFlowIdStatus>),
    ReqWifiStaItwtSendProbeReq(pb::Lazy<'a, RpcReqWifiStaItwtSendProbeReq>),
    ReqWifiStaItwtSetTargetWakeTimeOffset(pb::Lazy<'a, RpcReqWifiStaItwtSetTargetWakeTimeOffset>),
    ReqWifiStaEnterpriseEnable(pb::Lazy<'a, RpcReqWifiStaEnterpriseEnable>),
    ReqWifiStaEnterpriseDisable(pb::Lazy<'a, RpcReqWifiStaEnterpriseDisable>),
    ReqEapSetIdentity(pb::Lazy<'a, RpcReqEapSetIdentity<'a>>),
    ReqEapClearIdentity(pb::Lazy<'a, RpcReqEapClearIdentity>),
    ReqEapSetUsername(pb::Lazy<'a, RpcReqEapSetUsername<'a>>),
    ReqEapClearUsername(pb::Lazy<'a, RpcReqEapClearUsername>),
    ReqEapSetPassword(pb::Lazy<'a, RpcReqEapSetPassword<'a>>),
    ReqEapClearPassword(pb::Lazy<'a, RpcReqEapClearPassword>),
    ReqEapSetNewPassword(pb::Lazy<'a, RpcReqEapSetNewPassword<'a>>),
    ReqEapClearNewPassword(pb::Lazy<'a, RpcReqEapClearNewPassword>),
    ReqEapSetCaCert(pb::Lazy<'a, RpcReqEapSetCaCert<'a>>),
    ReqEapClearCaCert(pb::Lazy<'a, RpcReqEapClearCaCert>),
    ReqEapSetCertificateAndKey(pb::Lazy<'a, RpcReqEapSetCertificateAndKey<'a>>),
    ReqEapClearCertificateAndKey(pb::Lazy<'a, RpcReqEapClearCertificateAndKey>),
    ReqEapGetDisableTimeCheck(pb::Lazy<'a, RpcReqEapGetDisableTimeCheck>),
    ReqEapSetTtlsPhase2Method(pb::Lazy<'a, RpcReqEapSetTtlsPhase2Method>),
    ReqEapSetSuitebCertification(pb::Lazy<'a, RpcReqEapSetSuiteb192bitCertification>),
    ReqEapSetPacFile(pb::Lazy<'a, RpcReqEapSetPacFile<'a>>),
    ReqEapSetFastParams(pb::Lazy<'a, RpcReqEapSetFastParams>),
    ReqEapUseDefaultCertBundle(pb::Lazy<'a, RpcReqEapUseDefaultCertBundle>),
    ReqWifiSetOkcSupport(pb::Lazy<'a, RpcReqWifiSetOkcSupport>),
    ReqEapSetDomainName(pb::Lazy<'a, RpcReqEapSetDomainName<'a>>),
    ReqEapSetDisableTimeCheck(pb::Lazy<'a, RpcReqEapSetDisableTimeCheck>),
    ReqEapSetEapMethods(pb::Lazy<'a, RpcReqEapSetEapMethods>),
    ReqIfaceMacAddrSetGet(pb::Lazy<'a, RpcReqIfaceMacAddrSetGet<'a>>),
    ReqIfaceMacAddrLenGet(pb::Lazy<'a, RpcReqIfaceMacAddrLenGet>),
    ReqFeatureControl(pb::Lazy<'a, RpcReqFeatureControl>),
    ReqCustomRpc(pb::Lazy<'a, RpcReqCustomRpc<'a>>),
    ReqGpioConfig(pb::Lazy<'a, RpcReqGpioConfig>),
    ReqGpioResetPin(pb::Lazy<'a, RpcReqGpioResetPin>),
    ReqGpioSetLevel(pb::Lazy<'a, RpcReqGpioSetLevel>),
    ReqGpioGetLevel(pb::Lazy<'a, RpcReqGpioGetLevel>),
    ReqGpioSetDirection(pb::Lazy<'a, RpcReqGpioSetDirection>),
    ReqGpioInputEnable(pb::Lazy<'a, RpcReqGpioInputEnable>),
    ReqGpioSetPullMode(pb::Lazy<'a, RpcReqGpioSetPullMode>),
    ReqExtCoex(pb::Lazy<'a, RpcReqExtCoex>),
    RespGetMacAddress(pb::Lazy<'a, RpcRespGetMacAddress<'a>>),
    RespSetMacAddress(pb::Lazy<'a, RpcRespSetMacAddress>),
    RespGetWifiMode(pb::Lazy<'a, RpcRespGetMode>),
    RespSetWifiMode(pb::Lazy<'a, RpcRespSetMode>),
    RespSuppDppInit(pb::Lazy<'a, RpcRespSuppDppInit>),
    RespSuppDppDeinit(pb::Lazy<'a, RpcRespSuppDppDeinit>),
    RespSuppDppBootstrapGen(pb::Lazy<'a, RpcRespSuppDppBootstrapGen>),
    RespSuppDppStartListen(pb::Lazy<'a, RpcRespSuppDppStartListen>),
    RespSuppDppStopListen(pb::Lazy<'a, RpcRespSuppDppStopListen>),
    RespOtaActivate(pb::Lazy<'a, RpcRespOTAActivate>),
    RespAppGetDesc(pb::Lazy<'a, RpcRespAppGetDesc<'a>>),
    RespMemMonitor(pb::Lazy<'a, RpcRespMemMonitor>),
    RespWifiScanParams(pb::Lazy<'a, RpcRespWifiScanParams>),
    RespWifiSetPs(pb::Lazy<'a, RpcRespSetPs>),
    RespWifiGetPs(pb::Lazy<'a, RpcRespGetPs>),
    RespOtaBegin(pb::Lazy<'a, RpcRespOTABegin>),
    RespOtaWrite(pb::Lazy<'a, RpcRespOTAWrite>),
    RespOtaEnd(pb::Lazy<'a, RpcRespOTAEnd>),
    RespSetWifiMaxTxPower(pb::Lazy<'a, RpcRespWifiSetMaxTxPower>),
    RespGetWifiMaxTxPower(pb::Lazy<'a, RpcRespWifiGetMaxTxPower>),
    RespConfigHeartbeat(pb::Lazy<'a, RpcRespConfigHeartbeat>),
    RespWifiInit(pb::Lazy<'a, RpcRespWifiInit>),
    RespWifiDeinit(pb::Lazy<'a, RpcRespWifiDeinit>),
    RespWifiStart(pb::Lazy<'a, RpcRespWifiStart>),
    RespWifiStop(pb::Lazy<'a, RpcRespWifiStop>),
    RespWifiConnect(pb::Lazy<'a, RpcRespWifiConnect>),
    RespWifiDisconnect(pb::Lazy<'a, RpcRespWifiDisconnect>),
    RespWifiSetConfig(pb::Lazy<'a, RpcRespWifiSetConfig>),
    RespWifiGetConfig(pb::Lazy<'a, RpcRespWifiGetConfig<'a>>),
    RespWifiScanStart(pb::Lazy<'a, RpcRespWifiScanStart>),
    RespWifiScanStop(pb::Lazy<'a, RpcRespWifiScanStop>),
    RespWifiScanGetApNum(pb::Lazy<'a, RpcRespWifiScanGetApNum>),
    RespWifiScanGetApRecords(pb::Lazy<'a, RpcRespWifiScanGetApRecords<'a>>),
    RespWifiClearApList(pb::Lazy<'a, RpcRespWifiClearApList>),
    RespWifiRestore(pb::Lazy<'a, RpcRespWifiRestore>),
    RespWifiClearFastConnect(pb::Lazy<'a, RpcRespWifiClearFastConnect>),
    RespWifiDeauthSta(pb::Lazy<'a, RpcRespWifiDeauthSta>),
    RespWifiStaGetApInfo(pb::Lazy<'a, RpcRespWifiStaGetApInfo<'a>>),
    RespWifiSetProtocol(pb::Lazy<'a, RpcRespWifiSetProtocol>),
    RespWifiGetProtocol(pb::Lazy<'a, RpcRespWifiGetProtocol>),
    RespWifiSetBandwidth(pb::Lazy<'a, RpcRespWifiSetBandwidth>),
    RespWifiGetBandwidth(pb::Lazy<'a, RpcRespWifiGetBandwidth>),
    RespWifiSetChannel(pb::Lazy<'a, RpcRespWifiSetChannel>),
    RespWifiGetChannel(pb::Lazy<'a, RpcRespWifiGetChannel>),
    RespWifiSetCountry(pb::Lazy<'a, RpcRespWifiSetCountry>),
    RespWifiGetCountry(pb::Lazy<'a, RpcRespWifiGetCountry<'a>>),
    RespWifiApGetStaList(pb::Lazy<'a, RpcRespWifiApGetStaList<'a>>),
    RespWifiApGetStaAid(pb::Lazy<'a, RpcRespWifiApGetStaAid>),
    RespWifiSetStorage(pb::Lazy<'a, RpcRespWifiSetStorage>),
    RespWifiSetInactiveTime(pb::Lazy<'a, RpcRespWifiSetInactiveTime>),
    RespWifiGetInactiveTime(pb::Lazy<'a, RpcRespWifiGetInactiveTime>),
    RespWifiSetCountryCode(pb::Lazy<'a, RpcRespWifiSetCountryCode>),
    RespWifiGetCountryCode(pb::Lazy<'a, RpcRespWifiGetCountryCode<'a>>),
    RespWifiStaGetAid(pb::Lazy<'a, RpcRespWifiStaGetAid>),
    RespWifiStaGetNegotiatedPhymode(pb::Lazy<'a, RpcRespWifiStaGetNegotiatedPhymode>),
    RespWifiStaGetRssi(pb::Lazy<'a, RpcRespWifiStaGetRssi>),
    RespWifiSetProtocols(pb::Lazy<'a, RpcRespWifiSetProtocols>),
    RespWifiGetProtocols(pb::Lazy<'a, RpcRespWifiGetProtocols>),
    RespWifiSetBandwidths(pb::Lazy<'a, RpcRespWifiSetBandwidths>),
    RespWifiGetBandwidths(pb::Lazy<'a, RpcRespWifiGetBandwidths>),
    RespWifiSetBand(pb::Lazy<'a, RpcRespWifiSetBand>),
    RespWifiGetBand(pb::Lazy<'a, RpcRespWifiGetBand>),
    RespWifiSetBandmode(pb::Lazy<'a, RpcRespWifiSetBandMode>),
    RespWifiGetBandmode(pb::Lazy<'a, RpcRespWifiGetBandMode>),
    RespGetCoprocessorFwversion(pb::Lazy<'a, RpcRespGetCoprocessorFwVersion<'a>>),
    RespWifiScanGetApRecord(pb::Lazy<'a, RpcRespWifiScanGetApRecord<'a>>),
    RespSetDhcpDns(pb::Lazy<'a, RpcRespSetDhcpDnsStatus>),
    RespGetDhcpDns(pb::Lazy<'a, RpcRespGetDhcpDnsStatus<'a>>),
    RespWifiStaTwtConfig(pb::Lazy<'a, RpcRespWifiStaTwtConfig>),
    RespWifiStaItwtSetup(pb::Lazy<'a, RpcRespWifiStaItwtSetup>),
    RespWifiStaItwtTeardown(pb::Lazy<'a, RpcRespWifiStaItwtTeardown>),
    RespWifiStaItwtSuspend(pb::Lazy<'a, RpcRespWifiStaItwtSuspend>),
    RespWifiStaItwtGetFlowIdStatus(pb::Lazy<'a, RpcRespWifiStaItwtGetFlowIdStatus>),
    RespWifiStaItwtSendProbeReq(pb::Lazy<'a, RpcRespWifiStaItwtSendProbeReq>),
    RespWifiStaItwtSetTargetWakeTimeOffset(pb::Lazy<'a, RpcRespWifiStaItwtSetTargetWakeTimeOffset>),
    RespWifiStaEnterpriseEnable(pb::Lazy<'a, RpcRespWifiStaEnterpriseEnable>),
    RespWifiStaEnterpriseDisable(pb::Lazy<'a, RpcRespWifiStaEnterpriseDisable>),
    RespEapSetIdentity(pb::Lazy<'a, RpcRespEapSetIdentity>),
    RespEapClearIdentity(pb::Lazy<'a, RpcRespEapClearIdentity>),
    RespEapSetUsername(pb::Lazy<'a, RpcRespEapSetUsername>),
    RespEapClearUsername(pb::Lazy<'a, RpcRespEapClearUsername>),
    RespEapSetPassword(pb::Lazy<'a, RpcRespEapSetPassword>),
    RespEapClearPassword(pb::Lazy<'a, RpcRespEapClearPassword>),
    RespEapSetNewPassword(pb::Lazy<'a, RpcRespEapSetNewPassword>),
    RespEapClearNewPassword(pb::Lazy<'a, RpcRespEapClearNewPassword>),
    RespEapSetCaCert(pb::Lazy<'a, RpcRespEapSetCaCert>),
    RespEapClearCaCert(pb::Lazy<'a, RpcRespEapClearCaCert>),
    RespEapSetCertificateAndKey(pb::Lazy<'a, RpcRespEapSetCertificateAndKey>),
    RespEapClearCertificateAndKey(pb::Lazy<'a, RpcRespEapClearCertificateAndKey>),
    RespEapGetDisableTimeCheck(pb::Lazy<'a, RpcRespEapGetDisableTimeCheck>),
    RespEapSetTtlsPhase2Method(pb::Lazy<'a, RpcRespEapSetTtlsPhase2Method>),
    RespEapSetSuitebCertification(pb::Lazy<'a, RpcRespEapSetSuiteb192bitCertification>),
    RespEapSetPacFile(pb::Lazy<'a, RpcRespEapSetPacFile>),
    RespEapSetFastParams(pb::Lazy<'a, RpcRespEapSetFastParams>),
    RespEapUseDefaultCertBundle(pb::Lazy<'a, RpcRespEapUseDefaultCertBundle>),
    RespWifiSetOkcSupport(pb::Lazy<'a, RpcRespWifiSetOkcSupport>),
    RespEapSetDomainName(pb::Lazy<'a, RpcRespEapSetDomainName>),
    RespEapSetDisableTimeCheck(pb::Lazy<'a, RpcRespEapSetDisableTimeCheck>),
    RespEapSetEapMethods(pb::Lazy<'a, RpcRespEapSetEapMethods>),
    RespIfaceMacAddrSetGet(pb::Lazy<'a, RpcRespIfaceMacAddrSetGet<'a>>),
    RespIfaceMacAddrLenGet(pb::Lazy<'a, RpcRespIfaceMacAddrLenGet>),
    RespFeatureControl(pb::Lazy<'a, RpcRespFeatureControl>),
    RespCustomRpc(pb::Lazy<'a, RpcRespCustomRpc<'a>>),
    RespGpioConfig(pb::Lazy<'a, RpcRespGpioConfig>),
    RespGpioReset(pb::Lazy<'a, RpcRespGpioResetPin>),
    RespGpioSetLevel(pb::Lazy<'a, RpcRespGpioSetLevel>),
    RespGpioGetLevel(pb::Lazy<'a, RpcRespGpioGetLevel>),
    RespGpioSetDirection(pb::Lazy<'a, RpcRespGpioSetDirection>),
    RespGpioInputEnable(pb::Lazy<'a, RpcRespGpioInputEnable>),
    RespGpioSetPullMode(pb::Lazy<'a, RpcRespGpioSetPullMode>),
    RespExtCoex(pb::Lazy<'a, RpcRespExtCoex>),
    EventEspInit(pb::Lazy<'a, RpcEventESPInit<'a>>),
    EventHeartbeat(pb::Lazy<'a, RpcEventHeartbeat>),
    EventApStaConnected(pb::Lazy<'a, RpcEventAPStaConnected<'a>>),
    EventApStaDisconnected(pb::Lazy<'a, RpcEventAPStaDisconnected<'a>>),
    EventWifiEventNoArgs(pb::Lazy<'a, RpcEventWifiEventNoArgs>),
    EventStaScanDone(pb::Lazy<'a, RpcEventStaScanDone>),
    EventStaConnected(pb::Lazy<'a, RpcEventStaConnected<'a>>),
    EventStaDisconnected(pb::Lazy<'a, RpcEventStaDisconnected<'a>>),
    EventDhcpDns(pb::Lazy<'a, RpcEventDhcpDnsStatus<'a>>),
    EventStaItwtSetup(pb::Lazy<'a, RpcEventStaItwtSetup>),
    EventStaItwtTeardown(pb::Lazy<'a, RpcEventStaItwtTeardown>),
    EventStaItwtSuspend(pb::Lazy<'a, RpcEventStaItwtSuspend>),
    EventStaItwtProbe(pb::Lazy<'a, RpcEventStaItwtProbe>),
    EventSuppDppUriReady(pb::Lazy<'a, RpcEventSuppDppUriReady<'a>>),
    EventSuppDppCfgRecvd(pb::Lazy<'a, RpcEventSuppDppCfgRecvd<'a>>),
    EventSuppDppFail(pb::Lazy<'a, RpcEventSuppDppFail>),
    EventWifiDppUriReady(pb::Lazy<'a, RpcEventWifiDppUriReady<'a>>),
    EventWifiDppCfgRecvd(pb::Lazy<'a, RpcEventWifiDppCfgRecvd<'a>>),
    EventWifiDppFail(pb::Lazy<'a, RpcEventWifiDppFail>),
    EventCustomRpc(pb::Lazy<'a, RpcEventCustomRpc<'a>>),
    EventMemMonitor(pb::Lazy<'a, RpcEventMemMonitor>),
}

impl<'a> RpcPayload<'a> {
    pub fn number(&self) -> u32 {
        match self {
            Self::ReqGetMacAddress(_) => 257,
            Self::ReqSetMacAddress(_) => 258,
            Self::ReqGetWifiMode(_) => 259,
            Self::ReqSetWifiMode(_) => 260,
            Self::ReqSuppDppInit(_) => 261,
            Self::ReqSuppDppDeinit(_) => 262,
            Self::ReqSuppDppBootstrapGen(_) => 263,
            Self::ReqSuppDppStartListen(_) => 264,
            Self::ReqSuppDppStopListen(_) => 265,
            Self::ReqOtaActivate(_) => 266,
            Self::ReqAppGetDesc(_) => 267,
            Self::ReqMemMonitor(_) => 268,
            Self::ReqWifiScanParams(_) => 269,
            Self::ReqWifiSetPs(_) => 270,
            Self::ReqWifiGetPs(_) => 271,
            Self::ReqOtaBegin(_) => 272,
            Self::ReqOtaWrite(_) => 273,
            Self::ReqOtaEnd(_) => 274,
            Self::ReqSetWifiMaxTxPower(_) => 275,
            Self::ReqGetWifiMaxTxPower(_) => 276,
            Self::ReqConfigHeartbeat(_) => 277,
            Self::ReqWifiInit(_) => 278,
            Self::ReqWifiDeinit(_) => 279,
            Self::ReqWifiStart(_) => 280,
            Self::ReqWifiStop(_) => 281,
            Self::ReqWifiConnect(_) => 282,
            Self::ReqWifiDisconnect(_) => 283,
            Self::ReqWifiSetConfig(_) => 284,
            Self::ReqWifiGetConfig(_) => 285,
            Self::ReqWifiScanStart(_) => 286,
            Self::ReqWifiScanStop(_) => 287,
            Self::ReqWifiScanGetApNum(_) => 288,
            Self::ReqWifiScanGetApRecords(_) => 289,
            Self::ReqWifiClearApList(_) => 290,
            Self::ReqWifiRestore(_) => 291,
            Self::ReqWifiClearFastConnect(_) => 292,
            Self::ReqWifiDeauthSta(_) => 293,
            Self::ReqWifiStaGetApInfo(_) => 294,
            Self::ReqWifiSetProtocol(_) => 297,
            Self::ReqWifiGetProtocol(_) => 298,
            Self::ReqWifiSetBandwidth(_) => 299,
            Self::ReqWifiGetBandwidth(_) => 300,
            Self::ReqWifiSetChannel(_) => 301,
            Self::ReqWifiGetChannel(_) => 302,
            Self::ReqWifiSetCountry(_) => 303,
            Self::ReqWifiGetCountry(_) => 304,
            Self::ReqWifiApGetStaList(_) => 311,
            Self::ReqWifiApGetStaAid(_) => 312,
            Self::ReqWifiSetStorage(_) => 313,
            Self::ReqWifiSetInactiveTime(_) => 325,
            Self::ReqWifiGetInactiveTime(_) => 326,
            Self::ReqWifiSetCountryCode(_) => 334,
            Self::ReqWifiGetCountryCode(_) => 335,
            Self::ReqWifiStaGetAid(_) => 338,
            Self::ReqWifiStaGetNegotiatedPhymode(_) => 339,
            Self::ReqWifiStaGetRssi(_) => 341,
            Self::ReqWifiSetProtocols(_) => 342,
            Self::ReqWifiGetProtocols(_) => 343,
            Self::ReqWifiSetBandwidths(_) => 344,
            Self::ReqWifiGetBandwidths(_) => 345,
            Self::ReqWifiSetBand(_) => 346,
            Self::ReqWifiGetBand(_) => 347,
            Self::ReqWifiSetBandmode(_) => 348,
            Self::ReqWifiGetBandmode(_) => 349,
            Self::ReqGetCoprocessorFwversion(_) => 350,
            Self::ReqWifiScanGetApRecord(_) => 351,
            Self::ReqSetDhcpDns(_) => 352,
            Self::ReqGetDhcpDns(_) => 353,
            Self::ReqWifiStaTwtConfig(_) => 354,
            Self::ReqWifiStaItwtSetup(_) => 355,
            Self::ReqWifiStaItwtTeardown(_) => 356,
            Self::ReqWifiStaItwtSuspend(_) => 357,
            Self::ReqWifiStaItwtGetFlowIdStatus(_) => 358,
            Self::ReqWifiStaItwtSendProbeReq(_) => 359,
            Self::ReqWifiStaItwtSetTargetWakeTimeOffset(_) => 360,
            Self::ReqWifiStaEnterpriseEnable(_) => 361,
            Self::ReqWifiStaEnterpriseDisable(_) => 362,
            Self::ReqEapSetIdentity(_) => 363,
            Self::ReqEapClearIdentity(_) => 364,
            Self::ReqEapSetUsername(_) => 365,
            Self::ReqEapClearUsername(_) => 366,
            Self::ReqEapSetPassword(_) => 367,
            Self::ReqEapClearPassword(_) => 368,
            Self::ReqEapSetNewPassword(_) => 369,
            Self::ReqEapClearNewPassword(_) => 370,
            Self::ReqEapSetCaCert(_) => 371,
            Self::ReqEapClearCaCert(_) => 372,
            Self::ReqEapSetCertificateAndKey(_) => 373,
            Self::ReqEapClearCertificateAndKey(_) => 374,
            Self::ReqEapGetDisableTimeCheck(_) => 375,
            Self::ReqEapSetTtlsPhase2Method(_) => 376,
            Self::ReqEapSetSuitebCertification(_) => 377,
            Self::ReqEapSetPacFile(_) => 378,
            Self::ReqEapSetFastParams(_) => 379,
            Self::ReqEapUseDefaultCertBundle(_) => 380,
            Self::ReqWifiSetOkcSupport(_) => 381,
            Self::ReqEapSetDomainName(_) => 382,
            Self::ReqEapSetDisableTimeCheck(_) => 383,
            Self::ReqEapSetEapMethods(_) => 384,
            Self::ReqIfaceMacAddrSetGet(_) => 385,
            Self::ReqIfaceMacAddrLenGet(_) => 386,
            Self::ReqFeatureControl(_) => 387,
            Self::ReqCustomRpc(_) => 388,
            Self::ReqGpioConfig(_) => 389,
            Self::ReqGpioResetPin(_) => 390,
            Self::ReqGpioSetLevel(_) => 391,
            Self::ReqGpioGetLevel(_) => 392,
            Self::ReqGpioSetDirection(_) => 393,
            Self::ReqGpioInputEnable(_) => 394,
            Self::ReqGpioSetPullMode(_) => 395,
            Self::ReqExtCoex(_) => 396,
            Self::RespGetMacAddress(_) => 513,
            Self::RespSetMacAddress(_) => 514,
            Self::RespGetWifiMode(_) => 515,
            Self::RespSetWifiMode(_) => 516,
            Self::RespSuppDppInit(_) => 517,
            Self::RespSuppDppDeinit(_) => 518,
            Self::RespSuppDppBootstrapGen(_) => 519,
            Self::RespSuppDppStartListen(_) => 520,
            Self::RespSuppDppStopListen(_) => 521,
            Self::RespOtaActivate(_) => 522,
            Self::RespAppGetDesc(_) => 523,
            Self::RespMemMonitor(_) => 524,
            Self::RespWifiScanParams(_) => 525,
            Self::RespWifiSetPs(_) => 526,
            Self::RespWifiGetPs(_) => 527,
            Self::RespOtaBegin(_) => 528,
            Self::RespOtaWrite(_) => 529,
            Self::RespOtaEnd(_) => 530,
            Self::RespSetWifiMaxTxPower(_) => 531,
            Self::RespGetWifiMaxTxPower(_) => 532,
            Self::RespConfigHeartbeat(_) => 533,
            Self::RespWifiInit(_) => 534,
            Self::RespWifiDeinit(_) => 535,
            Self::RespWifiStart(_) => 536,
            Self::RespWifiStop(_) => 537,
            Self::RespWifiConnect(_) => 538,
            Self::RespWifiDisconnect(_) => 539,
            Self::RespWifiSetConfig(_) => 540,
            Self::RespWifiGetConfig(_) => 541,
            Self::RespWifiScanStart(_) => 542,
            Self::RespWifiScanStop(_) => 543,
            Self::RespWifiScanGetApNum(_) => 544,
            Self::RespWifiScanGetApRecords(_) => 545,
            Self::RespWifiClearApList(_) => 546,
            Self::RespWifiRestore(_) => 547,
            Self::RespWifiClearFastConnect(_) => 548,
            Self::RespWifiDeauthSta(_) => 549,
            Self::RespWifiStaGetApInfo(_) => 550,
            Self::RespWifiSetProtocol(_) => 553,
            Self::RespWifiGetProtocol(_) => 554,
            Self::RespWifiSetBandwidth(_) => 555,
            Self::RespWifiGetBandwidth(_) => 556,
            Self::RespWifiSetChannel(_) => 557,
            Self::RespWifiGetChannel(_) => 558,
            Self::RespWifiSetCountry(_) => 559,
            Self::RespWifiGetCountry(_) => 560,
            Self::RespWifiApGetStaList(_) => 567,
            Self::RespWifiApGetStaAid(_) => 568,
            Self::RespWifiSetStorage(_) => 569,
            Self::RespWifiSetInactiveTime(_) => 581,
            Self::RespWifiGetInactiveTime(_) => 582,
            Self::RespWifiSetCountryCode(_) => 590,
            Self::RespWifiGetCountryCode(_) => 591,
            Self::RespWifiStaGetAid(_) => 594,
            Self::RespWifiStaGetNegotiatedPhymode(_) => 595,
            Self::RespWifiStaGetRssi(_) => 597,
            Self::RespWifiSetProtocols(_) => 598,
            Self::RespWifiGetProtocols(_) => 599,
            Self::RespWifiSetBandwidths(_) => 600,
            Self::RespWifiGetBandwidths(_) => 601,
            Self::RespWifiSetBand(_) => 602,
            Self::RespWifiGetBand(_) => 603,
            Self::RespWifiSetBandmode(_) => 604,
            Self::RespWifiGetBandmode(_) => 605,
            Self::RespGetCoprocessorFwversion(_) => 606,
            Self::RespWifiScanGetApRecord(_) => 607,
            Self::RespSetDhcpDns(_) => 608,
            Self::RespGetDhcpDns(_) => 609,
            Self::RespWifiStaTwtConfig(_) => 610,
            Self::RespWifiStaItwtSetup(_) => 611,
            Self::RespWifiStaItwtTeardown(_) => 612,
            Self::RespWifiStaItwtSuspend(_) => 613,
            Self::RespWifiStaItwtGetFlowIdStatus(_) => 614,
            Self::RespWifiStaItwtSendProbeReq(_) => 615,
            Self::RespWifiStaItwtSetTargetWakeTimeOffset(_) => 616,
            Self::RespWifiStaEnterpriseEnable(_) => 617,
            Self::RespWifiStaEnterpriseDisable(_) => 618,
            Self::RespEapSetIdentity(_) => 619,
            Self::RespEapClearIdentity(_) => 620,
            Self::RespEapSetUsername(_) => 621,
            Self::RespEapClearUsername(_) => 622,
            Self::RespEapSetPassword(_) => 623,
            Self::RespEapClearPassword(_) => 624,
            Self::RespEapSetNewPassword(_) => 625,
            Self::RespEapClearNewPassword(_) => 626,
            Self::RespEapSetCaCert(_) => 627,
            Self::RespEapClearCaCert(_) => 628,
            Self::RespEapSetCertificateAndKey(_) => 629,
            Self::RespEapClearCertificateAndKey(_) => 630,
            Self::RespEapGetDisableTimeCheck(_) => 631,
            Self::RespEapSetTtlsPhase2Method(_) => 632,
            Self::RespEapSetSuitebCertification(_) => 633,
            Self::RespEapSetPacFile(_) => 634,
            Self::RespEapSetFastParams(_) => 635,
            Self::RespEapUseDefaultCertBundle(_) => 636,
            Self::RespWifiSetOkcSupport(_) => 637,
            Self::RespEapSetDomainName(_) => 638,
            Self::RespEapSetDisableTimeCheck(_) => 639,
            Self::RespEapSetEapMethods(_) => 640,
            Self::RespIfaceMacAddrSetGet(_) => 641,
            Self::RespIfaceMacAddrLenGet(_) => 642,
            Self::RespFeatureControl(_) => 643,
            Self::RespCustomRpc(_) => 644,
            Self::RespGpioConfig(_) => 645,
            Self::RespGpioReset(_) => 646,
            Self::RespGpioSetLevel(_) => 647,
            Self::RespGpioGetLevel(_) => 648,
            Self::RespGpioSetDirection(_) => 649,
            Self::RespGpioInputEnable(_) => 650,
            Self::RespGpioSetPullMode(_) => 651,
            Self::RespExtCoex(_) => 652,
            Self::EventEspInit(_) => 769,
            Self::EventHeartbeat(_) => 770,
            Self::EventApStaConnected(_) => 771,
            Self::EventApStaDisconnected(_) => 772,
            Self::EventWifiEventNoArgs(_) => 773,
            Self::EventStaScanDone(_) => 774,
            Self::EventStaConnected(_) => 775,
            Self::EventStaDisconnected(_) => 776,
            Self::EventDhcpDns(_) => 777,
            Self::EventStaItwtSetup(_) => 778,
            Self::EventStaItwtTeardown(_) => 779,
            Self::EventStaItwtSuspend(_) => 780,
            Self::EventStaItwtProbe(_) => 781,
            Self::EventSuppDppUriReady(_) => 782,
            Self::EventSuppDppCfgRecvd(_) => 783,
            Self::EventSuppDppFail(_) => 784,
            Self::EventWifiDppUriReady(_) => 785,
            Self::EventWifiDppCfgRecvd(_) => 786,
            Self::EventWifiDppFail(_) => 787,
            Self::EventCustomRpc(_) => 788,
            Self::EventMemMonitor(_) => 789,
        }
    }

    fn encoded_len(&self) -> usize {
        match self {
            Self::ReqGetMacAddress(v) => pb::len_lazy(257, v),
            Self::ReqSetMacAddress(v) => pb::len_lazy(258, v),
            Self::ReqGetWifiMode(v) => pb::len_lazy(259, v),
            Self::ReqSetWifiMode(v) => pb::len_lazy(260, v),
            Self::ReqSuppDppInit(v) => pb::len_lazy(261, v),
            Self::ReqSuppDppDeinit(v) => pb::len_lazy(262, v),
            Self::ReqSuppDppBootstrapGen(v) => pb::len_lazy(263, v),
            Self::ReqSuppDppStartListen(v) => pb::len_lazy(264, v),
            Self::ReqSuppDppStopListen(v) => pb::len_lazy(265, v),
            Self::ReqOtaActivate(v) => pb::len_lazy(266, v),
            Self::ReqAppGetDesc(v) => pb::len_lazy(267, v),
            Self::ReqMemMonitor(v) => pb::len_lazy(268, v),
            Self::ReqWifiScanParams(v) => pb::len_lazy(269, v),
            Self::ReqWifiSetPs(v) => pb::len_lazy(270, v),
            Self::ReqWifiGetPs(v) => pb::len_lazy(271, v),
            Self::ReqOtaBegin(v) => pb::len_lazy(272, v),
            Self::ReqOtaWrite(v) => pb::len_lazy(273, v),
            Self::ReqOtaEnd(v) => pb::len_lazy(274, v),
            Self::ReqSetWifiMaxTxPower(v) => pb::len_lazy(275, v),
            Self::ReqGetWifiMaxTxPower(v) => pb::len_lazy(276, v),
            Self::ReqConfigHeartbeat(v) => pb::len_lazy(277, v),
            Self::ReqWifiInit(v) => pb::len_lazy(278, v),
            Self::ReqWifiDeinit(v) => pb::len_lazy(279, v),
            Self::ReqWifiStart(v) => pb::len_lazy(280, v),
            Self::ReqWifiStop(v) => pb::len_lazy(281, v),
            Self::ReqWifiConnect(v) => pb::len_lazy(282, v),
            Self::ReqWifiDisconnect(v) => pb::len_lazy(283, v),
            Self::ReqWifiSetConfig(v) => pb::len_lazy(284, v),
            Self::ReqWifiGetConfig(v) => pb::len_lazy(285, v),
            Self::ReqWifiScanStart(v) => pb::len_lazy(286, v),
            Self::ReqWifiScanStop(v) => pb::len_lazy(287, v),
            Self::ReqWifiScanGetApNum(v) => pb::len_lazy(288, v),
            Self::ReqWifiScanGetApRecords(v) => pb::len_lazy(289, v),
            Self::ReqWifiClearApList(v) => pb::len_lazy(290, v),
            Self::ReqWifiRestore(v) => pb::len_lazy(291, v),
            Self::ReqWifiClearFastConnect(v) => pb::len_lazy(292, v),
            Self::ReqWifiDeauthSta(v) => pb::len_lazy(293, v),
            Self::ReqWifiStaGetApInfo(v) => pb::len_lazy(294, v),
            Self::ReqWifiSetProtocol(v) => pb::len_lazy(297, v),
            Self::ReqWifiGetProtocol(v) => pb::len_lazy(298, v),
            Self::ReqWifiSetBandwidth(v) => pb::len_lazy(299, v),
            Self::ReqWifiGetBandwidth(v) => pb::len_lazy(300, v),
            Self::ReqWifiSetChannel(v) => pb::len_lazy(301, v),
            Self::ReqWifiGetChannel(v) => pb::len_lazy(302, v),
            Self::ReqWifiSetCountry(v) => pb::len_lazy(303, v),
            Self::ReqWifiGetCountry(v) => pb::len_lazy(304, v),
            Self::ReqWifiApGetStaList(v) => pb::len_lazy(311, v),
            Self::ReqWifiApGetStaAid(v) => pb::len_lazy(312, v),
            Self::ReqWifiSetStorage(v) => pb::len_lazy(313, v),
            Self::ReqWifiSetInactiveTime(v) => pb::len_lazy(325, v),
            Self::ReqWifiGetInactiveTime(v) => pb::len_lazy(326, v),
            Self::ReqWifiSetCountryCode(v) => pb::len_lazy(334, v),
            Self::ReqWifiGetCountryCode(v) => pb::len_lazy(335, v),
            Self::ReqWifiStaGetAid(v) => pb::len_lazy(338, v),
            Self::ReqWifiStaGetNegotiatedPhymode(v) => pb::len_lazy(339, v),
            Self::ReqWifiStaGetRssi(v) => pb::len_lazy(341, v),
            Self::ReqWifiSetProtocols(v) => pb::len_lazy(342, v),
            Self::ReqWifiGetProtocols(v) => pb::len_lazy(343, v),
            Self::ReqWifiSetBandwidths(v) => pb::len_lazy(344, v),
            Self::ReqWifiGetBandwidths(v) => pb::len_lazy(345, v),
            Self::ReqWifiSetBand(v) => pb::len_lazy(346, v),
            Self::ReqWifiGetBand(v) => pb::len_lazy(347, v),
            Self::ReqWifiSetBandmode(v) => pb::len_lazy(348, v),
            Self::ReqWifiGetBandmode(v) => pb::len_lazy(349, v),
            Self::ReqGetCoprocessorFwversion(v) => pb::len_lazy(350, v),
            Self::ReqWifiScanGetApRecord(v) => pb::len_lazy(351, v),
            Self::ReqSetDhcpDns(v) => pb::len_lazy(352, v),
            Self::ReqGetDhcpDns(v) => pb::len_lazy(353, v),
            Self::ReqWifiStaTwtConfig(v) => pb::len_lazy(354, v),
            Self::ReqWifiStaItwtSetup(v) => pb::len_lazy(355, v),
            Self::ReqWifiStaItwtTeardown(v) => pb::len_lazy(356, v),
            Self::ReqWifiStaItwtSuspend(v) => pb::len_lazy(357, v),
            Self::ReqWifiStaItwtGetFlowIdStatus(v) => pb::len_lazy(358, v),
            Self::ReqWifiStaItwtSendProbeReq(v) => pb::len_lazy(359, v),
            Self::ReqWifiStaItwtSetTargetWakeTimeOffset(v) => pb::len_lazy(360, v),
            Self::ReqWifiStaEnterpriseEnable(v) => pb::len_lazy(361, v),
            Self::ReqWifiStaEnterpriseDisable(v) => pb::len_lazy(362, v),
            Self::ReqEapSetIdentity(v) => pb::len_lazy(363, v),
            Self::ReqEapClearIdentity(v) => pb::len_lazy(364, v),
            Self::ReqEapSetUsername(v) => pb::len_lazy(365, v),
            Self::ReqEapClearUsername(v) => pb::len_lazy(366, v),
            Self::ReqEapSetPassword(v) => pb::len_lazy(367, v),
            Self::ReqEapClearPassword(v) => pb::len_lazy(368, v),
            Self::ReqEapSetNewPassword(v) => pb::len_lazy(369, v),
            Self::ReqEapClearNewPassword(v) => pb::len_lazy(370, v),
            Self::ReqEapSetCaCert(v) => pb::len_lazy(371, v),
            Self::ReqEapClearCaCert(v) => pb::len_lazy(372, v),
            Self::ReqEapSetCertificateAndKey(v) => pb::len_lazy(373, v),
            Self::ReqEapClearCertificateAndKey(v) => pb::len_lazy(374, v),
            Self::ReqEapGetDisableTimeCheck(v) => pb::len_lazy(375, v),
            Self::ReqEapSetTtlsPhase2Method(v) => pb::len_lazy(376, v),
            Self::ReqEapSetSuitebCertification(v) => pb::len_lazy(377, v),
            Self::ReqEapSetPacFile(v) => pb::len_lazy(378, v),
            Self::ReqEapSetFastParams(v) => pb::len_lazy(379, v),
            Self::ReqEapUseDefaultCertBundle(v) => pb::len_lazy(380, v),
            Self::ReqWifiSetOkcSupport(v) => pb::len_lazy(381, v),
            Self::ReqEapSetDomainName(v) => pb::len_lazy(382, v),
            Self::ReqEapSetDisableTimeCheck(v) => pb::len_lazy(383, v),
            Self::ReqEapSetEapMethods(v) => pb::len_lazy(384, v),
            Self::ReqIfaceMacAddrSetGet(v) => pb::len_lazy(385, v),
            Self::ReqIfaceMacAddrLenGet(v) => pb::len_lazy(386, v),
            Self::ReqFeatureControl(v) => pb::len_lazy(387, v),
            Self::ReqCustomRpc(v) => pb::len_lazy(388, v),
            Self::ReqGpioConfig(v) => pb::len_lazy(389, v),
            Self::ReqGpioResetPin(v) => pb::len_lazy(390, v),
            Self::ReqGpioSetLevel(v) => pb::len_lazy(391, v),
            Self::ReqGpioGetLevel(v) => pb::len_lazy(392, v),
            Self::ReqGpioSetDirection(v) => pb::len_lazy(393, v),
            Self::ReqGpioInputEnable(v) => pb::len_lazy(394, v),
            Self::ReqGpioSetPullMode(v) => pb::len_lazy(395, v),
            Self::ReqExtCoex(v) => pb::len_lazy(396, v),
            Self::RespGetMacAddress(v) => pb::len_lazy(513, v),
            Self::RespSetMacAddress(v) => pb::len_lazy(514, v),
            Self::RespGetWifiMode(v) => pb::len_lazy(515, v),
            Self::RespSetWifiMode(v) => pb::len_lazy(516, v),
            Self::RespSuppDppInit(v) => pb::len_lazy(517, v),
            Self::RespSuppDppDeinit(v) => pb::len_lazy(518, v),
            Self::RespSuppDppBootstrapGen(v) => pb::len_lazy(519, v),
            Self::RespSuppDppStartListen(v) => pb::len_lazy(520, v),
            Self::RespSuppDppStopListen(v) => pb::len_lazy(521, v),
            Self::RespOtaActivate(v) => pb::len_lazy(522, v),
            Self::RespAppGetDesc(v) => pb::len_lazy(523, v),
            Self::RespMemMonitor(v) => pb::len_lazy(524, v),
            Self::RespWifiScanParams(v) => pb::len_lazy(525, v),
            Self::RespWifiSetPs(v) => pb::len_lazy(526, v),
            Self::RespWifiGetPs(v) => pb::len_lazy(527, v),
            Self::RespOtaBegin(v) => pb::len_lazy(528, v),
            Self::RespOtaWrite(v) => pb::len_lazy(529, v),
            Self::RespOtaEnd(v) => pb::len_lazy(530, v),
            Self::RespSetWifiMaxTxPower(v) => pb::len_lazy(531, v),
            Self::RespGetWifiMaxTxPower(v) => pb::len_lazy(532, v),
            Self::RespConfigHeartbeat(v) => pb::len_lazy(533, v),
            Self::RespWifiInit(v) => pb::len_lazy(534, v),
            Self::RespWifiDeinit(v) => pb::len_lazy(535, v),
            Self::RespWifiStart(v) => pb::len_lazy(536, v),
            Self::RespWifiStop(v) => pb::len_lazy(537, v),
            Self::RespWifiConnect(v) => pb::len_lazy(538, v),
            Self::RespWifiDisconnect(v) => pb::len_lazy(539, v),
            Self::RespWifiSetConfig(v) => pb::len_lazy(540, v),
            Self::RespWifiGetConfig(v) => pb::len_lazy(541, v),
            Self::RespWifiScanStart(v) => pb::len_lazy(542, v),
            Self::RespWifiScanStop(v) => pb::len_lazy(543, v),
            Self::RespWifiScanGetApNum(v) => pb::len_lazy(544, v),
            Self::RespWifiScanGetApRecords(v) => pb::len_lazy(545, v),
            Self::RespWifiClearApList(v) => pb::len_lazy(546, v),
            Self::RespWifiRestore(v) => pb::len_lazy(547, v),
            Self::RespWifiClearFastConnect(v) => pb::len_lazy(548, v),
            Self::RespWifiDeauthSta(v) => pb::len_lazy(549, v),
            Self::RespWifiStaGetApInfo(v) => pb::len_lazy(550, v),
            Self::RespWifiSetProtocol(v) => pb::len_lazy(553, v),
            Self::RespWifiGetProtocol(v) => pb::len_lazy(554, v),
            Self::RespWifiSetBandwidth(v) => pb::len_lazy(555, v),
            Self::RespWifiGetBandwidth(v) => pb::len_lazy(556, v),
            Self::RespWifiSetChannel(v) => pb::len_lazy(557, v),
            Self::RespWifiGetChannel(v) => pb::len_lazy(558, v),
            Self::RespWifiSetCountry(v) => pb::len_lazy(559, v),
            Self::RespWifiGetCountry(v) => pb::len_lazy(560, v),
            Self::RespWifiApGetStaList(v) => pb::len_lazy(567, v),
            Self::RespWifiApGetStaAid(v) => pb::len_lazy(568, v),
            Self::RespWifiSetStorage(v) => pb::len_lazy(569, v),
            Self::RespWifiSetInactiveTime(v) => pb::len_lazy(581, v),
            Self::RespWifiGetInactiveTime(v) => pb::len_lazy(582, v),
            Self::RespWifiSetCountryCode(v) => pb::len_lazy(590, v),
            Self::RespWifiGetCountryCode(v) => pb::len_lazy(591, v),
            Self::RespWifiStaGetAid(v) => pb::len_lazy(594, v),
            Self::RespWifiStaGetNegotiatedPhymode(v) => pb::len_lazy(595, v),
            Self::RespWifiStaGetRssi(v) => pb::len_lazy(597, v),
            Self::RespWifiSetProtocols(v) => pb::len_lazy(598, v),
            Self::RespWifiGetProtocols(v) => pb::len_lazy(599, v),
            Self::RespWifiSetBandwidths(v) => pb::len_lazy(600, v),
            Self::RespWifiGetBandwidths(v) => pb::len_lazy(601, v),
            Self::RespWifiSetBand(v) => pb::len_lazy(602, v),
            Self::RespWifiGetBand(v) => pb::len_lazy(603, v),
            Self::RespWifiSetBandmode(v) => pb::len_lazy(604, v),
            Self::RespWifiGetBandmode(v) => pb::len_lazy(605, v),
            Self::RespGetCoprocessorFwversion(v) => pb::len_lazy(606, v),
            Self::RespWifiScanGetApRecord(v) => pb::len_lazy(607, v),
            Self::RespSetDhcpDns(v) => pb::len_lazy(608, v),
            Self::RespGetDhcpDns(v) => pb::len_lazy(609, v),
            Self::RespWifiStaTwtConfig(v) => pb::len_lazy(610, v),
            Self::RespWifiStaItwtSetup(v) => pb::len_lazy(611, v),
            Self::RespWifiStaItwtTeardown(v) => pb::len_lazy(612, v),
            Self::RespWifiStaItwtSuspend(v) => pb::len_lazy(613, v),
            Self::RespWifiStaItwtGetFlowIdStatus(v) => pb::len_lazy(614, v),
            Self::RespWifiStaItwtSendProbeReq(v) => pb::len_lazy(615, v),
            Self::RespWifiStaItwtSetTargetWakeTimeOffset(v) => pb::len_lazy(616, v),
            Self::RespWifiStaEnterpriseEnable(v) => pb::len_lazy(617, v),
            Self::RespWifiStaEnterpriseDisable(v) => pb::len_lazy(618, v),
            Self::RespEapSetIdentity(v) => pb::len_lazy(619, v),
            Self::RespEapClearIdentity(v) => pb::len_lazy(620, v),
            Self::RespEapSetUsername(v) => pb::len_lazy(621, v),
            Self::RespEapClearUsername(v) => pb::len_lazy(622, v),
            Self::RespEapSetPassword(v) => pb::len_lazy(623, v),
            Self::RespEapClearPassword(v) => pb::len_lazy(624, v),
            Self::RespEapSetNewPassword(v) => pb::len_lazy(625, v),
            Self::RespEapClearNewPassword(v) => pb::len_lazy(626, v),
            Self::RespEapSetCaCert(v) => pb::len_lazy(627, v),
            Self::RespEapClearCaCert(v) => pb::len_lazy(628, v),
            Self::RespEapSetCertificateAndKey(v) => pb::len_lazy(629, v),
            Self::RespEapClearCertificateAndKey(v) => pb::len_lazy(630, v),
            Self::RespEapGetDisableTimeCheck(v) => pb::len_lazy(631, v),
            Self::RespEapSetTtlsPhase2Method(v) => pb::len_lazy(632, v),
            Self::RespEapSetSuitebCertification(v) => pb::len_lazy(633, v),
            Self::RespEapSetPacFile(v) => pb::len_lazy(634, v),
            Self::RespEapSetFastParams(v) => pb::len_lazy(635, v),
            Self::RespEapUseDefaultCertBundle(v) => pb::len_lazy(636, v),
            Self::RespWifiSetOkcSupport(v) => pb::len_lazy(637, v),
            Self::RespEapSetDomainName(v) => pb::len_lazy(638, v),
            Self::RespEapSetDisableTimeCheck(v) => pb::len_lazy(639, v),
            Self::RespEapSetEapMethods(v) => pb::len_lazy(640, v),
            Self::RespIfaceMacAddrSetGet(v) => pb::len_lazy(641, v),
            Self::RespIfaceMacAddrLenGet(v) => pb::len_lazy(642, v),
            Self::RespFeatureControl(v) => pb::len_lazy(643, v),
            Self::RespCustomRpc(v) => pb::len_lazy(644, v),
            Self::RespGpioConfig(v) => pb::len_lazy(645, v),
            Self::RespGpioReset(v) => pb::len_lazy(646, v),
            Self::RespGpioSetLevel(v) => pb::len_lazy(647, v),
            Self::RespGpioGetLevel(v) => pb::len_lazy(648, v),
            Self::RespGpioSetDirection(v) => pb::len_lazy(649, v),
            Self::RespGpioInputEnable(v) => pb::len_lazy(650, v),
            Self::RespGpioSetPullMode(v) => pb::len_lazy(651, v),
            Self::RespExtCoex(v) => pb::len_lazy(652, v),
            Self::EventEspInit(v) => pb::len_lazy(769, v),
            Self::EventHeartbeat(v) => pb::len_lazy(770, v),
            Self::EventApStaConnected(v) => pb::len_lazy(771, v),
            Self::EventApStaDisconnected(v) => pb::len_lazy(772, v),
            Self::EventWifiEventNoArgs(v) => pb::len_lazy(773, v),
            Self::EventStaScanDone(v) => pb::len_lazy(774, v),
            Self::EventStaConnected(v) => pb::len_lazy(775, v),
            Self::EventStaDisconnected(v) => pb::len_lazy(776, v),
            Self::EventDhcpDns(v) => pb::len_lazy(777, v),
            Self::EventStaItwtSetup(v) => pb::len_lazy(778, v),
            Self::EventStaItwtTeardown(v) => pb::len_lazy(779, v),
            Self::EventStaItwtSuspend(v) => pb::len_lazy(780, v),
            Self::EventStaItwtProbe(v) => pb::len_lazy(781, v),
            Self::EventSuppDppUriReady(v) => pb::len_lazy(782, v),
            Self::EventSuppDppCfgRecvd(v) => pb::len_lazy(783, v),
            Self::EventSuppDppFail(v) => pb::len_lazy(784, v),
            Self::EventWifiDppUriReady(v) => pb::len_lazy(785, v),
            Self::EventWifiDppCfgRecvd(v) => pb::len_lazy(786, v),
            Self::EventWifiDppFail(v) => pb::len_lazy(787, v),
            Self::EventCustomRpc(v) => pb::len_lazy(788, v),
            Self::EventMemMonitor(v) => pb::len_lazy(789, v),
        }
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        match self {
            Self::ReqGetMacAddress(v) => w.lazy(257, v),
            Self::ReqSetMacAddress(v) => w.lazy(258, v),
            Self::ReqGetWifiMode(v) => w.lazy(259, v),
            Self::ReqSetWifiMode(v) => w.lazy(260, v),
            Self::ReqSuppDppInit(v) => w.lazy(261, v),
            Self::ReqSuppDppDeinit(v) => w.lazy(262, v),
            Self::ReqSuppDppBootstrapGen(v) => w.lazy(263, v),
            Self::ReqSuppDppStartListen(v) => w.lazy(264, v),
            Self::ReqSuppDppStopListen(v) => w.lazy(265, v),
            Self::ReqOtaActivate(v) => w.lazy(266, v),
            Self::ReqAppGetDesc(v) => w.lazy(267, v),
            Self::ReqMemMonitor(v) => w.lazy(268, v),
            Self::ReqWifiScanParams(v) => w.lazy(269, v),
            Self::ReqWifiSetPs(v) => w.lazy(270, v),
            Self::ReqWifiGetPs(v) => w.lazy(271, v),
            Self::ReqOtaBegin(v) => w.lazy(272, v),
            Self::ReqOtaWrite(v) => w.lazy(273, v),
            Self::ReqOtaEnd(v) => w.lazy(274, v),
            Self::ReqSetWifiMaxTxPower(v) => w.lazy(275, v),
            Self::ReqGetWifiMaxTxPower(v) => w.lazy(276, v),
            Self::ReqConfigHeartbeat(v) => w.lazy(277, v),
            Self::ReqWifiInit(v) => w.lazy(278, v),
            Self::ReqWifiDeinit(v) => w.lazy(279, v),
            Self::ReqWifiStart(v) => w.lazy(280, v),
            Self::ReqWifiStop(v) => w.lazy(281, v),
            Self::ReqWifiConnect(v) => w.lazy(282, v),
            Self::ReqWifiDisconnect(v) => w.lazy(283, v),
            Self::ReqWifiSetConfig(v) => w.lazy(284, v),
            Self::ReqWifiGetConfig(v) => w.lazy(285, v),
            Self::ReqWifiScanStart(v) => w.lazy(286, v),
            Self::ReqWifiScanStop(v) => w.lazy(287, v),
            Self::ReqWifiScanGetApNum(v) => w.lazy(288, v),
            Self::ReqWifiScanGetApRecords(v) => w.lazy(289, v),
            Self::ReqWifiClearApList(v) => w.lazy(290, v),
            Self::ReqWifiRestore(v) => w.lazy(291, v),
            Self::ReqWifiClearFastConnect(v) => w.lazy(292, v),
            Self::ReqWifiDeauthSta(v) => w.lazy(293, v),
            Self::ReqWifiStaGetApInfo(v) => w.lazy(294, v),
            Self::ReqWifiSetProtocol(v) => w.lazy(297, v),
            Self::ReqWifiGetProtocol(v) => w.lazy(298, v),
            Self::ReqWifiSetBandwidth(v) => w.lazy(299, v),
            Self::ReqWifiGetBandwidth(v) => w.lazy(300, v),
            Self::ReqWifiSetChannel(v) => w.lazy(301, v),
            Self::ReqWifiGetChannel(v) => w.lazy(302, v),
            Self::ReqWifiSetCountry(v) => w.lazy(303, v),
            Self::ReqWifiGetCountry(v) => w.lazy(304, v),
            Self::ReqWifiApGetStaList(v) => w.lazy(311, v),
            Self::ReqWifiApGetStaAid(v) => w.lazy(312, v),
            Self::ReqWifiSetStorage(v) => w.lazy(313, v),
            Self::ReqWifiSetInactiveTime(v) => w.lazy(325, v),
            Self::ReqWifiGetInactiveTime(v) => w.lazy(326, v),
            Self::ReqWifiSetCountryCode(v) => w.lazy(334, v),
            Self::ReqWifiGetCountryCode(v) => w.lazy(335, v),
            Self::ReqWifiStaGetAid(v) => w.lazy(338, v),
            Self::ReqWifiStaGetNegotiatedPhymode(v) => w.lazy(339, v),
            Self::ReqWifiStaGetRssi(v) => w.lazy(341, v),
            Self::ReqWifiSetProtocols(v) => w.lazy(342, v),
            Self::ReqWifiGetProtocols(v) => w.lazy(343, v),
            Self::ReqWifiSetBandwidths(v) => w.lazy(344, v),
            Self::ReqWifiGetBandwidths(v) => w.lazy(345, v),
            Self::ReqWifiSetBand(v) => w.lazy(346, v),
            Self::ReqWifiGetBand(v) => w.lazy(347, v),
            Self::ReqWifiSetBandmode(v) => w.lazy(348, v),
            Self::ReqWifiGetBandmode(v) => w.lazy(349, v),
            Self::ReqGetCoprocessorFwversion(v) => w.lazy(350, v),
            Self::ReqWifiScanGetApRecord(v) => w.lazy(351, v),
            Self::ReqSetDhcpDns(v) => w.lazy(352, v),
            Self::ReqGetDhcpDns(v) => w.lazy(353, v),
            Self::ReqWifiStaTwtConfig(v) => w.lazy(354, v),
            Self::ReqWifiStaItwtSetup(v) => w.lazy(355, v),
            Self::ReqWifiStaItwtTeardown(v) => w.lazy(356, v),
            Self::ReqWifiStaItwtSuspend(v) => w.lazy(357, v),
            Self::ReqWifiStaItwtGetFlowIdStatus(v) => w.lazy(358, v),
            Self::ReqWifiStaItwtSendProbeReq(v) => w.lazy(359, v),
            Self::ReqWifiStaItwtSetTargetWakeTimeOffset(v) => w.lazy(360, v),
            Self::ReqWifiStaEnterpriseEnable(v) => w.lazy(361, v),
            Self::ReqWifiStaEnterpriseDisable(v) => w.lazy(362, v),
            Self::ReqEapSetIdentity(v) => w.lazy(363, v),
            Self::ReqEapClearIdentity(v) => w.lazy(364, v),
            Self::ReqEapSetUsername(v) => w.lazy(365, v),
            Self::ReqEapClearUsername(v) => w.lazy(366, v),
            Self::ReqEapSetPassword(v) => w.lazy(367, v),
            Self::ReqEapClearPassword(v) => w.lazy(368, v),
            Self::ReqEapSetNewPassword(v) => w.lazy(369, v),
            Self::ReqEapClearNewPassword(v) => w.lazy(370, v),
            Self::ReqEapSetCaCert(v) => w.lazy(371, v),
            Self::ReqEapClearCaCert(v) => w.lazy(372, v),
            Self::ReqEapSetCertificateAndKey(v) => w.lazy(373, v),
            Self::ReqEapClearCertificateAndKey(v) => w.lazy(374, v),
            Self::ReqEapGetDisableTimeCheck(v) => w.lazy(375, v),
            Self::ReqEapSetTtlsPhase2Method(v) => w.lazy(376, v),
            Self::ReqEapSetSuitebCertification(v) => w.lazy(377, v),
            Self::ReqEapSetPacFile(v) => w.lazy(378, v),
            Self::ReqEapSetFastParams(v) => w.lazy(379, v),
            Self::ReqEapUseDefaultCertBundle(v) => w.lazy(380, v),
            Self::ReqWifiSetOkcSupport(v) => w.lazy(381, v),
            Self::ReqEapSetDomainName(v) => w.lazy(382, v),
            Self::ReqEapSetDisableTimeCheck(v) => w.lazy(383, v),
            Self::ReqEapSetEapMethods(v) => w.lazy(384, v),
            Self::ReqIfaceMacAddrSetGet(v) => w.lazy(385, v),
            Self::ReqIfaceMacAddrLenGet(v) => w.lazy(386, v),
            Self::ReqFeatureControl(v) => w.lazy(387, v),
            Self::ReqCustomRpc(v) => w.lazy(388, v),
            Self::ReqGpioConfig(v) => w.lazy(389, v),
            Self::ReqGpioResetPin(v) => w.lazy(390, v),
            Self::ReqGpioSetLevel(v) => w.lazy(391, v),
            Self::ReqGpioGetLevel(v) => w.lazy(392, v),
            Self::ReqGpioSetDirection(v) => w.lazy(393, v),
            Self::ReqGpioInputEnable(v) => w.lazy(394, v),
            Self::ReqGpioSetPullMode(v) => w.lazy(395, v),
            Self::ReqExtCoex(v) => w.lazy(396, v),
            Self::RespGetMacAddress(v) => w.lazy(513, v),
            Self::RespSetMacAddress(v) => w.lazy(514, v),
            Self::RespGetWifiMode(v) => w.lazy(515, v),
            Self::RespSetWifiMode(v) => w.lazy(516, v),
            Self::RespSuppDppInit(v) => w.lazy(517, v),
            Self::RespSuppDppDeinit(v) => w.lazy(518, v),
            Self::RespSuppDppBootstrapGen(v) => w.lazy(519, v),
            Self::RespSuppDppStartListen(v) => w.lazy(520, v),
            Self::RespSuppDppStopListen(v) => w.lazy(521, v),
            Self::RespOtaActivate(v) => w.lazy(522, v),
            Self::RespAppGetDesc(v) => w.lazy(523, v),
            Self::RespMemMonitor(v) => w.lazy(524, v),
            Self::RespWifiScanParams(v) => w.lazy(525, v),
            Self::RespWifiSetPs(v) => w.lazy(526, v),
            Self::RespWifiGetPs(v) => w.lazy(527, v),
            Self::RespOtaBegin(v) => w.lazy(528, v),
            Self::RespOtaWrite(v) => w.lazy(529, v),
            Self::RespOtaEnd(v) => w.lazy(530, v),
            Self::RespSetWifiMaxTxPower(v) => w.lazy(531, v),
            Self::RespGetWifiMaxTxPower(v) => w.lazy(532, v),
            Self::RespConfigHeartbeat(v) => w.lazy(533, v),
            Self::RespWifiInit(v) => w.lazy(534, v),
            Self::RespWifiDeinit(v) => w.lazy(535, v),
            Self::RespWifiStart(v) => w.lazy(536, v),
            Self::RespWifiStop(v) => w.lazy(537, v),
            Self::RespWifiConnect(v) => w.lazy(538, v),
            Self::RespWifiDisconnect(v) => w.lazy(539, v),
            Self::RespWifiSetConfig(v) => w.lazy(540, v),
            Self::RespWifiGetConfig(v) => w.lazy(541, v),
            Self::RespWifiScanStart(v) => w.lazy(542, v),
            Self::RespWifiScanStop(v) => w.lazy(543, v),
            Self::RespWifiScanGetApNum(v) => w.lazy(544, v),
            Self::RespWifiScanGetApRecords(v) => w.lazy(545, v),
            Self::RespWifiClearApList(v) => w.lazy(546, v),
            Self::RespWifiRestore(v) => w.lazy(547, v),
            Self::RespWifiClearFastConnect(v) => w.lazy(548, v),
            Self::RespWifiDeauthSta(v) => w.lazy(549, v),
            Self::RespWifiStaGetApInfo(v) => w.lazy(550, v),
            Self::RespWifiSetProtocol(v) => w.lazy(553, v),
            Self::RespWifiGetProtocol(v) => w.lazy(554, v),
            Self::RespWifiSetBandwidth(v) => w.lazy(555, v),
            Self::RespWifiGetBandwidth(v) => w.lazy(556, v),
            Self::RespWifiSetChannel(v) => w.lazy(557, v),
            Self::RespWifiGetChannel(v) => w.lazy(558, v),
            Self::RespWifiSetCountry(v) => w.lazy(559, v),
            Self::RespWifiGetCountry(v) => w.lazy(560, v),
            Self::RespWifiApGetStaList(v) => w.lazy(567, v),
            Self::RespWifiApGetStaAid(v) => w.lazy(568, v),
            Self::RespWifiSetStorage(v) => w.lazy(569, v),
            Self::RespWifiSetInactiveTime(v) => w.lazy(581, v),
            Self::RespWifiGetInactiveTime(v) => w.lazy(582, v),
            Self::RespWifiSetCountryCode(v) => w.lazy(590, v),
            Self::RespWifiGetCountryCode(v) => w.lazy(591, v),
            Self::RespWifiStaGetAid(v) => w.lazy(594, v),
            Self::RespWifiStaGetNegotiatedPhymode(v) => w.lazy(595, v),
            Self::RespWifiStaGetRssi(v) => w.lazy(597, v),
            Self::RespWifiSetProtocols(v) => w.lazy(598, v),
            Self::RespWifiGetProtocols(v) => w.lazy(599, v),
            Self::RespWifiSetBandwidths(v) => w.lazy(600, v),
            Self::RespWifiGetBandwidths(v) => w.lazy(601, v),
            Self::RespWifiSetBand(v) => w.lazy(602, v),
            Self::RespWifiGetBand(v) => w.lazy(603, v),
            Self::RespWifiSetBandmode(v) => w.lazy(604, v),
            Self::RespWifiGetBandmode(v) => w.lazy(605, v),
            Self::RespGetCoprocessorFwversion(v) => w.lazy(606, v),
            Self::RespWifiScanGetApRecord(v) => w.lazy(607, v),
            Self::RespSetDhcpDns(v) => w.lazy(608, v),
            Self::RespGetDhcpDns(v) => w.lazy(609, v),
            Self::RespWifiStaTwtConfig(v) => w.lazy(610, v),
            Self::RespWifiStaItwtSetup(v) => w.lazy(611, v),
            Self::RespWifiStaItwtTeardown(v) => w.lazy(612, v),
            Self::RespWifiStaItwtSuspend(v) => w.lazy(613, v),
            Self::RespWifiStaItwtGetFlowIdStatus(v) => w.lazy(614, v),
            Self::RespWifiStaItwtSendProbeReq(v) => w.lazy(615, v),
            Self::RespWifiStaItwtSetTargetWakeTimeOffset(v) => w.lazy(616, v),
            Self::RespWifiStaEnterpriseEnable(v) => w.lazy(617, v),
            Self::RespWifiStaEnterpriseDisable(v) => w.lazy(618, v),
            Self::RespEapSetIdentity(v) => w.lazy(619, v),
            Self::RespEapClearIdentity(v) => w.lazy(620, v),
            Self::RespEapSetUsername(v) => w.lazy(621, v),
            Self::RespEapClearUsername(v) => w.lazy(622, v),
            Self::RespEapSetPassword(v) => w.lazy(623, v),
            Self::RespEapClearPassword(v) => w.lazy(624, v),
            Self::RespEapSetNewPassword(v) => w.lazy(625, v),
            Self::RespEapClearNewPassword(v) => w.lazy(626, v),
            Self::RespEapSetCaCert(v) => w.lazy(627, v),
            Self::RespEapClearCaCert(v) => w.lazy(628, v),
            Self::RespEapSetCertificateAndKey(v) => w.lazy(629, v),
            Self::RespEapClearCertificateAndKey(v) => w.lazy(630, v),
            Self::RespEapGetDisableTimeCheck(v) => w.lazy(631, v),
            Self::RespEapSetTtlsPhase2Method(v) => w.lazy(632, v),
            Self::RespEapSetSuitebCertification(v) => w.lazy(633, v),
            Self::RespEapSetPacFile(v) => w.lazy(634, v),
            Self::RespEapSetFastParams(v) => w.lazy(635, v),
            Self::RespEapUseDefaultCertBundle(v) => w.lazy(636, v),
            Self::RespWifiSetOkcSupport(v) => w.lazy(637, v),
            Self::RespEapSetDomainName(v) => w.lazy(638, v),
            Self::RespEapSetDisableTimeCheck(v) => w.lazy(639, v),
            Self::RespEapSetEapMethods(v) => w.lazy(640, v),
            Self::RespIfaceMacAddrSetGet(v) => w.lazy(641, v),
            Self::RespIfaceMacAddrLenGet(v) => w.lazy(642, v),
            Self::RespFeatureControl(v) => w.lazy(643, v),
            Self::RespCustomRpc(v) => w.lazy(644, v),
            Self::RespGpioConfig(v) => w.lazy(645, v),
            Self::RespGpioReset(v) => w.lazy(646, v),
            Self::RespGpioSetLevel(v) => w.lazy(647, v),
            Self::RespGpioGetLevel(v) => w.lazy(648, v),
            Self::RespGpioSetDirection(v) => w.lazy(649, v),
            Self::RespGpioInputEnable(v) => w.lazy(650, v),
            Self::RespGpioSetPullMode(v) => w.lazy(651, v),
            Self::RespExtCoex(v) => w.lazy(652, v),
            Self::EventEspInit(v) => w.lazy(769, v),
            Self::EventHeartbeat(v) => w.lazy(770, v),
            Self::EventApStaConnected(v) => w.lazy(771, v),
            Self::EventApStaDisconnected(v) => w.lazy(772, v),
            Self::EventWifiEventNoArgs(v) => w.lazy(773, v),
            Self::EventStaScanDone(v) => w.lazy(774, v),
            Self::EventStaConnected(v) => w.lazy(775, v),
            Self::EventStaDisconnected(v) => w.lazy(776, v),
            Self::EventDhcpDns(v) => w.lazy(777, v),
            Self::EventStaItwtSetup(v) => w.lazy(778, v),
            Self::EventStaItwtTeardown(v) => w.lazy(779, v),
            Self::EventStaItwtSuspend(v) => w.lazy(780, v),
            Self::EventStaItwtProbe(v) => w.lazy(781, v),
            Self::EventSuppDppUriReady(v) => w.lazy(782, v),
            Self::EventSuppDppCfgRecvd(v) => w.lazy(783, v),
            Self::EventSuppDppFail(v) => w.lazy(784, v),
            Self::EventWifiDppUriReady(v) => w.lazy(785, v),
            Self::EventWifiDppCfgRecvd(v) => w.lazy(786, v),
            Self::EventWifiDppFail(v) => w.lazy(787, v),
            Self::EventCustomRpc(v) => w.lazy(788, v),
            Self::EventMemMonitor(v) => w.lazy(789, v),
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Rpc<'a> {
    pub msg_type: RpcType,
    pub msg_id: RpcId,
    pub uid: u32,
    pub payload: Option<RpcPayload<'a>>,
}

impl pb::Encode for Rpc<'_> {
    fn encoded_len(&self) -> usize {
        let mut n = 0;
        if self.msg_type.0 != 0 { n += pb::len_varint(1, self.msg_type.0 as i64 as u64); }
        if self.msg_id.0 != 0 { n += pb::len_varint(2, self.msg_id.0 as i64 as u64); }
        if self.uid != 0 { n += pb::len_varint(3, u64::from(self.uid)); }
        if let Some(o) = &self.payload { n += o.encoded_len(); }
        n
    }

    fn encode_fields(&self, w: &mut pb::Writer<'_>) {
        if self.msg_type.0 != 0 { w.varint(1, self.msg_type.0 as i64 as u64); }
        if self.msg_id.0 != 0 { w.varint(2, self.msg_id.0 as i64 as u64); }
        if self.uid != 0 { w.varint(3, u64::from(self.uid)); }
        if let Some(o) = &self.payload { o.encode_fields(w); }
    }
}

impl<'a> pb::Message<'a> for Rpc<'a> {
    fn merge_field(&mut self, field: pb::Field<'a>) -> Result<(), pb::DecodeError> {
        match field.number {
            1 => self.msg_type = RpcType(field.int32()?),
            2 => self.msg_id = RpcId(field.int32()?),
            3 => self.uid = field.uint32()?,
            257 => self.payload = Some(RpcPayload::ReqGetMacAddress(field.lazy()?)),
            258 => self.payload = Some(RpcPayload::ReqSetMacAddress(field.lazy()?)),
            259 => self.payload = Some(RpcPayload::ReqGetWifiMode(field.lazy()?)),
            260 => self.payload = Some(RpcPayload::ReqSetWifiMode(field.lazy()?)),
            261 => self.payload = Some(RpcPayload::ReqSuppDppInit(field.lazy()?)),
            262 => self.payload = Some(RpcPayload::ReqSuppDppDeinit(field.lazy()?)),
            263 => self.payload = Some(RpcPayload::ReqSuppDppBootstrapGen(field.lazy()?)),
            264 => self.payload = Some(RpcPayload::ReqSuppDppStartListen(field.lazy()?)),
            265 => self.payload = Some(RpcPayload::ReqSuppDppStopListen(field.lazy()?)),
            266 => self.payload = Some(RpcPayload::ReqOtaActivate(field.lazy()?)),
            267 => self.payload = Some(RpcPayload::ReqAppGetDesc(field.lazy()?)),
            268 => self.payload = Some(RpcPayload::ReqMemMonitor(field.lazy()?)),
            269 => self.payload = Some(RpcPayload::ReqWifiScanParams(field.lazy()?)),
            270 => self.payload = Some(RpcPayload::ReqWifiSetPs(field.lazy()?)),
            271 => self.payload = Some(RpcPayload::ReqWifiGetPs(field.lazy()?)),
            272 => self.payload = Some(RpcPayload::ReqOtaBegin(field.lazy()?)),
            273 => self.payload = Some(RpcPayload::ReqOtaWrite(field.lazy()?)),
            274 => self.payload = Some(RpcPayload::ReqOtaEnd(field.lazy()?)),
            275 => self.payload = Some(RpcPayload::ReqSetWifiMaxTxPower(field.lazy()?)),
            276 => self.payload = Some(RpcPayload::ReqGetWifiMaxTxPower(field.lazy()?)),
            277 => self.payload = Some(RpcPayload::ReqConfigHeartbeat(field.lazy()?)),
            278 => self.payload = Some(RpcPayload::ReqWifiInit(field.lazy()?)),
            279 => self.payload = Some(RpcPayload::ReqWifiDeinit(field.lazy()?)),
            280 => self.payload = Some(RpcPayload::ReqWifiStart(field.lazy()?)),
            281 => self.payload = Some(RpcPayload::ReqWifiStop(field.lazy()?)),
            282 => self.payload = Some(RpcPayload::ReqWifiConnect(field.lazy()?)),
            283 => self.payload = Some(RpcPayload::ReqWifiDisconnect(field.lazy()?)),
            284 => self.payload = Some(RpcPayload::ReqWifiSetConfig(field.lazy()?)),
            285 => self.payload = Some(RpcPayload::ReqWifiGetConfig(field.lazy()?)),
            286 => self.payload = Some(RpcPayload::ReqWifiScanStart(field.lazy()?)),
            287 => self.payload = Some(RpcPayload::ReqWifiScanStop(field.lazy()?)),
            288 => self.payload = Some(RpcPayload::ReqWifiScanGetApNum(field.lazy()?)),
            289 => self.payload = Some(RpcPayload::ReqWifiScanGetApRecords(field.lazy()?)),
            290 => self.payload = Some(RpcPayload::ReqWifiClearApList(field.lazy()?)),
            291 => self.payload = Some(RpcPayload::ReqWifiRestore(field.lazy()?)),
            292 => self.payload = Some(RpcPayload::ReqWifiClearFastConnect(field.lazy()?)),
            293 => self.payload = Some(RpcPayload::ReqWifiDeauthSta(field.lazy()?)),
            294 => self.payload = Some(RpcPayload::ReqWifiStaGetApInfo(field.lazy()?)),
            297 => self.payload = Some(RpcPayload::ReqWifiSetProtocol(field.lazy()?)),
            298 => self.payload = Some(RpcPayload::ReqWifiGetProtocol(field.lazy()?)),
            299 => self.payload = Some(RpcPayload::ReqWifiSetBandwidth(field.lazy()?)),
            300 => self.payload = Some(RpcPayload::ReqWifiGetBandwidth(field.lazy()?)),
            301 => self.payload = Some(RpcPayload::ReqWifiSetChannel(field.lazy()?)),
            302 => self.payload = Some(RpcPayload::ReqWifiGetChannel(field.lazy()?)),
            303 => self.payload = Some(RpcPayload::ReqWifiSetCountry(field.lazy()?)),
            304 => self.payload = Some(RpcPayload::ReqWifiGetCountry(field.lazy()?)),
            311 => self.payload = Some(RpcPayload::ReqWifiApGetStaList(field.lazy()?)),
            312 => self.payload = Some(RpcPayload::ReqWifiApGetStaAid(field.lazy()?)),
            313 => self.payload = Some(RpcPayload::ReqWifiSetStorage(field.lazy()?)),
            325 => self.payload = Some(RpcPayload::ReqWifiSetInactiveTime(field.lazy()?)),
            326 => self.payload = Some(RpcPayload::ReqWifiGetInactiveTime(field.lazy()?)),
            334 => self.payload = Some(RpcPayload::ReqWifiSetCountryCode(field.lazy()?)),
            335 => self.payload = Some(RpcPayload::ReqWifiGetCountryCode(field.lazy()?)),
            338 => self.payload = Some(RpcPayload::ReqWifiStaGetAid(field.lazy()?)),
            339 => self.payload = Some(RpcPayload::ReqWifiStaGetNegotiatedPhymode(field.lazy()?)),
            341 => self.payload = Some(RpcPayload::ReqWifiStaGetRssi(field.lazy()?)),
            342 => self.payload = Some(RpcPayload::ReqWifiSetProtocols(field.lazy()?)),
            343 => self.payload = Some(RpcPayload::ReqWifiGetProtocols(field.lazy()?)),
            344 => self.payload = Some(RpcPayload::ReqWifiSetBandwidths(field.lazy()?)),
            345 => self.payload = Some(RpcPayload::ReqWifiGetBandwidths(field.lazy()?)),
            346 => self.payload = Some(RpcPayload::ReqWifiSetBand(field.lazy()?)),
            347 => self.payload = Some(RpcPayload::ReqWifiGetBand(field.lazy()?)),
            348 => self.payload = Some(RpcPayload::ReqWifiSetBandmode(field.lazy()?)),
            349 => self.payload = Some(RpcPayload::ReqWifiGetBandmode(field.lazy()?)),
            350 => self.payload = Some(RpcPayload::ReqGetCoprocessorFwversion(field.lazy()?)),
            351 => self.payload = Some(RpcPayload::ReqWifiScanGetApRecord(field.lazy()?)),
            352 => self.payload = Some(RpcPayload::ReqSetDhcpDns(field.lazy()?)),
            353 => self.payload = Some(RpcPayload::ReqGetDhcpDns(field.lazy()?)),
            354 => self.payload = Some(RpcPayload::ReqWifiStaTwtConfig(field.lazy()?)),
            355 => self.payload = Some(RpcPayload::ReqWifiStaItwtSetup(field.lazy()?)),
            356 => self.payload = Some(RpcPayload::ReqWifiStaItwtTeardown(field.lazy()?)),
            357 => self.payload = Some(RpcPayload::ReqWifiStaItwtSuspend(field.lazy()?)),
            358 => self.payload = Some(RpcPayload::ReqWifiStaItwtGetFlowIdStatus(field.lazy()?)),
            359 => self.payload = Some(RpcPayload::ReqWifiStaItwtSendProbeReq(field.lazy()?)),
            360 => self.payload = Some(RpcPayload::ReqWifiStaItwtSetTargetWakeTimeOffset(field.lazy()?)),
            361 => self.payload = Some(RpcPayload::ReqWifiStaEnterpriseEnable(field.lazy()?)),
            362 => self.payload = Some(RpcPayload::ReqWifiStaEnterpriseDisable(field.lazy()?)),
            363 => self.payload = Some(RpcPayload::ReqEapSetIdentity(field.lazy()?)),
            364 => self.payload = Some(RpcPayload::ReqEapClearIdentity(field.lazy()?)),
            365 => self.payload = Some(RpcPayload::ReqEapSetUsername(field.lazy()?)),
            366 => self.payload = Some(RpcPayload::ReqEapClearUsername(field.lazy()?)),
            367 => self.payload = Some(RpcPayload::ReqEapSetPassword(field.lazy()?)),
            368 => self.payload = Some(RpcPayload::ReqEapClearPassword(field.lazy()?)),
            369 => self.payload = Some(RpcPayload::ReqEapSetNewPassword(field.lazy()?)),
            370 => self.payload = Some(RpcPayload::ReqEapClearNewPassword(field.lazy()?)),
            371 => self.payload = Some(RpcPayload::ReqEapSetCaCert(field.lazy()?)),
            372 => self.payload = Some(RpcPayload::ReqEapClearCaCert(field.lazy()?)),
            373 => self.payload = Some(RpcPayload::ReqEapSetCertificateAndKey(field.lazy()?)),
            374 => self.payload = Some(RpcPayload::ReqEapClearCertificateAndKey(field.lazy()?)),
            375 => self.payload = Some(RpcPayload::ReqEapGetDisableTimeCheck(field.lazy()?)),
            376 => self.payload = Some(RpcPayload::ReqEapSetTtlsPhase2Method(field.lazy()?)),
            377 => self.payload = Some(RpcPayload::ReqEapSetSuitebCertification(field.lazy()?)),
            378 => self.payload = Some(RpcPayload::ReqEapSetPacFile(field.lazy()?)),
            379 => self.payload = Some(RpcPayload::ReqEapSetFastParams(field.lazy()?)),
            380 => self.payload = Some(RpcPayload::ReqEapUseDefaultCertBundle(field.lazy()?)),
            381 => self.payload = Some(RpcPayload::ReqWifiSetOkcSupport(field.lazy()?)),
            382 => self.payload = Some(RpcPayload::ReqEapSetDomainName(field.lazy()?)),
            383 => self.payload = Some(RpcPayload::ReqEapSetDisableTimeCheck(field.lazy()?)),
            384 => self.payload = Some(RpcPayload::ReqEapSetEapMethods(field.lazy()?)),
            385 => self.payload = Some(RpcPayload::ReqIfaceMacAddrSetGet(field.lazy()?)),
            386 => self.payload = Some(RpcPayload::ReqIfaceMacAddrLenGet(field.lazy()?)),
            387 => self.payload = Some(RpcPayload::ReqFeatureControl(field.lazy()?)),
            388 => self.payload = Some(RpcPayload::ReqCustomRpc(field.lazy()?)),
            389 => self.payload = Some(RpcPayload::ReqGpioConfig(field.lazy()?)),
            390 => self.payload = Some(RpcPayload::ReqGpioResetPin(field.lazy()?)),
            391 => self.payload = Some(RpcPayload::ReqGpioSetLevel(field.lazy()?)),
            392 => self.payload = Some(RpcPayload::ReqGpioGetLevel(field.lazy()?)),
            393 => self.payload = Some(RpcPayload::ReqGpioSetDirection(field.lazy()?)),
            394 => self.payload = Some(RpcPayload::ReqGpioInputEnable(field.lazy()?)),
            395 => self.payload = Some(RpcPayload::ReqGpioSetPullMode(field.lazy()?)),
            396 => self.payload = Some(RpcPayload::ReqExtCoex(field.lazy()?)),
            513 => self.payload = Some(RpcPayload::RespGetMacAddress(field.lazy()?)),
            514 => self.payload = Some(RpcPayload::RespSetMacAddress(field.lazy()?)),
            515 => self.payload = Some(RpcPayload::RespGetWifiMode(field.lazy()?)),
            516 => self.payload = Some(RpcPayload::RespSetWifiMode(field.lazy()?)),
            517 => self.payload = Some(RpcPayload::RespSuppDppInit(field.lazy()?)),
            518 => self.payload = Some(RpcPayload::RespSuppDppDeinit(field.lazy()?)),
            519 => self.payload = Some(RpcPayload::RespSuppDppBootstrapGen(field.lazy()?)),
            520 => self.payload = Some(RpcPayload::RespSuppDppStartListen(field.lazy()?)),
            521 => self.payload = Some(RpcPayload::RespSuppDppStopListen(field.lazy()?)),
            522 => self.payload = Some(RpcPayload::RespOtaActivate(field.lazy()?)),
            523 => self.payload = Some(RpcPayload::RespAppGetDesc(field.lazy()?)),
            524 => self.payload = Some(RpcPayload::RespMemMonitor(field.lazy()?)),
            525 => self.payload = Some(RpcPayload::RespWifiScanParams(field.lazy()?)),
            526 => self.payload = Some(RpcPayload::RespWifiSetPs(field.lazy()?)),
            527 => self.payload = Some(RpcPayload::RespWifiGetPs(field.lazy()?)),
            528 => self.payload = Some(RpcPayload::RespOtaBegin(field.lazy()?)),
            529 => self.payload = Some(RpcPayload::RespOtaWrite(field.lazy()?)),
            530 => self.payload = Some(RpcPayload::RespOtaEnd(field.lazy()?)),
            531 => self.payload = Some(RpcPayload::RespSetWifiMaxTxPower(field.lazy()?)),
            532 => self.payload = Some(RpcPayload::RespGetWifiMaxTxPower(field.lazy()?)),
            533 => self.payload = Some(RpcPayload::RespConfigHeartbeat(field.lazy()?)),
            534 => self.payload = Some(RpcPayload::RespWifiInit(field.lazy()?)),
            535 => self.payload = Some(RpcPayload::RespWifiDeinit(field.lazy()?)),
            536 => self.payload = Some(RpcPayload::RespWifiStart(field.lazy()?)),
            537 => self.payload = Some(RpcPayload::RespWifiStop(field.lazy()?)),
            538 => self.payload = Some(RpcPayload::RespWifiConnect(field.lazy()?)),
            539 => self.payload = Some(RpcPayload::RespWifiDisconnect(field.lazy()?)),
            540 => self.payload = Some(RpcPayload::RespWifiSetConfig(field.lazy()?)),
            541 => self.payload = Some(RpcPayload::RespWifiGetConfig(field.lazy()?)),
            542 => self.payload = Some(RpcPayload::RespWifiScanStart(field.lazy()?)),
            543 => self.payload = Some(RpcPayload::RespWifiScanStop(field.lazy()?)),
            544 => self.payload = Some(RpcPayload::RespWifiScanGetApNum(field.lazy()?)),
            545 => self.payload = Some(RpcPayload::RespWifiScanGetApRecords(field.lazy()?)),
            546 => self.payload = Some(RpcPayload::RespWifiClearApList(field.lazy()?)),
            547 => self.payload = Some(RpcPayload::RespWifiRestore(field.lazy()?)),
            548 => self.payload = Some(RpcPayload::RespWifiClearFastConnect(field.lazy()?)),
            549 => self.payload = Some(RpcPayload::RespWifiDeauthSta(field.lazy()?)),
            550 => self.payload = Some(RpcPayload::RespWifiStaGetApInfo(field.lazy()?)),
            553 => self.payload = Some(RpcPayload::RespWifiSetProtocol(field.lazy()?)),
            554 => self.payload = Some(RpcPayload::RespWifiGetProtocol(field.lazy()?)),
            555 => self.payload = Some(RpcPayload::RespWifiSetBandwidth(field.lazy()?)),
            556 => self.payload = Some(RpcPayload::RespWifiGetBandwidth(field.lazy()?)),
            557 => self.payload = Some(RpcPayload::RespWifiSetChannel(field.lazy()?)),
            558 => self.payload = Some(RpcPayload::RespWifiGetChannel(field.lazy()?)),
            559 => self.payload = Some(RpcPayload::RespWifiSetCountry(field.lazy()?)),
            560 => self.payload = Some(RpcPayload::RespWifiGetCountry(field.lazy()?)),
            567 => self.payload = Some(RpcPayload::RespWifiApGetStaList(field.lazy()?)),
            568 => self.payload = Some(RpcPayload::RespWifiApGetStaAid(field.lazy()?)),
            569 => self.payload = Some(RpcPayload::RespWifiSetStorage(field.lazy()?)),
            581 => self.payload = Some(RpcPayload::RespWifiSetInactiveTime(field.lazy()?)),
            582 => self.payload = Some(RpcPayload::RespWifiGetInactiveTime(field.lazy()?)),
            590 => self.payload = Some(RpcPayload::RespWifiSetCountryCode(field.lazy()?)),
            591 => self.payload = Some(RpcPayload::RespWifiGetCountryCode(field.lazy()?)),
            594 => self.payload = Some(RpcPayload::RespWifiStaGetAid(field.lazy()?)),
            595 => self.payload = Some(RpcPayload::RespWifiStaGetNegotiatedPhymode(field.lazy()?)),
            597 => self.payload = Some(RpcPayload::RespWifiStaGetRssi(field.lazy()?)),
            598 => self.payload = Some(RpcPayload::RespWifiSetProtocols(field.lazy()?)),
            599 => self.payload = Some(RpcPayload::RespWifiGetProtocols(field.lazy()?)),
            600 => self.payload = Some(RpcPayload::RespWifiSetBandwidths(field.lazy()?)),
            601 => self.payload = Some(RpcPayload::RespWifiGetBandwidths(field.lazy()?)),
            602 => self.payload = Some(RpcPayload::RespWifiSetBand(field.lazy()?)),
            603 => self.payload = Some(RpcPayload::RespWifiGetBand(field.lazy()?)),
            604 => self.payload = Some(RpcPayload::RespWifiSetBandmode(field.lazy()?)),
            605 => self.payload = Some(RpcPayload::RespWifiGetBandmode(field.lazy()?)),
            606 => self.payload = Some(RpcPayload::RespGetCoprocessorFwversion(field.lazy()?)),
            607 => self.payload = Some(RpcPayload::RespWifiScanGetApRecord(field.lazy()?)),
            608 => self.payload = Some(RpcPayload::RespSetDhcpDns(field.lazy()?)),
            609 => self.payload = Some(RpcPayload::RespGetDhcpDns(field.lazy()?)),
            610 => self.payload = Some(RpcPayload::RespWifiStaTwtConfig(field.lazy()?)),
            611 => self.payload = Some(RpcPayload::RespWifiStaItwtSetup(field.lazy()?)),
            612 => self.payload = Some(RpcPayload::RespWifiStaItwtTeardown(field.lazy()?)),
            613 => self.payload = Some(RpcPayload::RespWifiStaItwtSuspend(field.lazy()?)),
            614 => self.payload = Some(RpcPayload::RespWifiStaItwtGetFlowIdStatus(field.lazy()?)),
            615 => self.payload = Some(RpcPayload::RespWifiStaItwtSendProbeReq(field.lazy()?)),
            616 => self.payload = Some(RpcPayload::RespWifiStaItwtSetTargetWakeTimeOffset(field.lazy()?)),
            617 => self.payload = Some(RpcPayload::RespWifiStaEnterpriseEnable(field.lazy()?)),
            618 => self.payload = Some(RpcPayload::RespWifiStaEnterpriseDisable(field.lazy()?)),
            619 => self.payload = Some(RpcPayload::RespEapSetIdentity(field.lazy()?)),
            620 => self.payload = Some(RpcPayload::RespEapClearIdentity(field.lazy()?)),
            621 => self.payload = Some(RpcPayload::RespEapSetUsername(field.lazy()?)),
            622 => self.payload = Some(RpcPayload::RespEapClearUsername(field.lazy()?)),
            623 => self.payload = Some(RpcPayload::RespEapSetPassword(field.lazy()?)),
            624 => self.payload = Some(RpcPayload::RespEapClearPassword(field.lazy()?)),
            625 => self.payload = Some(RpcPayload::RespEapSetNewPassword(field.lazy()?)),
            626 => self.payload = Some(RpcPayload::RespEapClearNewPassword(field.lazy()?)),
            627 => self.payload = Some(RpcPayload::RespEapSetCaCert(field.lazy()?)),
            628 => self.payload = Some(RpcPayload::RespEapClearCaCert(field.lazy()?)),
            629 => self.payload = Some(RpcPayload::RespEapSetCertificateAndKey(field.lazy()?)),
            630 => self.payload = Some(RpcPayload::RespEapClearCertificateAndKey(field.lazy()?)),
            631 => self.payload = Some(RpcPayload::RespEapGetDisableTimeCheck(field.lazy()?)),
            632 => self.payload = Some(RpcPayload::RespEapSetTtlsPhase2Method(field.lazy()?)),
            633 => self.payload = Some(RpcPayload::RespEapSetSuitebCertification(field.lazy()?)),
            634 => self.payload = Some(RpcPayload::RespEapSetPacFile(field.lazy()?)),
            635 => self.payload = Some(RpcPayload::RespEapSetFastParams(field.lazy()?)),
            636 => self.payload = Some(RpcPayload::RespEapUseDefaultCertBundle(field.lazy()?)),
            637 => self.payload = Some(RpcPayload::RespWifiSetOkcSupport(field.lazy()?)),
            638 => self.payload = Some(RpcPayload::RespEapSetDomainName(field.lazy()?)),
            639 => self.payload = Some(RpcPayload::RespEapSetDisableTimeCheck(field.lazy()?)),
            640 => self.payload = Some(RpcPayload::RespEapSetEapMethods(field.lazy()?)),
            641 => self.payload = Some(RpcPayload::RespIfaceMacAddrSetGet(field.lazy()?)),
            642 => self.payload = Some(RpcPayload::RespIfaceMacAddrLenGet(field.lazy()?)),
            643 => self.payload = Some(RpcPayload::RespFeatureControl(field.lazy()?)),
            644 => self.payload = Some(RpcPayload::RespCustomRpc(field.lazy()?)),
            645 => self.payload = Some(RpcPayload::RespGpioConfig(field.lazy()?)),
            646 => self.payload = Some(RpcPayload::RespGpioReset(field.lazy()?)),
            647 => self.payload = Some(RpcPayload::RespGpioSetLevel(field.lazy()?)),
            648 => self.payload = Some(RpcPayload::RespGpioGetLevel(field.lazy()?)),
            649 => self.payload = Some(RpcPayload::RespGpioSetDirection(field.lazy()?)),
            650 => self.payload = Some(RpcPayload::RespGpioInputEnable(field.lazy()?)),
            651 => self.payload = Some(RpcPayload::RespGpioSetPullMode(field.lazy()?)),
            652 => self.payload = Some(RpcPayload::RespExtCoex(field.lazy()?)),
            769 => self.payload = Some(RpcPayload::EventEspInit(field.lazy()?)),
            770 => self.payload = Some(RpcPayload::EventHeartbeat(field.lazy()?)),
            771 => self.payload = Some(RpcPayload::EventApStaConnected(field.lazy()?)),
            772 => self.payload = Some(RpcPayload::EventApStaDisconnected(field.lazy()?)),
            773 => self.payload = Some(RpcPayload::EventWifiEventNoArgs(field.lazy()?)),
            774 => self.payload = Some(RpcPayload::EventStaScanDone(field.lazy()?)),
            775 => self.payload = Some(RpcPayload::EventStaConnected(field.lazy()?)),
            776 => self.payload = Some(RpcPayload::EventStaDisconnected(field.lazy()?)),
            777 => self.payload = Some(RpcPayload::EventDhcpDns(field.lazy()?)),
            778 => self.payload = Some(RpcPayload::EventStaItwtSetup(field.lazy()?)),
            779 => self.payload = Some(RpcPayload::EventStaItwtTeardown(field.lazy()?)),
            780 => self.payload = Some(RpcPayload::EventStaItwtSuspend(field.lazy()?)),
            781 => self.payload = Some(RpcPayload::EventStaItwtProbe(field.lazy()?)),
            782 => self.payload = Some(RpcPayload::EventSuppDppUriReady(field.lazy()?)),
            783 => self.payload = Some(RpcPayload::EventSuppDppCfgRecvd(field.lazy()?)),
            784 => self.payload = Some(RpcPayload::EventSuppDppFail(field.lazy()?)),
            785 => self.payload = Some(RpcPayload::EventWifiDppUriReady(field.lazy()?)),
            786 => self.payload = Some(RpcPayload::EventWifiDppCfgRecvd(field.lazy()?)),
            787 => self.payload = Some(RpcPayload::EventWifiDppFail(field.lazy()?)),
            788 => self.payload = Some(RpcPayload::EventCustomRpc(field.lazy()?)),
            789 => self.payload = Some(RpcPayload::EventMemMonitor(field.lazy()?)),
            _ => {}
        }
        Ok(())
    }
}

