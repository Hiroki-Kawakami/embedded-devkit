/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from the register headers in components/soc/esp32p4/register/hw_ver1/soc of ESP-IDF v6.1.
 */

#[rustfmt::skip]
pub mod adc;
#[rustfmt::skip]
pub mod aes;
#[rustfmt::skip]
pub mod ahb_dma;
#[rustfmt::skip]
pub mod assist_debug;
#[rustfmt::skip]
pub mod axi_dma;
#[rustfmt::skip]
pub mod bitscrambler;
#[rustfmt::skip]
pub mod cache;
#[rustfmt::skip]
pub mod dma2d;
#[rustfmt::skip]
pub mod dma_pms;
#[rustfmt::skip]
pub mod ds;
#[rustfmt::skip]
pub mod dw_gdma;
#[rustfmt::skip]
pub mod ecc_mult;
#[rustfmt::skip]
pub mod ecdsa;
#[rustfmt::skip]
pub mod efuse;
#[rustfmt::skip]
pub mod emac;
#[rustfmt::skip]
pub mod gpio_ext;
#[rustfmt::skip]
pub mod hmac;
#[rustfmt::skip]
pub mod hp2lp_peri_pms;
#[rustfmt::skip]
pub mod hp_peri_pms;
#[rustfmt::skip]
pub mod hp_sys_clkrst;
#[rustfmt::skip]
pub mod hp_system;
#[rustfmt::skip]
pub mod huk;
#[rustfmt::skip]
pub mod i2s;
#[rustfmt::skip]
pub mod i3c_mst;
#[rustfmt::skip]
pub mod i3c_mst_mem;
#[rustfmt::skip]
pub mod i3c_slv;
#[rustfmt::skip]
pub mod icm_sys;
#[rustfmt::skip]
pub mod icm_sys_qos;
#[rustfmt::skip]
pub mod interrupt;
#[rustfmt::skip]
pub mod interrupt_core0;
#[rustfmt::skip]
pub mod interrupt_core1;
#[rustfmt::skip]
pub mod iomux_mspi_pin;
#[rustfmt::skip]
pub mod isp;
#[rustfmt::skip]
pub mod jpeg;
#[rustfmt::skip]
pub mod keymng;
#[rustfmt::skip]
pub mod l2mem_monitor;
#[rustfmt::skip]
pub mod lcd_cam;
#[rustfmt::skip]
pub mod ledc;
#[rustfmt::skip]
pub mod lp2hp_peri_pms;
#[rustfmt::skip]
pub mod lp_adc;
#[rustfmt::skip]
pub mod lp_analog_peri;
#[rustfmt::skip]
pub mod lp_clkrst;
#[rustfmt::skip]
pub mod lp_gpio;
#[rustfmt::skip]
pub mod lp_i2c;
#[rustfmt::skip]
pub mod lp_i2c_ana_mst;
#[rustfmt::skip]
pub mod lp_i2s;
#[rustfmt::skip]
pub mod lp_intr;
#[rustfmt::skip]
pub mod lp_iomux;
#[rustfmt::skip]
pub mod lp_mailbox;
#[rustfmt::skip]
pub mod lp_peri_pms;
#[rustfmt::skip]
pub mod lp_spi;
#[rustfmt::skip]
pub mod lp_system;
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
pub mod mipi_csi_bridge;
#[rustfmt::skip]
pub mod mipi_csi_host;
#[rustfmt::skip]
pub mod mipi_dsi_bridge;
#[rustfmt::skip]
pub mod mipi_dsi_host;
#[rustfmt::skip]
pub mod parl_io;
#[rustfmt::skip]
pub mod pau;
#[rustfmt::skip]
pub mod pcnt;
#[rustfmt::skip]
pub mod pmu;
#[rustfmt::skip]
pub mod ppa;
#[rustfmt::skip]
pub mod pvt;
#[rustfmt::skip]
pub mod rmt;
#[rustfmt::skip]
pub mod rsa;
#[rustfmt::skip]
pub mod sdmmc;
#[rustfmt::skip]
pub mod sha;
#[rustfmt::skip]
pub mod soc_etm;
#[rustfmt::skip]
pub mod spi;
#[rustfmt::skip]
pub mod spi1_mem_c;
#[rustfmt::skip]
pub mod spi1_mem_s;
#[rustfmt::skip]
pub mod spi_mem_c;
#[rustfmt::skip]
pub mod spi_mem_s;
#[rustfmt::skip]
pub mod timer_group;
#[rustfmt::skip]
pub mod touch;
#[rustfmt::skip]
pub mod trace;
#[rustfmt::skip]
pub mod tsens;
#[rustfmt::skip]
pub mod twai;
#[rustfmt::skip]
pub mod uhci;
#[rustfmt::skip]
pub mod usb_wrap;

