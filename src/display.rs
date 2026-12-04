use core::convert::Infallible;

use embedded_hal_bus::spi::{DeviceError, ExclusiveDevice};
use embedded_hal::spi::SpiDevice;

use esp_hal::{
    Blocking,
    delay::Delay,
    gpio::{Input, Output},
    spi::master::Spi,
};


#[derive(Debug)]
pub enum DisplayError{
    Spi(SpiError),
    BusyTimeout
}

type DisplaySpi = ExclusiveDevice<Spi<'static, Blocking>, Output<'static>, Delay>;
type SpiError = DeviceError<esp_hal::spi::Error, Infallible>;

const RESET_SETTLE_MS: u32 = 100;
const RESET_PULSE_MS: u32 = 2;

const BUSY_POLL_INTERVAL_MS: u32 = 10;
const BUSY_TIMEOUT_MS: u32 = 10000;

pub struct Display {
    dc: Output<'static>,
    rst: Output<'static>,
    busy: Input<'static>,
    delay: Delay,
    display_spi: DisplaySpi,
}

impl Display {

    pub fn new(
        dc: Output<'static>,
        rst: Output<'static>,
        busy: Input<'static>,
        delay: Delay,
        display_spi: DisplaySpi,
    ) -> Self {
        Self {
            dc,
            rst,
            busy,
            delay,
            display_spi,
        }
    }

    pub fn send_command(&mut self, cmd: u8) -> Result<(), SpiError>{
        self.dc.set_low();
        self.display_spi.write(&[cmd])
    }

    pub fn send_data(&mut self, data: &[u8]) -> Result<(), SpiError>{
        self.dc.set_high();
        self.display_spi.write(data)
    }

    pub fn reset(&mut self){
        self.rst.set_high();
        self.delay.delay_millis(RESET_SETTLE_MS);

        self.rst.set_low();
        self.delay.delay_millis(RESET_PULSE_MS);

        self.rst.set_high();
        self.delay.delay_millis(RESET_SETTLE_MS);
    }

    pub fn wait_until_idle(&self)-> Result<(), DisplayError>{
        let mut waited = 0;
        while self.busy.is_high(){
            if waited > BUSY_TIMEOUT_MS{
                return Err(DisplayError::BusyTimeout);
            }
            self.delay.delay_millis(BUSY_POLL_INTERVAL_MS);
            waited += BUSY_POLL_INTERVAL_MS;
        }
        Ok(())
    }

}
