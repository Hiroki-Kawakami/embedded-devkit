/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from the register headers in components/soc/esp32c6/register/soc of ESP-IDF v6.1.
 */

#[rustfmt::skip]
pub mod aes;
#[rustfmt::skip]
pub mod apb_saradc;
#[rustfmt::skip]
pub mod assist_debug;
#[rustfmt::skip]
pub mod clint;
#[rustfmt::skip]
pub mod ds;
#[rustfmt::skip]
pub mod ecc_mult;
#[rustfmt::skip]
pub mod efuse;
#[rustfmt::skip]
pub mod extmem;
#[rustfmt::skip]
pub mod gdma;
#[rustfmt::skip]
pub mod gpio_ext;
#[rustfmt::skip]
pub mod hardware_lock;
#[rustfmt::skip]
pub mod hmac;
#[rustfmt::skip]
pub mod hp_apm;
#[rustfmt::skip]
pub mod hp_system;
#[rustfmt::skip]
pub mod i2s;
#[rustfmt::skip]
pub mod interrupt;
#[rustfmt::skip]
pub mod interrupt_matrix;
#[rustfmt::skip]
pub mod intpri;
#[rustfmt::skip]
pub mod ledc;
#[rustfmt::skip]
pub mod lp_analog_peri;
#[rustfmt::skip]
pub mod lp_aon;
#[rustfmt::skip]
pub mod lp_apm;
#[rustfmt::skip]
pub mod lp_apm0;
#[rustfmt::skip]
pub mod lp_clkrst;
#[rustfmt::skip]
pub mod lp_i2c;
#[rustfmt::skip]
pub mod lp_i2c_ana_mst;
#[rustfmt::skip]
pub mod lp_io;
#[rustfmt::skip]
pub mod lp_tee;
#[rustfmt::skip]
pub mod lp_timer;
#[rustfmt::skip]
pub mod lp_uart;
#[rustfmt::skip]
pub mod lp_wdt;
#[rustfmt::skip]
pub mod lpperi;
#[rustfmt::skip]
pub mod mcpwm;
#[rustfmt::skip]
pub mod mem_monitor;
#[rustfmt::skip]
pub mod otp_debug;
#[rustfmt::skip]
pub mod parl_io;
#[rustfmt::skip]
pub mod pau;
#[rustfmt::skip]
pub mod pcnt;
#[rustfmt::skip]
pub mod pcr;
#[rustfmt::skip]
pub mod plic;
#[rustfmt::skip]
pub mod pmu;
#[rustfmt::skip]
pub mod rmt;
#[rustfmt::skip]
pub mod rsa;
#[rustfmt::skip]
pub mod sdio_hinf;
#[rustfmt::skip]
pub mod sdio_slc;
#[rustfmt::skip]
pub mod sdio_slc_host;
#[rustfmt::skip]
pub mod sha;
#[rustfmt::skip]
pub mod soc_etm;
#[rustfmt::skip]
pub mod spi;
#[rustfmt::skip]
pub mod spi_mem;
#[rustfmt::skip]
pub mod systimer;
#[rustfmt::skip]
pub mod tee;
#[rustfmt::skip]
pub mod timer_group;
#[rustfmt::skip]
pub mod trace;
#[rustfmt::skip]
pub mod twai;
#[rustfmt::skip]
pub mod uhci;

