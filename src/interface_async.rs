use crate::I2C_ADDRESS;
use device_driver::AsyncCommandInterface;
use device_driver::CommandInterfaceBase;

pub(crate) struct Interface<I2C>
where
    I2C: embedded_hal_async::i2c::I2c,
{
    i2c: I2C,
}

impl<I2C: embedded_hal_async::i2c::I2c> CommandInterfaceBase for Interface<I2C> {
    type Error = I2C::Error;
    type AddressType = u8;
}

impl<I2C: embedded_hal_async::i2c::I2c> AsyncCommandInterface for Interface<I2C> {
    async fn dispatch_command(
        &mut self,
        address: Self::AddressType,
        _input: &mut [u8],
        _input_metadata: &device_driver::FieldsetMetadata,
        output: &mut [u8],
        _output_metadata: &device_driver::FieldsetMetadata,
    ) -> Result<(), Self::Error> {
        if output.is_empty() {
            self.i2c.write(I2C_ADDRESS, &[address]).await?;

            return Ok(());
        }

        self.i2c.write_read(I2C_ADDRESS, &[address], output).await?;

        return Ok(());
    }
}

impl<I2C: embedded_hal_async::i2c::I2c> Interface<I2C> {
    pub const fn new(i2c: I2C) -> Self {
        return Self { i2c };
    }

    pub fn free(self) -> I2C {
        return self.i2c;
    }
}
