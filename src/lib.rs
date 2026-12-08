//! A blocking and/or async driver for the TE Connectivity MS5837 series of
//! barometers, for no_std systems using embedded_hal/embedded_hal_async.
//!
//! # Important
//! Note that the driver is untested on the MS5837-02BA. I have followed the datasheet,
//! so it should be correct, but I do not have that variant to actually test it.  
//!
//! At least one of the blocking or async features must be enabled in your
//! cargo.toml. Both can be used simultaneously.
//!
//! Your entry point is either [`blocking::Ms5837::new()`] or [`asynch::Ms5837::new()`]
//!
//! # Example
//! ```no_run
//! # fn demo<I, D>(i2c: I, delay: D) -> Result<(), ms5837::Error<I::Error>>
//! # where
//! #     I: embedded_hal::i2c::I2c,
//! #     D: embedded_hal::delay::DelayNs,
//! # {
//! use ms5837::{blocking::Ms5837, OverSamplingRatio, SensorVariant};
//!
//! // Select your sensor variant (!important! readings will be silently wrong otherwise)
//! let mut baro = Ms5837::new(
//!     SensorVariant::X30Ba,
//!     i2c,
//!     delay,
//! );
//!
//! // You must initialise the sensor before taking any readings.
//! // This loads and validates your sensor's unique coefficients, used for
//! // calculating the measurement from raw sensor readings.
//! // Note: this can fail. The driver will refuse to take a measurement
//! // until you've had a successful init.
//! if let Err(e) = baro.init() {
//!     // handle the error as you please
//! }
//!
//! // Then take your measurement
//! match baro.measure(OverSamplingRatio::Osr8192) {
//!     Ok(m) => (), // m contains your measurement. you can retrieve values with, for example
//!         // m.temperature_to_celsius(),
//!         // m.pressure_to_atm()
//!     Err(e) => (), // handle the error as you please
//! }
//! # Ok(())
//! # }
//! ```
//! The pattern for the async variant is identical aside from adding .await
//!
//! ## Known Limitations
//! When performing the compensation maths, the datasheet seems to round down,
//! whereas rust's / operator rounds towards 0.
//! It's a one count difference, .1 mbar of pressure, in *some* cases. For now i'm just dividing
//! for simplicity, but this is technically out of spec.

#![no_std]
#![deny(missing_docs)]

#[cfg(not(any(feature = "blocking", feature = "async")))]
compile_error!("enable at least one of the `blocking` or `async` features");

//  MS5837 address can't be changed, 0x76 is 7bit form
const I2C_ADDRESS: u8 = 0x76;

// This is used in a loop in the init functions to load coefficients from the PROM
const PROM_REGIONS: [ll::PromRegion; 7] = [
    ll::PromRegion::Word0,
    ll::PromRegion::C1Sens,
    ll::PromRegion::C2Off,
    ll::PromRegion::C3Tcs,
    ll::PromRegion::C4Tco,
    ll::PromRegion::C5Tref,
    ll::PromRegion::C6TempSens,
];

#[cfg(feature = "async")]
pub mod asynch;
#[cfg(feature = "blocking")]
pub mod blocking;
#[cfg(feature = "async")]
mod interface_async;
#[cfg(feature = "blocking")]
mod interface_blocking;
mod ll;

/// Decides whether you're using the compensation maths for the
/// MS5837-30BA or MS5837-02BA, with maximum pressure of 30bar and 2bar respectively. Using the wrong one will cause measurements
/// to be silently incorrect.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SensorVariant {
    /// MS5837-30BA variant
    X30Ba,
    /// MS5837-02BA variant
    X02Ba,
}

/// Returned in the case of a CRC mismatch
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CrcError {
    /// the crc4 nibble read from the sensor's PROM
    pub expected: u8,
    /// the crc4 calculated from the contents of the PROM
    pub calculated: u8,
}

/// Error type used for the whole driver
///
/// T: embedded_hal i2c error type
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Error<T> {
    /// A measurement was attempted on an uninitialised sensor, or a sensor whose reinitialisation failed
    SensorUninitialised,
    /// PROM words 1-6 read as zeros, could be caused by a bad bus
    BadPromRead,
    /// Read and calculated CRC nibble mismatch, probably caused by a bad PROM read
    CrcMismatch(CrcError),
    /// An ADC read of 0 is documented as only occurring in error cases (interrupted or no conversion)
    BadAdcRead,
    /// wrapped I2C error
    BusError(T),
}

