#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers fo  r the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::main;
use esp_hal::{
    gpio::{ Level, Output, OutputConfig},
};
use esp_hal::gpio::Pin;

use esp_println::logger::{init_logger_from_env};
use log::{info, trace};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
const BLINK_INTERVAL_MS: u32 = 500;
#[main]
fn main() -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32c6

    init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    
    let led_number = peripherals.GPIO15.number();
    let mut led = Output::new(peripherals.GPIO15, Level::Low, OutputConfig::default());

    let delay = Delay::new();
    info!("Interval {BLINK_INTERVAL_MS} ms, PIN: {led_number}");
    loop {
        led.toggle();
        
        let level =match led.output_level(){
            Level::High => "off",
            Level::Low => "on"
        };
        trace!("Level: {level}");
        delay.delay_millis(BLINK_INTERVAL_MS);
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.2.2/examples
}
