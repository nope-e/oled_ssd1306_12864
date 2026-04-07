#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_rp::config::Config;
use embassy_rp::{i2c};


use embassy_time::{Timer};
use embedded_graphics::image::{Image};
use embedded_graphics::mono_font::ascii::FONT_10X20;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::{BinaryColor};
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Line, PrimitiveStyleBuilder};
use embedded_graphics::text::Text;
use embedded_vintage_fonts::{FONT_12X16, FONT_24X32};
use heapless::String;
use core::fmt::Write;
use embassy_rp::peripherals::TRNG;
use embedded_graphics::text::renderer::CharacterStyle;
use {defmt_rtt as _, panic_probe as _};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};


#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Config::default());
    info!("Hello World!");
    info!("clk_sys_freq: {}",embassy_rp::clocks::clk_sys_freq());
    info!("pll_sys_freq: {}",embassy_rp::clocks::pll_sys_freq());

//     bind_interrupts!(struct Irqs {
//     TRNG_IRQ => embassy_rp::trng::InterruptHandler<TRNG>;
// });
//     let mut trng=embassy_rp::trng::Trng::new(p.TRNG, Irqs, embassy_rp::trng::Config::default());
//     let mut randomness = [0u8; 58];

    // TODO! works well!
    let sda=p.PIN_0;
    let scl=p.PIN_1;

    // TODO! not work
    let sda=p.PIN_4;
    let scl=p.PIN_5;

    info!("set up i2c ");
    let mut i2c_config=i2c::Config::default();
    i2c_config.frequency=400_000;
    let i2c = i2c::I2c::new_blocking(p.I2C0, scl, sda, i2c_config);
    info!("set up i2c done");
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().unwrap();
    debug!("initialized display");

    display.clear(BinaryColor::Off).unwrap();
    display.flush().unwrap();
    debug!("screen cleared");
    // draw_lines(&mut display);

    let mut style = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
    style.set_background_color(Some(BinaryColor::Off));

    Line::new(Point::new(0, 0), Point::new(128, 64))
        .into_styled(PrimitiveStyleBuilder::new().stroke_color(BinaryColor::On).stroke_width(2).build())
        .draw(&mut display)
        .unwrap();
    Line::new(Point::new(128, 0), Point::new(0, 64))
        .into_styled(PrimitiveStyleBuilder::new().stroke_color(BinaryColor::On).stroke_width(2).build())
        .draw(&mut display)
        .unwrap();
    display.flush().unwrap();
    debug!("line drawed");



    let mut i:u32=0;
    let mut text: String<20> = String::new(); // 容量为20个字符
    loop {

        // trng.fill_bytes(&mut randomness).await;
        // info!("Random u32 {}", trng.blocking_next_u32());

        if i>99 {i=0};
        {
            let err=core::write!(text, "{:02}", i).unwrap();
            Text::new(
                text.as_str(),
                Point::new(15, 15),
                style,
            ).draw(&mut display)
                .unwrap();
        }
        display.flush().unwrap();
        text.clear();
        info!("i:{}",i);


        i+=1;
        Timer::after_millis(100).await;

    }
}