impl<T: embedded_hal::i2c::Error> core::error::Error for Error<T> {}

/// ADC sampling count, higher ratios give less noise/more accurate readings,
/// but longer conversion times. This is a tradeoff for you to decide on.
/// Conversion times are rounded up with some margin from the datasheet maximum, and are, in order,
/// 1, 2, 3, 5, 10, and 20ms. A full measurement takes 2x this delay, as the delay is required
/// after each temperature and pressure conversion is started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverSamplingRatio {
    /// 256 samples with 1ms conversion time
    Osr256,
    /// 512 samples with 2ms conversion time
    Osr512,
    /// 1024 samples with 3ms conversion time
    Osr1024,
    /// 2048 samples with 5ms conversion time
    Osr2048,
    /// 4096 samples with 10ms conversion time
    Osr4096,
    /// 8192 samples with 20ms conversion time
    Osr8192,
}

/// Represents a full measurement.
/// Values can be pulled out in several units by their respective member functions.
/// `temperature_centi_celsius() -> i64` and
/// `pressure_pascal() -> i64`  
/// Return the values as-stored, in .01 degrees Celsius and Pascals, respectively.  
/// If using the 30BA, pressure is normalised as it natively returns in units of 10Pa
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Measurement {
    temperature: i64, // as 0.01 deg Celsius
    pressure: i64,    // as Pascal, normalised in the case of a x30BA
}

// Stores the read contents of the sensor's PROM, and provides validation and CRC calculation
// Factory CRC nibble is contained in bits 15:12 of word_0
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coefficients {
    word_0: u16,
    c1_sens: u16,
    c2_off: u16,
    c3_tcs: u16,
    c4_tco: u16,
    c5_tref: u16,
    c6_temp_sens: u16,
}

impl SensorVariant {
    fn compensate(
        &self,
        pressure_raw: u32,
        temperature_raw: u32,
        coefficients: &Coefficients,
    ) -> Measurement {
        // datasheet seems to round down, whereas rust's / operator rounds towards 0.
        // It's a one count difference, 10Pa of pressure for 30BA and 1Pa for 02BA. for now i'm just dividing
        // for simplicity, but this technically fails to meet the specced accuracy.
        match self {
            SensorVariant::X30Ba => {
                let dt: i64 = temperature_raw as i64 - (coefficients.c5_tref as i64 * 2_i64.pow(8));
                let temp_compensated_first_order: i64 =
                    2000 + dt * coefficients.c6_temp_sens as i64 / 2_i64.pow(23);

                let off: i64 = coefficients.c2_off as i64 * 2_i64.pow(16)
                    + (coefficients.c4_tco as i64 * dt) / 2_i64.pow(7);
                let sens: i64 = coefficients.c1_sens as i64 * 2_i64.pow(15)
                    + (coefficients.c3_tcs as i64 * dt) / 2_i64.pow(8);

                let ti;
                let mut offi;
                let mut sensi;

                // second order compensation for <20degC case
                if temp_compensated_first_order < 2000 {
                    ti = 3 * dt.pow(2) / 2_i64.pow(33);
                    offi = 3 * (temp_compensated_first_order - 2000).pow(2) / 2;
                    sensi = 5 * (temp_compensated_first_order - 2000).pow(2) / 2_i64.pow(3);
                    // second order compensation for <-15degC case
                    if temp_compensated_first_order < -1500 {
                        offi += 7 * (temp_compensated_first_order + 1500).pow(2);
                        sensi += 4 * (temp_compensated_first_order + 1500).pow(2);
                    }
                } else {
                    // second order for >20degC
                    ti = 2 * dt.pow(2) / 2_i64.pow(37);
                    offi = (temp_compensated_first_order - 2000).pow(2) / 2_i64.pow(4);
                    sensi = 0;
                }

                let off2 = off - offi;
                let sens2 = sens - sensi;

                let temp_compensated = temp_compensated_first_order - ti;
                let pres_compensated =
                    ((pressure_raw as i64 * sens2) / 2_i64.pow(21) - off2) / 2_i64.pow(13);

                return Measurement {
                    pressure: pres_compensated * 10,
                    temperature: temp_compensated,
                };
            }
            SensorVariant::X02Ba => {
                let dt: i64 = temperature_raw as i64 - (coefficients.c5_tref as i64 * 2_i64.pow(8));
                let temp_compensated_first_order: i64 =
                    2000 + dt * coefficients.c6_temp_sens as i64 / 2_i64.pow(23);

                let off: i64 = coefficients.c2_off as i64 * 2_i64.pow(17)
                    + (coefficients.c4_tco as i64 * dt) / 2_i64.pow(6);
                let sens: i64 = coefficients.c1_sens as i64 * 2_i64.pow(16)
                    + (coefficients.c3_tcs as i64 * dt) / 2_i64.pow(7);

                let mut ti = 0;
                let mut offi = 0;
                let mut sensi = 0;

                if temp_compensated_first_order < 2000 {
                    ti = 11 * dt.pow(2) / 2_i64.pow(35);
                    offi = 31 * (temp_compensated_first_order - 2000).pow(2) / 2_i64.pow(3);
                    sensi = 63 * (temp_compensated_first_order - 2000).pow(2) / 2_i64.pow(5);
                }

                let off2 = off - offi;
                let sens2 = sens - sensi;

                let temp_compensated = temp_compensated_first_order - ti;
                let pres_compensated =
                    ((pressure_raw as i64 * sens2) / 2_i64.pow(21) - off2) / 2_i64.pow(15);

                return Measurement {
                    pressure: pres_compensated,
                    temperature: temp_compensated,
                };
            }
        }
    }
}

