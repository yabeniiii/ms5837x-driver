//! Async driver

use crate::Coefficients;
use crate::Error;
use crate::Measurement;
use crate::OverSamplingRatio;
use crate::PROM_REGIONS;
use crate::SensorVariant;
use crate::interface_async;
use crate::ll;

/// Represents an async MS5837 sensor  
/// Generics:
/// - `I2C`: the bus provided by embedded_hal_async
/// - `D`: delay provider from embedded_hal_async
pub struct Ms5837<I2C, D>
where
    I2C: embedded_hal_async::i2c::I2c,
    D: embedded_hal_async::delay::DelayNs,
{
    variant: SensorVariant,
    driver: ll::Ms5837<interface_async::Interface<I2C>>,
    delay: D,
    coefficients: Option<Coefficients>,
}

impl<I2C: embedded_hal_async::i2c::I2c, D: embedded_hal_async::delay::DelayNs> Ms5837<I2C, D> {
    /// Creates an uninitialised driver.  
    /// `sensor_variant` - Decides if we use the compensation maths for the -30BA or -02BA  
    /// `i2c` - I2C bus provided by your hal. Takes ownership  
    /// `delay` - Delay provider provided by your hal. Takes ownership  
    /// **Returns** an uninitialised sensor  
    pub const fn new(sensor_variant: SensorVariant, i2c: I2C, delay: D) -> Self {
        return Self {
            variant: sensor_variant,
            driver: ll::Ms5837::new(interface_async::Interface::new(i2c)),
            delay,
            coefficients: None,
        };
    }

    /// Initialises the sensor.  
    /// **Errors** on an I2C error, bad PROM read, or a failed CRC validation
    pub async fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.coefficients = None;

        self.driver
            .reset()
            .dispatch_async()
            .await
            .map_err(Error::BusError)?;

        self.delay.delay_ms(10).await;

        let mut read_prom = [0u16; 7];
        for (slot, region) in read_prom.iter_mut().zip(PROM_REGIONS) {
            *slot = self
                .driver
                .prom_read()
                .dispatch_out_at_async(region)
                .await
                .map_err(Error::BusError)?
                .value();
        }

        if (read_prom[1..7] == [0u16; 6]) || (read_prom[1..7] == [u16::MAX; 6]) {
            return Err(Error::BadPromRead);
        }

        let read_coefficients = Coefficients::from_prom(read_prom).map_err(Error::CrcMismatch)?;

        self.coefficients = Some(read_coefficients);

        return Ok(());
    }

    // Begins a temperature conversion
    async fn temp_conversion(&mut self, osr: OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_temperature()
            .dispatch_at_async(osr.into())
            .await
            .map_err(Error::BusError)?;

        return Ok(());
    }

    // Begins a pressure conversion
    async fn pres_conversion(&mut self, osr: OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_pressure()
            .dispatch_at_async(osr.into())
            .await
            .map_err(Error::BusError)?;

        return Ok(());
    }

    async fn adc_read(&mut self) -> Result<u32, Error<I2C::Error>> {
        let adc_val = self
            .driver
            .adc_read()
            .dispatch_out_async()
            .await
            .map_err(Error::BusError)?
            .value();

        if adc_val == 0 {
            return Err(Error::BadAdcRead);
        }

        return Ok(adc_val);
    }

    /// Starts pressure conversion, reads its value, starts and reads temperature
    /// conversion, and compensates the measurement.  
    /// Awaits 2x [`crate::OverSamplingRatio`]-based conversion time delay, plus bus time.  
    /// `osr` - Decides which oversampling ratio we use for conversions, and
    ///         consequently the delay period.  
    /// **Returns** the compensated [`crate::Measurement`] (see also [Known Limitations](crate#known-limitations)).  
    /// **Errors on** an uninitialised sensor, I2C error, or bad adc read.
    pub async fn measure(
        &mut self,
        osr: OverSamplingRatio,
    ) -> Result<Measurement, Error<I2C::Error>> {
        let Some(co) = self.coefficients else {
            return Err(Error::SensorUninitialised);
        };

        self.pres_conversion(osr).await?;
        self.delay.delay_ms(osr.conversion_delay_ms().into()).await;
        let pressure_raw = self.adc_read().await?;

        self.temp_conversion(osr).await?;
        self.delay.delay_ms(osr.conversion_delay_ms().into()).await;
        let temperature_raw = self.adc_read().await?;

        let compensated_measurement = self.variant.compensate(pressure_raw, temperature_raw, &co);

        return Ok(compensated_measurement);
    }

    /// Consumes driver to give you back the bus and delay.  
    /// Doesn't interact with the sensor.  
    /// **Returns** the I2C bus and delay provider provided in [`crate::asynch::Ms5837::new()`].
    pub fn free(self) -> (I2C, D) {
        return (self.driver.free().free(), self.delay);
    }
}
