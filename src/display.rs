pub mod commands;

use core::convert::Infallible;

use embedded_hal_bus::spi::{DeviceError, ExclusiveDevice};
use embedded_hal::spi::SpiDevice;

use esp_hal::{
    Blocking,
    delay::Delay,
    gpio::{Input, Output},
    spi::master::Spi,
};

use log::{debug};


#[derive(Debug)]
pub enum DisplayError{
    Spi(SpiError),
    BusyTimeout
}

impl From<SpiError> for DisplayError{
    fn from(err: SpiError) -> Self{
        DisplayError::Spi(err)
    }
}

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

    pub fn reset(&mut self){
        self.rst.set_high();
        self.delay.delay_millis(commands::RESET_SETTLE_MS);

        self.rst.set_low();
        self.delay.delay_millis(commands::RESET_PULSE_MS);

        self.rst.set_high();
        self.delay.delay_millis(commands::RESET_SETTLE_MS);
    }

    pub fn wait_until_idle(&self)-> Result<(), DisplayError>{
        let mut waited = 0;
        while self.busy.is_high(){
            if waited > commands::BUSY_TIMEOUT_MS{
                return Err(DisplayError::BusyTimeout);
            }
            self.delay.delay_millis(commands::BUSY_POLL_INTERVAL_MS);
            waited += commands::BUSY_POLL_INTERVAL_MS;
        }

        debug!("busy released after {waited} ms");
        Ok(())
    }

    pub fn init(&mut self) -> Result<(), DisplayError>{
        self.reset();
        self.send_command(0x12)?;

        self.send_command(0x21)?;
        self.send_data(&[0x40, 0x00])?;

        // Border Waveform
        self.send_command(0x3C)?;
        self.send_data(&[0x05])?;

        // Data Entry Mode: X+, Y+
        self.send_command(0x11)?;
        self.send_data(&[0x03])?;

        self.set_windows(0,0, commands::WIDTH -1, commands::HEIGHT -1 )?;
        self.set_cursor(0, 0)?;
        self.wait_until_idle()?;
        
        Ok(())

    }

    fn set_windows(&mut self, x_start: u16, y_start: u16, x_end: u16, y_end: u16) -> Result<(), DisplayError> {
        self.send_command(commands::SET_RAM_X_RANGE)?;
        self.send_data(&[(x_start / 8) as u8, (x_end / 8) as u8])?;

        let [y_start_lo, y_start_hi] = y_start.to_le_bytes();
        let [y_end_lo, y_end_hi] = y_end.to_le_bytes();

        self.send_command(commands::SET_RAM_Y_RANGE)?;
        self.send_data(&[y_start_lo, y_start_hi, y_end_lo, y_end_hi])?;
        Ok(())
    }

    fn set_cursor(&mut self, x: u16, y: u16) -> Result<(), DisplayError> {
        self.send_command(commands::SET_RAM_X_COUNTER)?;
        self.send_data(&[(x / 8) as u8])?;

        let [y_lo, y_hi] = y.to_le_bytes();

        self.send_command(commands::SET_RAM_Y_COUNTER)?;
        self.send_data(&[y_lo, y_hi])?;
        Ok(())
    }

    pub fn turn_on_display(&mut self) -> Result<(), DisplayError>{
        self.send_command(commands::DISPLAY_UPDATE_SEQUENCE)?;
        self.send_data(&[commands::UPDATE_SEQUENCE_FULL])?;

        self.send_command(commands::MASTER_ACTIVATION)?;
        
        self.wait_until_idle()?;
        Ok(())
    }

    pub fn fill(&mut self, byte: u8) -> Result<(), DisplayError>{
        self.send_command(commands::WRITE_RAM_BW)?;
        let row = [byte; commands::ROW_BYTES];

        for _ in 0..commands::ROW_COUNT{
            self.send_data(&row)?;
        }

        self.send_command(commands::WRITE_RAM_RED)?;
        for _ in 0..commands::ROW_COUNT{
            self.send_data(&row)?;
        }
        self.turn_on_display()?;
        Ok(())
    }

    pub fn sleep(&mut self) -> Result<(), DisplayError>{
        self.send_command(commands::DEEP_SLEEP)?;
        self.send_data(&[commands::DEEP_SLEEP_1])?;

        self.delay.delay_millis(commands::SLEEP_DELAY);

        Ok(())
    }


}
