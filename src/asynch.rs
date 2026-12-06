use crate::Coefficients;
use crate::CrcError;
use crate::Error;
use crate::Measurement;
use crate::OverSamplingRatio;
use crate::SensorVariant;
use crate::interface_async;
use crate::ll;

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
    pub const fn new(sensor_variant: SensorVariant, i2c: I2C, delay: D) -> Self {
        return Self {
            variant: sensor_variant,
            driver: ll::Ms5837::new(interface_async::Interface::new(i2c)),
            delay,
            coefficients: None,
        };
    }

    pub async fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.coefficients = None;

        self.driver
            .reset()
            .dispatch_async()
            .await
            .map_err(Error::BusError)?;

        self.delay.delay_ms(10).await;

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
            .dispatch_out_at_async(ll::PromRegion::Word0)
            .await
            .map_err(Error::BusError)?
            .value();

        let crc = (read_coefficients.word_0 >> 12) as u8;

        read_coefficients.c1_sens = self
            .driver
            .prom_read()
            .dispatch_out_at_async(ll::PromRegion::C1Sens)
            .await
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c2_off = self
            .driver
            .prom_read()
            .dispatch_out_at_async(ll::PromRegion::C2Off)
            .await
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c3_tcs = self
            .driver
            .prom_read()
            .dispatch_out_at_async(ll::PromRegion::C3Tcs)
            .await
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c4_tco = self
            .driver
            .prom_read()
            .dispatch_out_at_async(ll::PromRegion::C4Tco)
            .await
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c5_tref = self
            .driver
            .prom_read()
            .dispatch_out_at_async(ll::PromRegion::C5Tref)
            .await
            .map_err(Error::BusError)?
            .value();
        read_coefficients.c6_temp_sens = self
            .driver
            .prom_read()
            .dispatch_out_at_async(ll::PromRegion::C6TempSens)
            .await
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

    async fn temp_conversion(&mut self, osr: &OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_temperature()
            .dispatch_at_async(osr.map())
            .await
            .map_err(Error::BusError)?;

        return Ok(());
    }

    async fn pres_conversion(&mut self, osr: &OverSamplingRatio) -> Result<(), Error<I2C::Error>> {
        if self.coefficients.is_none() {
            return Err(Error::SensorUninitialised);
        }
        self.driver
            .convert_pressure()
            .dispatch_at_async(osr.map())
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

    pub async fn measure(
        &mut self,
        osr: OverSamplingRatio,
    ) -> Result<Measurement, Error<I2C::Error>> {
        let Some(co) = self.coefficients else {
            return Err(Error::SensorUninitialised);
        };

        self.pres_conversion(&osr).await?;
        self.delay.delay_ms(osr.map_delay().into()).await;
        let pressure_raw = self.adc_read().await?;

        self.temp_conversion(&osr).await?;
        self.delay.delay_ms(osr.map_delay().into()).await;
        let temperature_raw = self.adc_read().await?;

        let compensated_measurement = self.variant.compensate(pressure_raw, temperature_raw, &co);

        return Ok(compensated_measurement);
    }

    pub fn free(self) -> I2C {
        return self.driver.free().free();
    }
}
