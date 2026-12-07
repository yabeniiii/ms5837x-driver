use crate::Coefficients;
use crate::Error;
use crate::Measurement;
use crate::OverSamplingRatio;
use crate::PROM_REGIONS;
use crate::SensorVariant;
use crate::interface_blocking;
use crate::ll;

pub struct Ms5837<I2C, D>
where
    I2C: embedded_hal::i2c::I2c,
    D: embedded_hal::delay::DelayNs,
{
    variant: SensorVariant,
    driver: ll::Ms5837<interface_blocking::Interface<I2C>>,
    delay: D,
    coefficients: Option<Coefficients>,
}

impl<I2C: embedded_hal::i2c::I2c, D: embedded_hal::delay::DelayNs> Ms5837<I2C, D> {
    pub const fn new(sensor_variant: SensorVariant, i2c: I2C, delay: D) -> Self {
        return Self {
            variant: sensor_variant,
            driver: ll::Ms5837::new(interface_blocking::Interface::new(i2c)),
            delay,
            coefficients: None,
        };
    }

    pub fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.coefficients = None;

        self.driver.reset().dispatch().map_err(Error::BusError)?;

        self.delay.delay_ms(10);

        let mut read_prom = [0u16; 7];
        for (slot, region) in read_prom.iter_mut().zip(PROM_REGIONS) {
            *slot = self
                .driver
                .prom_read()
                .dispatch_out_at(region)
                .map_err(Error::BusError)?
                .value();
        }

        if read_prom[1..7] == [0u16; 6] {
            return Err(Error::BadPromRead);
        }

        let read_coefficients = Coefficients::from_prom(read_prom).map_err(Error::CrcMismatch)?;

        self.coefficients = Some(read_coefficients);

        return Ok(());
    }

    fn temp_conversion(&mut self, osr: OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_temperature()
            .dispatch_at(osr.into())
            .map_err(Error::BusError)?;

        return Ok(());
    }

    fn pres_conversion(&mut self, osr: OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_pressure()
            .dispatch_at(osr.into())
            .map_err(Error::BusError)?;

        return Ok(());
    }

    fn adc_read(&mut self) -> Result<u32, Error<I2C::Error>> {
        let adc_val = self
            .driver
            .adc_read()
            .dispatch_out()
            .map_err(Error::BusError)?
            .value();

        if adc_val == 0 {
            return Err(Error::BadAdcRead);
        }

        return Ok(adc_val);
    }

    pub fn measure(&mut self, osr: OverSamplingRatio) -> Result<Measurement, Error<I2C::Error>> {
        let Some(co) = self.coefficients else {
            return Err(Error::SensorUninitialised);
        };

        self.pres_conversion(osr)?;
        self.delay.delay_ms(osr.conversion_delay_ms().into());
        let pressure_raw = self.adc_read()?;

        self.temp_conversion(osr)?;
        self.delay.delay_ms(osr.conversion_delay_ms().into());
        let temperature_raw = self.adc_read()?;

        let compensated_measurement = self.variant.compensate(pressure_raw, temperature_raw, &co);

        return Ok(compensated_measurement);
    }

    pub fn free(self) -> (I2C, D) {
        return (self.driver.free().free(), self.delay);
    }
}
