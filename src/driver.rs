use super::jd9855::Cmd;
use embedded_hal::spi::{Operation, SpiDevice};
use log::info;

pub const TAG: &str = "JD9853";

pub struct JD9853Driver<SPI> {
    spi: SPI,
}

impl<SPI> JD9853Driver<SPI>
where
    SPI: SpiDevice,
{
    pub fn new(spi: SPI) -> Self {
        Self { spi }
    }

    pub fn read(&mut self) -> Result<[u8; 2], MyError<SPI::Error>> {
        let mut buf = [0; 2];

        self.spi
            .transaction(&mut [Operation::Write(&[Cmd::DISPON.bits()]), Operation::Read(&mut buf)])
            .map_err(MyError::Spi)?;

        Ok(buf)
    }
    pub fn init(&mut self) {
        info!("Init JD9853Driver");
    }
    // pub fn cmd(&mut self, command: u8) -> Result<(), MyError<SPI::Error>> {
    //     self.wr.set_low().map_err(MyError::Spi)?;
    //     self.spi
    //         .write(&[command])
    //         .map_err(MyError::Spi)?;
    //     self.spi.flush().map_err(MyError::Spi)
    // }
}

#[derive(Copy, Clone, Debug)]
pub enum MyError<SPI> {
    Spi(SPI),
}