pub const ADC: adc::Adc = unsafe { adc::Adc::new(0x500d_e000) };
pub const AES: aes::Aes = unsafe { aes::Aes::new(0x5009_0000) };
pub const AHB_DMA: ahb_dma::AhbDma = unsafe { ahb_dma::AhbDma::new(0x5008_5000) };
pub const ASSIST_DEBUG: assist_debug::AssistDebug = unsafe { assist_debug::AssistDebug::new(0x3ff0_6000) };
pub const AXI_DMA: axi_dma::AxiDma = unsafe { axi_dma::AxiDma::new(0x5008_a000) };
pub const AXI_ICM: icm_sys::IcmSys = unsafe { icm_sys::IcmSys::new(0x500a_4000) };
pub const AXI_ICM_QOS: icm_sys_qos::IcmSysQos = unsafe { icm_sys_qos::IcmSysQos::new(0x500a_4400) };
pub const BITSCRAMBLER: bitscrambler::Bitscrambler = unsafe { bitscrambler::Bitscrambler::new(0x500a_3000) };
pub const CACHE: cache::Cache = unsafe { cache::Cache::new(0x3ff1_0000) };
pub const DMA2D: dma2d::Dma2d = unsafe { dma2d::Dma2d::new(0x5008_8000) };
pub const DMA_PMS: dma_pms::DmaPms = unsafe { dma_pms::DmaPms::new(0x500a_6000) };
pub const DS: ds::Ds = unsafe { ds::Ds::new(0x5009_4000) };
pub const DW_GDMA: dw_gdma::DwGdma = unsafe { dw_gdma::DwGdma::new(0x5008_1000) };
pub const ECC_MULT: ecc_mult::EccMult = unsafe { ecc_mult::EccMult::new(0x5009_3000) };
pub const ECDSA: ecdsa::Ecdsa = unsafe { ecdsa::Ecdsa::new(0x5009_6000) };
pub const EFUSE: efuse::Efuse = unsafe { efuse::Efuse::new(0x5012_d000) };
pub const EMAC: emac::Emac = unsafe { emac::Emac::new(0x5009_8000) };
pub const FLASH_SPI0: spi_mem_c::SpiMemC = unsafe { spi_mem_c::SpiMemC::new(0x5008_c000) };
pub const FLASH_SPI1: spi1_mem_c::Spi1MemC = unsafe { spi1_mem_c::Spi1MemC::new(0x5008_d000) };
pub const GPIO_EXT: gpio_ext::GpioExt = unsafe { gpio_ext::GpioExt::new(0x500e_0f00) };
pub const GPSPI2: spi::Spi = unsafe { spi::Spi::new(0x500d_0000) };
pub const GPSPI3: spi::Spi = unsafe { spi::Spi::new(0x500d_1000) };
pub const HMAC: hmac::Hmac = unsafe { hmac::Hmac::new(0x5009_5000) };
pub const HP2LP_PERI_PMS: hp2lp_peri_pms::Hp2lpPeriPms = unsafe { hp2lp_peri_pms::Hp2lpPeriPms::new(0x5012_e800) };
pub const HP_PERI_PMS: hp_peri_pms::HpPeriPms = unsafe { hp_peri_pms::HpPeriPms::new(0x500a_5000) };
pub const HP_SYSTEM: hp_system::HpSystem = unsafe { hp_system::HpSystem::new(0x500e_5000) };
pub const HP_SYS_CLKRST: hp_sys_clkrst::HpSysClkrst = unsafe { hp_sys_clkrst::HpSysClkrst::new(0x500e_6000) };
pub const HUK: huk::Huk = unsafe { huk::Huk::new(0x5011_4000) };
pub const I2S0: i2s::I2s = unsafe { i2s::I2s::new(0x500c_6000) };
pub const I2S1: i2s::I2s = unsafe { i2s::I2s::new(0x500c_7000) };
pub const I2S2: i2s::I2s = unsafe { i2s::I2s::new(0x500c_8000) };
pub const I3C_MST: i3c_mst::I3cMst = unsafe { i3c_mst::I3cMst::new(0x500d_a000) };
pub const I3C_MST_MEM: i3c_mst_mem::I3cMstMem = unsafe { i3c_mst_mem::I3cMstMem::new(0x500d_a000) };
pub const I3C_SLV: i3c_slv::I3cSlv = unsafe { i3c_slv::I3cSlv::new(0x500d_b000) };
pub const INTERRUPT_CORE0: interrupt_core0::InterruptCore0 = unsafe { interrupt_core0::InterruptCore0::new(0x500d_6000) };
pub const INTERRUPT_CORE1: interrupt_core1::InterruptCore1 = unsafe { interrupt_core1::InterruptCore1::new(0x500d_6800) };
pub const ISP: isp::Isp = unsafe { isp::Isp::new(0x500a_1000) };
pub const JPEG: jpeg::Jpeg = unsafe { jpeg::Jpeg::new(0x5008_6000) };
pub const KEYMNG: keymng::Keymng = unsafe { keymng::Keymng::new(0x5008_9000) };
pub const LCD_CAM: lcd_cam::LcdCam = unsafe { lcd_cam::LcdCam::new(0x500d_c000) };
pub const LEDC: ledc::Ledc = unsafe { ledc::Ledc::new(0x500d_3000) };
pub const LEDC_GAMMA_RAM: ledc::Ledc = unsafe { ledc::Ledc::new(0x500d_3400) };
pub const LP2HP_PERI_PMS: lp2hp_peri_pms::Lp2hpPeriPms = unsafe { lp2hp_peri_pms::Lp2hpPeriPms::new(0x500a_5800) };
pub const LPPERI: lpperi::Lpperi = unsafe { lpperi::Lpperi::new(0x5012_0000) };
pub const LP_ADC: lp_adc::LpAdc = unsafe { lp_adc::LpAdc::new(0x5012_7000) };
pub const LP_ANA_PERI: lp_analog_peri::LpAnalogPeri = unsafe { lp_analog_peri::LpAnalogPeri::new(0x5011_3000) };
pub const LP_AON_CLKRST: lp_clkrst::LpClkrst = unsafe { lp_clkrst::LpClkrst::new(0x5011_1000) };
pub const LP_GPIO: lp_gpio::LpGpio = unsafe { lp_gpio::LpGpio::new(0x5012_a000) };
pub const LP_I2C: lp_i2c::LpI2c = unsafe { lp_i2c::LpI2c::new(0x5012_2000) };
pub const LP_I2C_ANA_MST: lp_i2c_ana_mst::LpI2cAnaMst = unsafe { lp_i2c_ana_mst::LpI2cAnaMst::new(0x5012_4000) };
pub const LP_I2S: lp_i2s::LpI2s = unsafe { lp_i2s::LpI2s::new(0x5012_5000) };
pub const LP_INTR: lp_intr::LpIntr = unsafe { lp_intr::LpIntr::new(0x5012_c000) };
pub const LP_IOMUX: lp_iomux::LpIomux = unsafe { lp_iomux::LpIomux::new(0x5012_b000) };
pub const LP_MAILBOX: lp_mailbox::LpMailbox = unsafe { lp_mailbox::LpMailbox::new(0x5011_8000) };
pub const LP_PERI_PMS: lp_peri_pms::LpPeriPms = unsafe { lp_peri_pms::LpPeriPms::new(0x5012_e000) };
pub const LP_SPI: lp_spi::LpSpi = unsafe { lp_spi::LpSpi::new(0x5012_3000) };
pub const LP_SYS: lp_system::LpSystem = unsafe { lp_system::LpSystem::new(0x5011_0000) };
pub const LP_TIMER: lp_timer::LpTimer = unsafe { lp_timer::LpTimer::new(0x5011_2000) };
pub const LP_TOUCH: touch::Touch = unsafe { touch::Touch::new(0x5012_8000) };
pub const LP_TSENS: tsens::Tsens = unsafe { tsens::Tsens::new(0x5012_f000) };
pub const LP_UART: lp_uart::LpUart = unsafe { lp_uart::LpUart::new(0x5012_1000) };
pub const LP_WDT: lp_wdt::LpWdt = unsafe { lp_wdt::LpWdt::new(0x5011_6000) };
pub const MCPWM0: mcpwm::Mcpwm = unsafe { mcpwm::Mcpwm::new(0x500c_0000) };
pub const MCPWM1: mcpwm::Mcpwm = unsafe { mcpwm::Mcpwm::new(0x500c_1000) };
pub const MEM_MONITOR: l2mem_monitor::L2memMonitor = unsafe { l2mem_monitor::L2memMonitor::new(0x3ff0_e000) };
pub const MIPI_CSI_BRIDGE: mipi_csi_bridge::MipiCsiBridge = unsafe { mipi_csi_bridge::MipiCsiBridge::new(0x5009_f800) };
pub const MIPI_CSI_HOST: mipi_csi_host::MipiCsiHost = unsafe { mipi_csi_host::MipiCsiHost::new(0x5009_f000) };
pub const MIPI_DSI_BRIDGE: mipi_dsi_bridge::MipiDsiBridge = unsafe { mipi_dsi_bridge::MipiDsiBridge::new(0x500a_0800) };
pub const MIPI_DSI_HOST: mipi_dsi_host::MipiDsiHost = unsafe { mipi_dsi_host::MipiDsiHost::new(0x500a_0000) };
pub const MSPI_IOMUX: iomux_mspi_pin::IomuxMspiPin = unsafe { iomux_mspi_pin::IomuxMspiPin::new(0x500e_1200) };
pub const PARL_IO: parl_io::ParlIo = unsafe { parl_io::ParlIo::new(0x500c_f000) };
pub const PAU: pau::Pau = unsafe { pau::Pau::new(0x5008_2000) };
pub const PCNT: pcnt::Pcnt = unsafe { pcnt::Pcnt::new(0x500c_9000) };
pub const PMU: pmu::Pmu = unsafe { pmu::Pmu::new(0x5011_5000) };
pub const PPA: ppa::Ppa = unsafe { ppa::Ppa::new(0x5008_7000) };
pub const PVT: pvt::Pvt = unsafe { pvt::Pvt::new(0x5009_e000) };
pub const RMT: rmt::Rmt = unsafe { rmt::Rmt::new(0x500a_2000) };
pub const RSA: rsa::Rsa = unsafe { rsa::Rsa::new(0x5009_2000) };
pub const SDMMC: sdmmc::Sdmmc = unsafe { sdmmc::Sdmmc::new(0x5008_3000) };
pub const SHA: sha::Sha = unsafe { sha::Sha::new(0x5009_1000) };
pub const SOC_ETM: soc_etm::SocEtm = unsafe { soc_etm::SocEtm::new(0x500d_5000) };
pub const SPIMEM2: spi_mem_s::SpiMemS = unsafe { spi_mem_s::SpiMemS::new(0x5008_e000) };
pub const SPIMEM3: spi1_mem_s::Spi1MemS = unsafe { spi1_mem_s::Spi1MemS::new(0x5008_f000) };
pub const TIMERG0: timer_group::TimerGroup = unsafe { timer_group::TimerGroup::new(0x500c_2000) };
pub const TIMERG1: timer_group::TimerGroup = unsafe { timer_group::TimerGroup::new(0x500c_3000) };
pub const TRACE0: trace::Trace = unsafe { trace::Trace::new(0x3ff0_4000) };
pub const TRACE1: trace::Trace = unsafe { trace::Trace::new(0x3ff0_5000) };
pub const TWAI0: twai::Twai = unsafe { twai::Twai::new(0x500d_7000) };
pub const TWAI1: twai::Twai = unsafe { twai::Twai::new(0x500d_8000) };
pub const TWAI2: twai::Twai = unsafe { twai::Twai::new(0x500d_9000) };
pub const UHCI0: uhci::Uhci = unsafe { uhci::Uhci::new(0x500d_f000) };
pub const USB_WRAP: usb_wrap::UsbWrap = unsafe { usb_wrap::UsbWrap::new(0x5008_0000) };
