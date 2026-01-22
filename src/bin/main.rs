#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

/*
 *                  Display Specifications
 * DISPLAY SIZE 	   1.47inch    Resolution 	    172 × 320 pixels
 * Display Driver 	   JD9853 	   Touch Driver 	AXS5106L
 * Display Interface   4-wire SPI  Touch Interface 	I2C
 * DISPLAY PANEL 	   IPS 	       Touch Type 	    Capacitive
*/

use carbon::driver::JD9853Driver;
use carbon::jd9855::Cmd;
use embedded_hal_bus::spi::ExclusiveDevice;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::main;
use esp_hal::spi::Mode as SpiMode;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::{Duration, Instant, Rate};
use esp_hal::uart::{Config as UARTConfig, Uart};
use log::info;

esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    // Init UART
    let mut _uart0 = Uart::new(_peripherals.UART0, UARTConfig::default())
        .unwrap()
        .with_rx(_peripherals.GPIO17)
        .with_tx(_peripherals.GPIO16);

    // Init SPI
    let mut _spi_bus = Spi::new(
        _peripherals.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_mhz(80))
            .with_mode(SpiMode::_0),
    )
    .unwrap()
    //CLK
    .with_sck(_peripherals.GPIO1)
    //DIN
    .with_mosi(_peripherals.GPIO2);

    let _lcd_dc = Output::new(_peripherals.GPIO15, Level::Low, OutputConfig::default());
    let lcd_cs = Output::new(_peripherals.GPIO14, Level::High, OutputConfig::default());

    let mut delay = Delay::new();
    let _spi_device = ExclusiveDevice::new(_spi_bus, lcd_cs, &mut delay).unwrap();

    let mut lcd = JD9853Driver::new(_spi_device);
    lcd.init();
    info!("{:?}", lcd.read().unwrap());

    // info!("0x{:x?}", Cmd::DISPON.bits());
    info!("ESP32-c6 touch LCD 1.47 start.");
    loop {
        info!("Hello world!");
        _uart0.write(b"Hello, world!\r\n").expect("kk");
        _uart0.flush().expect("ll");
        _lcd_dc.set_low();
        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(1_000) {}
    }
}