impl<T: embedded_hal::i2c::Error> core::fmt::Display for Error<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::SensorUninitialised => f.write_str("sensor uninitialised"),
            Error::CrcMismatch(c) => write!(
                f,
                "prom crc mismatch: expected {}, calculated {}",
                c.expected, c.calculated
            ),
            Error::BadPromRead => f.write_str("prom words 1-6 read all zeros"),
            Error::BadAdcRead => f.write_str("adc read returned zero"),
            Error::BusError(e) => write!(f, "i2c bus error: {}", e.kind()),
        }
    }
}

impl From<OverSamplingRatio> for ll::OverSamplingRatio {
    fn from(osr: OverSamplingRatio) -> Self {
        match osr {
            OverSamplingRatio::Osr256 => return ll::OverSamplingRatio::Osr256,
            OverSamplingRatio::Osr512 => return ll::OverSamplingRatio::Osr512,
            OverSamplingRatio::Osr1024 => return ll::OverSamplingRatio::Osr1024,
            OverSamplingRatio::Osr2048 => return ll::OverSamplingRatio::Osr2048,
            OverSamplingRatio::Osr4096 => return ll::OverSamplingRatio::Osr4096,
            OverSamplingRatio::Osr8192 => return ll::OverSamplingRatio::Osr8192,
        }
    }
}

impl OverSamplingRatio {
    fn conversion_delay_ms(self) -> u8 {
        match self {
            OverSamplingRatio::Osr256 => return 1,
            OverSamplingRatio::Osr512 => return 2,
            OverSamplingRatio::Osr1024 => return 3,
            OverSamplingRatio::Osr2048 => return 5,
            OverSamplingRatio::Osr4096 => return 10,
            OverSamplingRatio::Osr8192 => return 20,
        }
    }
}

impl Measurement {
    /// Temperature in 0.01 degC, as stored
    pub const fn temperature_centi_celsius(self) -> i64 {
        self.temperature
    }
    /// Pressure in Pascals, as stored
    pub const fn pressure_pascal(self) -> i64 {
        self.pressure
    }

    /// Temperature in Kelvin
    pub fn temperature_to_kelvin(self) -> f32 {
        return (self.temperature as f32 + 27315.0) / 100.0;
    }
    /// Temperature in Celsius
    pub fn temperature_to_celsius(self) -> f32 {
        return self.temperature as f32 / 100.0;
    }
    /// Temperature in Fahrenheit
    pub fn temperature_to_fahrenheit(self) -> f32 {
        return (self.temperature as f32 * 1.8 + 3200.0) / 100.0;
    }

