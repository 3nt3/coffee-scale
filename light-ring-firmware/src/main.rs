#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

use ch32_hal::delay::Delay;
use ch32_hal::gpio::{Level, Output, Speed};
use ch32_hal::{embassy, pac};
use ch32_hal::pac::gpio::vals::{Cnf, Mode};
use embassy_executor::Spawner;
use {ch32_hal as hal, panic_halt as _};

const SLAVE_ADDR: u8 = 0x42;

fn i2c1_slave_init() {
    let rcc = pac::RCC;
    let gpioc = pac::GPIOC;
    let i2c = pac::I2C1;

    // Enable GPIOC and I2C1 clocks
    rcc.apb2pcenr().modify(|w| w.set_iopcen(true));
    rcc.apb1pcenr().modify(|w| w.set_i2c1en(true));

    // PC1=SDA, PC2=SCL: AF open-drain, 50MHz (CNF=11, MODE=11)
    gpioc.cfglr().modify(|w| {
        w.set_cnf(1, Cnf::AF_OPEN_DRAIN_OUT);
        w.set_mode(1, Mode::OUTPUT_50MHZ);
        w.set_cnf(2, Cnf::AF_OPEN_DRAIN_OUT);
        w.set_mode(2, Mode::OUTPUT_50MHZ);
    });

    // Reset and configure I2C1
    i2c.ctlr1().modify(|w| w.set_swrst(true));
    i2c.ctlr1().modify(|w| w.set_swrst(false));

    // CTLR2: peripheral clock frequency in MHz (48MHz -> 48)
    i2c.ctlr2().modify(|w| w.set_freq(48));

    // Standard mode 100kHz: CKCFGR = Fpclk / (2 * Fscl) = 48MHz / 200kHz = 240
    i2c.ckcfgr().write(|w| w.set_ccr(240));

    // Own address: 7-bit, shifted left by 1 as required by OADDR1
    i2c.oaddr1().write(|w| {
        w.set_add7_1(SLAVE_ADDR);
        w.set_add0(false);
    });

    // Enable ACK and peripheral
    i2c.ctlr1().modify(|w| {
        w.set_ack(true);
        w.set_pe(true);
    });
}

/// Wait for address match, then read bytes until STOP.
/// Returns the number of bytes read into buf.
fn i2c1_slave_receive(buf: &mut [u8]) -> usize {
    let i2c = pac::I2C1;
    let mut count = 0;

    // Wait for ADDR flag (address matched)
    // STAR1.ADDR=1, cleared by reading STAR1 then STAR2
    loop {
        let star1 = i2c.star1().read();
        if star1.addr() {
            // Clear ADDR by reading STAR2
            let _ = i2c.star2().read();
            break;
        }
    }

    // Read bytes until STOPF
    loop {
        let star1 = i2c.star1().read();

        if star1.stopf() {
            // Clear STOPF by reading CTLR1 then writing PE=1
            let _ = i2c.ctlr1().read();
            i2c.ctlr1().modify(|w| w.set_pe(true));
            break;
        }

        if star1.rx_ne() {
            if count < buf.len() {
                buf[count] = i2c.datar().read().datar() as u8;
                count += 1;
            } else {
                // Overflow: drain the byte
                let _ = i2c.datar().read();
            }
        }
    }

    count
}

macro_rules! outputs {
    ($p:ident, $($pin:ident),+ $(,)?) => {
        [$(Output::new($p.$pin, Level::High, Speed::High)),+]
    };
}

#[embassy_executor::main(entry = "qingke_rt::entry")]
async fn main(_spawner: Spawner) -> ! {
    let mut config = hal::Config::default();
    config.rcc = hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSE;
    let p = hal::init(config);

    let mut leds = outputs!(p, PD5, PD6, PA1, PC0, PC3, PC4, PC5, PC6, PC7, PD1, PD2, PD3);

    i2c1_slave_init();

    let mut buf = [0u8; 4];

    let mut delay = Delay;

    loop {
        let n = i2c1_slave_receive(&mut buf);
        if n> 1{
            for i in 0..8 {
                leds[i].set_level(if buf[0] & (1 << i) != 0 { Level::Low } else { Level::High });
            }
            for i in 8..leds.len() {
                leds[i].set_level(if buf[1] & (1 << (i-8)) != 0 { Level::Low } else { Level::High });
            }
        }
    }
}