pub const AES: aes::Aes = unsafe { aes::Aes::new(0x6008_8000) };
pub const APB_SARADC: apb_saradc::ApbSaradc = unsafe { apb_saradc::ApbSaradc::new(0x6000_e000) };
pub const ASSIST_DEBUG: assist_debug::AssistDebug = unsafe { assist_debug::AssistDebug::new(0x600c_2000) };
pub const ATOMIC: hardware_lock::HardwareLock = unsafe { hardware_lock::HardwareLock::new(0x6001_1000) };
pub const CLINT_M: clint::Clint = unsafe { clint::Clint::new(0x2000_1800) };
pub const DS: ds::Ds = unsafe { ds::Ds::new(0x6008_c000) };
pub const ECC_MULT: ecc_mult::EccMult = unsafe { ecc_mult::EccMult::new(0x6008_b000) };
pub const EFUSE: efuse::Efuse = unsafe { efuse::Efuse::new(0x600b_0800) };
pub const EXTMEM: extmem::Extmem = unsafe { extmem::Extmem::new(0x600c_8000) };
pub const GDMA: gdma::Gdma = unsafe { gdma::Gdma::new(0x6008_0000) };
pub const GPIO_EXT: gpio_ext::GpioExt = unsafe { gpio_ext::GpioExt::new(0x6009_1f00) };
pub const HINF: sdio_hinf::SdioHinf = unsafe { sdio_hinf::SdioHinf::new(0x6001_6000) };
pub const HMAC: hmac::Hmac = unsafe { hmac::Hmac::new(0x6008_d000) };
pub const HP_APM: hp_apm::HpApm = unsafe { hp_apm::HpApm::new(0x6009_9000) };
pub const HP_SYSTEM: hp_system::HpSystem = unsafe { hp_system::HpSystem::new(0x6009_5000) };
pub const I2S0: i2s::I2s = unsafe { i2s::I2s::new(0x6000_c000) };
pub const INTMTX: interrupt_matrix::InterruptMatrix = unsafe { interrupt_matrix::InterruptMatrix::new(0x6001_0000) };
pub const INTPRI: intpri::Intpri = unsafe { intpri::Intpri::new(0x600c_5000) };
pub const LEDC: ledc::Ledc = unsafe { ledc::Ledc::new(0x6000_7000) };
pub const LPPERI: lpperi::Lpperi = unsafe { lpperi::Lpperi::new(0x600b_2800) };
pub const LP_ANALOG_PERI: lp_analog_peri::LpAnalogPeri = unsafe { lp_analog_peri::LpAnalogPeri::new(0x600b_2c00) };
pub const LP_AON: lp_aon::LpAon = unsafe { lp_aon::LpAon::new(0x600b_1000) };
pub const LP_APM0: lp_apm0::LpApm0 = unsafe { lp_apm0::LpApm0::new(0x6009_9800) };
pub const LP_APM: lp_apm::LpApm = unsafe { lp_apm::LpApm::new(0x600b_3800) };
pub const LP_CLKRST: lp_clkrst::LpClkrst = unsafe { lp_clkrst::LpClkrst::new(0x600b_0400) };
pub const LP_I2C: lp_i2c::LpI2c = unsafe { lp_i2c::LpI2c::new(0x600b_1800) };
pub const LP_I2C_ANA_MST: lp_i2c_ana_mst::LpI2cAnaMst = unsafe { lp_i2c_ana_mst::LpI2cAnaMst::new(0x600b_2400) };
pub const LP_IO: lp_io::LpIo = unsafe { lp_io::LpIo::new(0x600b_2000) };
pub const LP_TEE: lp_tee::LpTee = unsafe { lp_tee::LpTee::new(0x600b_3400) };
pub const LP_TIMER: lp_timer::LpTimer = unsafe { lp_timer::LpTimer::new(0x600b_0c00) };
pub const LP_UART: lp_uart::LpUart = unsafe { lp_uart::LpUart::new(0x600b_1400) };
pub const LP_WDT: lp_wdt::LpWdt = unsafe { lp_wdt::LpWdt::new(0x600b_1c00) };
pub const MCPWM0: mcpwm::Mcpwm = unsafe { mcpwm::Mcpwm::new(0x6001_4000) };
pub const MEM_MONITOR: mem_monitor::MemMonitor = unsafe { mem_monitor::MemMonitor::new(0x6009_2000) };
pub const OTP_DEBUG: otp_debug::OtpDebug = unsafe { otp_debug::OtpDebug::new(0x600b_3c00) };
pub const PARL_IO: parl_io::ParlIo = unsafe { parl_io::ParlIo::new(0x6001_5000) };
pub const PAU: pau::Pau = unsafe { pau::Pau::new(0x6009_3000) };
pub const PCNT: pcnt::Pcnt = unsafe { pcnt::Pcnt::new(0x6001_2000) };
pub const PCR: pcr::Pcr = unsafe { pcr::Pcr::new(0x6009_6000) };
pub const PLIC_MX: plic::Plic = unsafe { plic::Plic::new(0x2000_1000) };
pub const PMU: pmu::Pmu = unsafe { pmu::Pmu::new(0x600b_0000) };
pub const RMT: rmt::Rmt = unsafe { rmt::Rmt::new(0x6000_6000) };
pub const RSA: rsa::Rsa = unsafe { rsa::Rsa::new(0x6008_a000) };
pub const SHA: sha::Sha = unsafe { sha::Sha::new(0x6008_9000) };
pub const SLC: sdio_slc::SdioSlc = unsafe { sdio_slc::SdioSlc::new(0x6001_7000) };
pub const SLCHOST: sdio_slc_host::SdioSlcHost = unsafe { sdio_slc_host::SdioSlcHost::new(0x6001_8000) };
pub const SOC_ETM: soc_etm::SocEtm = unsafe { soc_etm::SocEtm::new(0x6001_3000) };
pub const SPI0: spi_mem::SpiMem = unsafe { spi_mem::SpiMem::new(0x6000_2000) };
pub const SPI1: spi_mem::SpiMem = unsafe { spi_mem::SpiMem::new(0x6000_3000) };
pub const SPI2: spi::Spi = unsafe { spi::Spi::new(0x6008_1000) };
pub const SYSTIMER: systimer::Systimer = unsafe { systimer::Systimer::new(0x6000_a000) };
pub const TEE: tee::Tee = unsafe { tee::Tee::new(0x6009_8000) };
pub const TIMG0: timer_group::TimerGroup = unsafe { timer_group::TimerGroup::new(0x6000_8000) };
pub const TIMG1: timer_group::TimerGroup = unsafe { timer_group::TimerGroup::new(0x6000_9000) };
pub const TRACE: trace::Trace = unsafe { trace::Trace::new(0x600c_0000) };
pub const TWAI0: twai::Twai = unsafe { twai::Twai::new(0x6000_b000) };
pub const TWAI1: twai::Twai = unsafe { twai::Twai::new(0x6000_d000) };
pub const UHCI0: uhci::Uhci = unsafe { uhci::Uhci::new(0x6000_5000) };