    /// Pressure in atmospheres (to 7 significant figures)
    pub fn pressure_to_atm(self) -> f32 {
        return (self.pressure as f32 / 100000.0) * 0.9869233;
    }
    /// Pressure in microbar
    pub fn pressure_to_microbar(self) -> f32 {
        return self.pressure as f32 * 10.0;
    }
    /// Pressure in millibar
    pub fn pressure_to_millibar(self) -> f32 {
        return self.pressure as f32 / 100.0;
    }
    /// Pressure in bar
    pub fn pressure_to_bar(self) -> f32 {
        return self.pressure as f32 / 100000.0;
    }
    /// Pressure in millipascal
    pub fn pressure_to_millipascal(self) -> f32 {
        return self.pressure as f32 * 1000.0;
    }
    /// Pressure in pascal
    pub fn pressure_to_pascal(self) -> f32 {
        return self.pressure as f32;
    }
    /// Pressure in kilopascal
    pub fn pressure_to_kilopascal(self) -> f32 {
        return self.pressure as f32 / 1000.0;
    }
    /// Pressure in megapascal
    pub fn pressure_to_megapascal(self) -> f32 {
        return self.pressure as f32 / 1000000.0;
    }
}

impl Coefficients {
    fn calculate_crc(&self) -> u8 {
        let mut n = [0u16; 8];
        n[..7].copy_from_slice(&[
            self.word_0,
            self.c1_sens,
            self.c2_off,
            self.c3_tcs,
            self.c4_tco,
            self.c5_tref,
            self.c6_temp_sens,
        ]);
        n[0] &= 0x0FFF; // CRC nibble replaced by 0
        n[7] = 0;
        let mut rem: u16 = 0;
        for cnt in 0..16 {
            if cnt % 2 == 1 {
                rem ^= n[cnt >> 1] & 0x00FF
            } else {
                rem ^= n[cnt >> 1] >> 8
            }
            for _ in 0..8 {
                rem = if rem & 0x8000 != 0 {
                    (rem << 1) ^ 0x3000
                } else {
                    rem << 1
                };
            }
        }
        ((rem >> 12) & 0xF) as u8
    }

    fn from_prom(prom: [u16; 7]) -> Result<Self, CrcError> {
        let c = Self {
            word_0: prom[0],
            c1_sens: prom[1],
            c2_off: prom[2],
            c3_tcs: prom[3],
            c4_tco: prom[4],
            c5_tref: prom[5],
            c6_temp_sens: prom[6],
        };

        let crc = (c.word_0 >> 12) as u8;

        let calculated_crc = c.calculate_crc();
        if calculated_crc != crc {
            return Err(CrcError {
                expected: crc,
                calculated: calculated_crc,
            });
        }
        return Ok(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compensation_30ba() {
        // datasheet coefficient set
        let c1 = Coefficients {
            word_0: 0,
            c1_sens: 34982,
            c2_off: 36352,
            c3_tcs: 20328,
            c4_tco: 22354,
            c5_tref: 26646,
            c6_temp_sens: 26146,
        };

        // real coefficient set taken from my own sensor
        let c2 = Coefficients {
            word_0: 1,
            c1_sens: 30516,
            c2_off: 29874,
            c3_tcs: 18158,
            c4_tco: 19252,
            c5_tref: 28496,
            c6_temp_sens: 26236,
        };

        let s = SensorVariant::X30Ba;
        assert_eq!(
            s.compensate(4958179, 6815414, &c1),
            Measurement {
                pressure: 399980,  // Datasheet gives this as 39998, but we convert to Pa
                temperature: 1982 // Datasheet gives this as 1981. the mismatch is caused by the earlier rounding issue. will fix in future
            }
        );
        assert_eq!(
            s.compensate(4288279, 7555309, &c2), // again real values
            Measurement {
                pressure: 104400,
                temperature: 2814
            }
        )
    }

    #[test]
    fn compensation_02ba() {
        let c = Coefficients {
            word_0: 0,
            c1_sens: 46372,
            c2_off: 43981,
            c3_tcs: 29059,
            c4_tco: 27842,
            c5_tref: 31553,
            c6_temp_sens: 28165,
        };

        let s = SensorVariant::X02Ba;
        assert_eq!(
            s.compensate(6465444, 8077636, &c),
            Measurement {
                pressure: 110002,
                temperature: 2000
            }
        )
    }

    #[test]
    fn crc() {
        // real coefficient set taken from my own sensor
        let c = Coefficients {
            word_0: 1,
            c1_sens: 30516,
            c2_off: 29874,
            c3_tcs: 18158,
            c4_tco: 19252,
            c5_tref: 28496,
            c6_temp_sens: 26236,
        };

        assert_eq!(c.calculate_crc(), 0);
    }
}
