# MS5837-x Driver
A `no-std` driver for the MS5837 series of absolute pressure sensors from TE Connectivity, blocking or async.

## Supported devices
- MS5837-30BA
- MS5837-02BA
- Tested on hardware: MS5837-30BA with an STM32F401. MS5837-02BA is untested on real hardware, as-is it is based entirely on the datasheet.

## Usage
```
use ms5837::{blocking::Ms5837, OverSamplingRatio, SensorVariant};

// Select your sensor variant (!important! readings will be silently wrong otherwise)
let mut baro = Ms5837::new(
    SensorVariant::X30Ba,
    i2c,
    delay,
);

// You must initialise the sensor before taking any readings.
// This loads and validates your sensor's unique coefficients, used for
// calculating the measurement from raw sensor readings.
// Note: this can fail. The driver will refuse to take a measurement
// until you've had a successful init.
if let Err(e) = baro.init() {
    // handle the error as you please
}

// Then take your measurement
match baro.measure(OverSamplingRatio::Osr8192) {
    Ok(m) => (), // m contains your measurement. you can retrieve values with, for example
        // m.temperature_to_celsius(),
        // m.pressure_to_atm()
    Err(e) => (), // handle the error as you please
}
```

## Features
At least one of the blocking or async features must be enabled in your
cargo.toml. Both can be used simultaneously.

## Known Limitations
When performing the compensation maths, the datasheet seems to round down,
whereas rust's / operator rounds towards 0.
It's a one count difference, .1 mbar of pressure, in *some* cases. For now i'm just dividing
for simplicity, but this is technically out of spec.

## Changelog
`0.1.0`: first release, functional with technically incorrect compensation maths 
