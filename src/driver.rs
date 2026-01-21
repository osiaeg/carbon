use embedded_hal::spi::{Operation, SpiDevice};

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
            .transaction(&mut [Operation::Write(&[0x90]), Operation::Read(&mut buf)])
            .map_err(MyError::Spi)?;

        Ok(buf)
    }
}

#[derive(Copy, Clone, Debug)]
pub enum MyError<SPI> {
    Spi(SPI),
}
