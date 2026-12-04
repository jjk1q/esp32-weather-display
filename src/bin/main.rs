#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use embedded_hal_bus::spi::ExclusiveDevice;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Pin};
use esp_hal::main;
use esp_hal::time::Rate;
use esp_hal::{
    gpio::{Level, Output, OutputConfig},
    spi::{
        Mode,
        master::{Config, Spi},
    },
};
use weather::display::Display;

use esp_println::logger::init_logger_from_env;
use log::{error, info, trace};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

const BLINK_INTERVAL_MS: u32 = 500;

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32c6

    init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let sclk = peripherals.GPIO19;
    let mosi = peripherals.GPIO18;

    let spi = Spi::new(
        peripherals.SPI2,
        Config::default()
            .with_frequency(Rate::from_mhz(4))
            .with_mode(Mode::_0),
    )
    .expect("SPI config invalid")
    .with_sck(sclk)
    .with_mosi(mosi);

    let cs = Output::new(peripherals.GPIO21, Level::High, OutputConfig::default());
    let dc = Output::new(peripherals.GPIO22, Level::Low, OutputConfig::default());
    let rst = Output::new(peripherals.GPIO23, Level::High, OutputConfig::default());

    let busy = Input::new(peripherals.GPIO16, InputConfig::default());

    let display_spi =
        ExclusiveDevice::new(spi, cs, Delay::new()).expect("failed to create display SPI device");

    let led_number = peripherals.GPIO15.number();
    let mut led = Output::new(peripherals.GPIO15, Level::Low, OutputConfig::default());

    let delay = Delay::new();

    let mut display = Display::new(dc, rst, busy, delay, display_spi);

    if let Err(e) = display.init(){
        error!("display.init failed: {:?}", e);
    }

    if let Err(e) = display.fill(0x00){
        error!("display.fill failed: {:?}", e);
    }

    info!("display filled");

    

    info!("Interval {BLINK_INTERVAL_MS} ms, PIN: {led_number}");
    loop {
        led.toggle();

        let level = match led.output_level() {
            Level::High => "off",
            Level::Low => "on",
        };
        trace!("Level: {level}");
        delay.delay_millis(BLINK_INTERVAL_MS);
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.2.2/examples
}
