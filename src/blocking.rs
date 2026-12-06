use crate::Coefficients;
use crate::CrcError;
use crate::Error;
use crate::Measurement;
use crate::OverSamplingRatio;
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

        let mut read_coefficients = Coefficients {
            word_0: 0,
            c1_sens: 0,
            c2_off: 0,
            c3_tcs: 0,
            c4_tco: 0,
            c5_tref: 0,
            c6_temp_sens: 0,
        };

        read_coefficients.word_0 = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::Word0)
            .map_err(Error::BusError)?
            .value();

        let crc = (read_coefficients.word_0 >> 12) as u8;

        read_coefficients.c1_sens = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::C1Sens)
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c2_off = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::C2Off)
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c3_tcs = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::C3Tcs)
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c4_tco = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::C4Tco)
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c5_tref = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::C5Tref)
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c6_temp_sens = self
            .driver
            .prom_read()
            .dispatch_out_at(ll::PromRegion::C6TempSens)
            .map_err(Error::BusError)?
            .value();

        let calculated_crc = read_coefficients.calculate_crc();
        if calculated_crc != crc {
            return Err(Error::CrcMismatch(CrcError {
                expected: crc,
                calculated: calculated_crc,
            }));
        }

        self.coefficients = Some(read_coefficients);

        return Ok(());
    }

    fn temp_conversion(&mut self, osr: &OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_temperature()
            .dispatch_at(osr.map())
            .map_err(Error::BusError)?;

        return Ok(());
    }

    fn pres_conversion(&mut self, osr: &OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_pressure()
            .dispatch_at(osr.map())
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

        self.pres_conversion(&osr)?;
        self.delay.delay_ms(osr.map_delay().into());
        let pressure_raw = self.adc_read()?;

        self.temp_conversion(&osr)?;
        self.delay.delay_ms(osr.map_delay().into());
        let temperature_raw = self.adc_read()?;

        let compensated_measurement = self.variant.compensate(pressure_raw, temperature_raw, &co);

        return Ok(compensated_measurement);
    }

    pub fn free(self) -> I2C {
        return self.driver.free().free();
    }
}
