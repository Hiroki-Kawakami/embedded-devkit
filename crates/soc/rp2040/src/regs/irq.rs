/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The interrupts, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Irq {
    Timer0 = 0,
    Timer1 = 1,
    Timer2 = 2,
    Timer3 = 3,
    PwmWrap = 4,
    Usbctrl = 5,
    Xip = 6,
    Pio00 = 7,
    Pio01 = 8,
    Pio10 = 9,
    Pio11 = 10,
    Dma0 = 11,
    Dma1 = 12,
    IoBank0 = 13,
    IoQspi = 14,
    SioProc0 = 15,
    SioProc1 = 16,
    Clocks = 17,
    Spi0 = 18,
    Spi1 = 19,
    Uart0 = 20,
    Uart1 = 21,
    AdcFifo = 22,
    I2c0 = 23,
    I2c1 = 24,
    Rtc = 25,
    Spare0 = 26,
    Spare1 = 27,
    Spare2 = 28,
    Spare3 = 29,
    Spare4 = 30,
    Spare5 = 31,
}
