use core::convert::Infallible;

use embedded_hal_bus::spi::{DeviceError, ExclusiveDevice};
use embedded_hal::spi::SpiDevice;

use esp_hal::{
    Blocking,
    delay::Delay,
    gpio::{Input, Output},
    spi::master::Spi,
};

type DisplaySpi = ExclusiveDevice<Spi<'static, Blocking>, Output<'static>, Delay>;
type SpiError = DeviceError<esp_hal::spi::Error, Infallible>;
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

}
