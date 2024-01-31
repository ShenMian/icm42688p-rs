use crate::error::Error;

/// Accelerometer output data rate.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum AccelOdr {
    /// 32 kHz (LN mode).
    Hz32k = 1,
    /// 16 kHz (LN mode).
    Hz16k = 2,
    /// 8 kHz (LN mode).
    Hz8k = 3,
    /// 4 kHz (LN mode).
    Hz4k = 4,
    /// 2 kHz (LN mode).
    Hz2k = 5,
    /// 1 kHz (LN mode).
    #[default]
    Hz1k = 6,
    /// 200 Hz (LP or LN mode).
    Hz200 = 7,
    /// 100 Hz (LP or LN mode).
    Hz100 = 8,
    /// 50 Hz (LP or LN mode).
    Hz50 = 9,
    /// 25 Hz (LP or LN mode).
    Hz25 = 10,
    /// 12.5 Hz (LP or LN mode).
    Hz12_5 = 11,
    /// 6.25 Hz (LP mode).
    Hz6_25 = 12,
    /// 3.125 Hz (LP mode).
    Hz3_125 = 13,
    /// 1.5625 Hz (LP mode).
    Hz1_5625 = 14,
    /// 500 Hz (LP or LN mode).
    Hz500 = 15,
}

impl AccelOdr {
    /// Output data rate in Hz.
    pub const fn as_hz(self) -> f32 {
        match self {
            Self::Hz32k => 32_000.0,
            Self::Hz16k => 16_000.0,
            Self::Hz8k => 8_000.0,
            Self::Hz4k => 4_000.0,
            Self::Hz2k => 2_000.0,
            Self::Hz1k => 1_000.0,
            Self::Hz500 => 500.0,
            Self::Hz200 => 200.0,
            Self::Hz100 => 100.0,
            Self::Hz50 => 50.0,
            Self::Hz25 => 25.0,
            Self::Hz12_5 => 12.5,
            Self::Hz6_25 => 6.25,
            Self::Hz3_125 => 3.125,
            Self::Hz1_5625 => 1.5625,
        }
    }

    /// Returns true if this ODR is supported in Low Noise mode.
    pub const fn supports_low_noise(self) -> bool {
        matches!(
            self,
            Self::Hz32k
                | Self::Hz16k
                | Self::Hz8k
                | Self::Hz4k
                | Self::Hz2k
                | Self::Hz1k
                | Self::Hz500
                | Self::Hz200
                | Self::Hz100
                | Self::Hz50
                | Self::Hz25
                | Self::Hz12_5
        )
    }

    /// Returns true if this ODR is supported in Low Power mode.
    pub const fn supports_low_power(self) -> bool {
        matches!(
            self,
            Self::Hz500
                | Self::Hz200
                | Self::Hz100
                | Self::Hz50
                | Self::Hz25
                | Self::Hz12_5
                | Self::Hz6_25
                | Self::Hz3_125
                | Self::Hz1_5625
        )
    }
}

impl TryFrom<u8> for AccelOdr {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Hz32k),
            2 => Ok(Self::Hz16k),
            3 => Ok(Self::Hz8k),
            4 => Ok(Self::Hz4k),
            5 => Ok(Self::Hz2k),
            6 => Ok(Self::Hz1k),
            7 => Ok(Self::Hz200),
            8 => Ok(Self::Hz100),
            9 => Ok(Self::Hz50),
            10 => Ok(Self::Hz25),
            11 => Ok(Self::Hz12_5),
            12 => Ok(Self::Hz6_25),
            13 => Ok(Self::Hz3_125),
            14 => Ok(Self::Hz1_5625),
            15 => Ok(Self::Hz500),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Accelerometer full-scale range.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum AccelRange {
    /// ±16 g.
    #[default]
    G16 = 0,
    /// ±8 g.
    G8 = 1,
    /// ±4 g.
    G4 = 2,
    /// ±2 g.
    G2 = 3,
}

impl AccelRange {
    /// Full-scale range in g.
    pub const fn full_scale_g(self) -> f32 {
        match self {
            Self::G16 => 16.0,
            Self::G8 => 8.0,
            Self::G4 => 4.0,
            Self::G2 => 2.0,
        }
    }

    /// Sensitivity scale factor in LSB/g.
    pub const fn sensitivity_scale_factor(self) -> f32 {
        match self {
            Self::G16 => 2048.0,
            Self::G8 => 4096.0,
            Self::G4 => 8192.0,
            Self::G2 => 16384.0,
        }
    }
}

impl TryFrom<u8> for AccelRange {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::G16),
            1 => Ok(Self::G8),
            2 => Ok(Self::G4),
            3 => Ok(Self::G2),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Gyroscope output data rate.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum GyroOdr {
    /// 32 kHz.
    Hz32k = 1,
    /// 16 kHz.
    Hz16k = 2,
    /// 8 kHz.
    Hz8k = 3,
    /// 4 kHz.
    Hz4k = 4,
    /// 2 kHz.
    Hz2k = 5,
    /// 1 kHz.
    #[default]
    Hz1k = 6,
    /// 200 Hz.
    Hz200 = 7,
    /// 100 Hz.
    Hz100 = 8,
    /// 50 Hz.
    Hz50 = 9,
    /// 25 Hz.
    Hz25 = 10,
    /// 12.5 Hz.
    Hz12_5 = 11,
    /// 500 Hz.
    Hz500 = 15,
}

impl GyroOdr {
    /// Output data rate in Hz.
    pub const fn as_hz(self) -> f32 {
        match self {
            Self::Hz32k => 32_000.0,
            Self::Hz16k => 16_000.0,
            Self::Hz8k => 8_000.0,
            Self::Hz4k => 4_000.0,
            Self::Hz2k => 2_000.0,
            Self::Hz1k => 1_000.0,
            Self::Hz500 => 500.0,
            Self::Hz200 => 200.0,
            Self::Hz100 => 100.0,
            Self::Hz50 => 50.0,
            Self::Hz25 => 25.0,
            Self::Hz12_5 => 12.5,
        }
    }
}

impl TryFrom<u8> for GyroOdr {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Hz32k),
            2 => Ok(Self::Hz16k),
            3 => Ok(Self::Hz8k),
            4 => Ok(Self::Hz4k),
            5 => Ok(Self::Hz2k),
            6 => Ok(Self::Hz1k),
            7 => Ok(Self::Hz200),
            8 => Ok(Self::Hz100),
            9 => Ok(Self::Hz50),
            10 => Ok(Self::Hz25),
            11 => Ok(Self::Hz12_5),
            15 => Ok(Self::Hz500),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Gyroscope full-scale range.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum GyroRange {
    /// ±2000 °/s.
    #[default]
    Dps2000 = 0,
    /// ±1000 °/s.
    Dps1000 = 1,
    /// ±500 °/s.
    Dps500 = 2,
    /// ±250 °/s.
    Dps250 = 3,
    /// ±125 °/s.
    Dps125 = 4,
    /// ±62.5 °/s.
    Dps62_5 = 5,
    /// ±31.25 °/s.
    Dps31_25 = 6,
    /// ±15.625 °/s.
    Dps15_625 = 7,
}

impl GyroRange {
    /// Full-scale range in degrees per second.
    pub const fn full_scale_dps(self) -> f32 {
        match self {
            Self::Dps2000 => 2000.0,
            Self::Dps1000 => 1000.0,
            Self::Dps500 => 500.0,
            Self::Dps250 => 250.0,
            Self::Dps125 => 125.0,
            Self::Dps62_5 => 62.5,
            Self::Dps31_25 => 31.25,
            Self::Dps15_625 => 15.625,
        }
    }

    /// Sensitivity scale factor in LSB/(°/s).
    pub const fn sensitivity_scale_factor(self) -> f32 {
        match self {
            Self::Dps2000 => 16.4,
            Self::Dps1000 => 32.8,
            Self::Dps500 => 65.5,
            Self::Dps250 => 131.0,
            Self::Dps125 => 262.0,
            Self::Dps62_5 => 524.3,
            Self::Dps31_25 => 1048.6,
            Self::Dps15_625 => 2097.2,
        }
    }
}

impl TryFrom<u8> for GyroRange {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Dps2000),
            1 => Ok(Self::Dps1000),
            2 => Ok(Self::Dps500),
            3 => Ok(Self::Dps250),
            4 => Ok(Self::Dps125),
            5 => Ok(Self::Dps62_5),
            6 => Ok(Self::Dps31_25),
            7 => Ok(Self::Dps15_625),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Gyroscope mode.
///
/// The gyroscope must stay enabled for at least 45 ms. When transitioning
/// from off to any other mode, no register writes must be issued for 200 µs.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum GyroMode {
    /// Gyroscope off.
    #[default]
    Off = 0b00,
    /// Gyroscope standby.
    Standby = 0b01,
    /// Gyroscope low-noise mode.
    LowNoise = 0b11,
}

impl TryFrom<u8> for GyroMode {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0b00 => Ok(Self::Off),
            0b01 => Ok(Self::Standby),
            0b11 => Ok(Self::LowNoise),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Accelerometer mode.
///
/// When transitioning from off to any other mode, no register writes must be
/// issued for 200 µs.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum AccelMode {
    /// Accelerometer off.
    #[default]
    Off = 0b00,
    /// Accelerometer low-power mode.
    LowPower = 0b10,
    /// Accelerometer low-noise mode.
    LowNoise = 0b11,
}

impl TryFrom<u8> for AccelMode {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0b00 | 0b01 => Ok(Self::Off),
            0b10 => Ok(Self::LowPower),
            0b11 => Ok(Self::LowNoise),
            _ => Err(Error::InvalidData),
        }
    }
}

/// FIFO mode.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum FifoMode {
    /// FIFO bypassed.
    #[default]
    Bypass = 0b00,
    /// Stream-to-FIFO mode.
    Stream = 0b01,
    /// STOP-on-FULL mode.
    StopOnFull = 0b10,
}

impl TryFrom<u8> for FifoMode {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0b00 => Ok(Self::Bypass),
            0b01 => Ok(Self::Stream),
            0b10 | 0b11 => Ok(Self::StopOnFull),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Order of a UI low-pass filter.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum FilterOrder {
    /// First order.
    First = 0,
    /// Second order.
    #[default]
    Second = 1,
    /// Third order.
    Third = 2,
}

impl TryFrom<u8> for FilterOrder {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::First),
            1 => Ok(Self::Second),
            2 => Ok(Self::Third),
            _ => Err(Error::InvalidData),
        }
    }
}

/// UI low-pass filter bandwidth.
///
/// In Low Noise mode values 0 to 7 select a bandwidth derived from the ODR.
/// In Low Power mode only `Max400OdrDiv4` (1x averaging) and
/// `Max400OdrDiv20` (16x averaging) are valid.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum UiFilterBandwidth {
    /// Bandwidth = ODR / 2.
    OdrDiv2 = 0,
    /// Bandwidth = max(400 Hz, ODR) / 4.
    #[default]
    Max400OdrDiv4 = 1,
    /// Bandwidth = max(400 Hz, ODR) / 5.
    Max400OdrDiv5 = 2,
    /// Bandwidth = max(400 Hz, ODR) / 8.
    Max400OdrDiv8 = 3,
    /// Bandwidth = max(400 Hz, ODR) / 10.
    Max400OdrDiv10 = 4,
    /// Bandwidth = max(400 Hz, ODR) / 16.
    Max400OdrDiv16 = 5,
    /// Bandwidth = max(400 Hz, ODR) / 20.
    Max400OdrDiv20 = 6,
    /// Bandwidth = max(400 Hz, ODR) / 40.
    Max400OdrDiv40 = 7,
    /// Low-latency decimation at the ODR of the DEC2 filter output.
    LowLatency = 14,
    /// Low-latency decimation with DEC2 running at max(200 Hz, 8 * ODR).
    LowLatencyWide = 15,
}

impl TryFrom<u8> for UiFilterBandwidth {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::OdrDiv2),
            1 => Ok(Self::Max400OdrDiv4),
            2 => Ok(Self::Max400OdrDiv5),
            3 => Ok(Self::Max400OdrDiv8),
            4 => Ok(Self::Max400OdrDiv10),
            5 => Ok(Self::Max400OdrDiv16),
            6 => Ok(Self::Max400OdrDiv20),
            7 => Ok(Self::Max400OdrDiv40),
            14 => Ok(Self::LowLatency),
            15 => Ok(Self::LowLatencyWide),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Temperature sensor DLPF bandwidth.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum TemperatureFilterBandwidth {
    /// 4000 Hz, 0.125 ms latency.
    #[default]
    Hz4000 = 0,
    /// 170 Hz, 1 ms latency.
    Hz170 = 1,
    /// 82 Hz, 2 ms latency.
    Hz82 = 2,
    /// 40 Hz, 4 ms latency.
    Hz40 = 3,
    /// 20 Hz, 8 ms latency.
    Hz20 = 4,
    /// 10 Hz, 16 ms latency.
    Hz10 = 5,
    /// 5 Hz, 32 ms latency.
    Hz5 = 6,
    /// 5 Hz, 32 ms latency.
    Hz5Alt = 7,
}

impl TryFrom<u8> for TemperatureFilterBandwidth {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Hz4000),
            1 => Ok(Self::Hz170),
            2 => Ok(Self::Hz82),
            3 => Ok(Self::Hz40),
            4 => Ok(Self::Hz20),
            5 => Ok(Self::Hz10),
            6 => Ok(Self::Hz5),
            7 => Ok(Self::Hz5Alt),
            _ => Err(Error::InvalidData),
        }
    }
}

/// Sensor configuration applied by [`crate::Icm42688p::configure`].
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Config {
    /// Accelerometer full-scale range.
    pub accel_range: AccelRange,
    /// Gyroscope full-scale range.
    pub gyro_range: GyroRange,
    /// Accelerometer output data rate.
    pub accel_odr: AccelOdr,
    /// Gyroscope output data rate.
    pub gyro_odr: GyroOdr,
    /// Accelerometer mode.
    pub accel_mode: AccelMode,
    /// Gyroscope mode.
    pub gyro_mode: GyroMode,
    /// Enables the temperature sensor.
    pub temperature_enabled: bool,
    /// Accelerometer UI filter bandwidth.
    pub accel_filter: UiFilterBandwidth,
    /// Gyroscope UI filter bandwidth.
    pub gyro_filter: UiFilterBandwidth,
    /// Accelerometer UI filter order.
    pub accel_filter_order: FilterOrder,
    /// Gyroscope UI filter order.
    pub gyro_filter_order: FilterOrder,
    /// Temperature sensor filter bandwidth.
    pub temperature_filter: TemperatureFilterBandwidth,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            accel_range: AccelRange::G16,
            gyro_range: GyroRange::Dps2000,
            accel_odr: AccelOdr::Hz1k,
            gyro_odr: GyroOdr::Hz1k,
            accel_mode: AccelMode::LowNoise,
            gyro_mode: GyroMode::LowNoise,
            temperature_enabled: true,
            accel_filter: UiFilterBandwidth::Max400OdrDiv4,
            gyro_filter: UiFilterBandwidth::Max400OdrDiv4,
            accel_filter_order: FilterOrder::Second,
            gyro_filter_order: FilterOrder::Second,
            temperature_filter: TemperatureFilterBandwidth::Hz4000,
        }
    }
}

impl Config {
    /// Checks that the selected ODR is supported by the selected mode.
    pub fn validate(&self) -> Result<(), Error> {
        match self.accel_mode {
            AccelMode::Off => {}
            AccelMode::LowNoise if !self.accel_odr.supports_low_noise() => {
                return Err(Error::InvalidConfiguration);
            }
            AccelMode::LowPower if !self.accel_odr.supports_low_power() => {
                return Err(Error::InvalidConfiguration);
            }
            AccelMode::LowPower
                if !matches!(
                    self.accel_filter,
                    UiFilterBandwidth::Max400OdrDiv4 | UiFilterBandwidth::Max400OdrDiv20
                ) =>
            {
                return Err(Error::InvalidConfiguration);
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odr_values() {
        assert_eq!(AccelOdr::try_from(15).unwrap(), AccelOdr::Hz500);
        assert_eq!(AccelOdr::try_from(6).unwrap().as_hz(), 1000.0);
        assert!(AccelOdr::try_from(0).is_err());
        assert_eq!(GyroOdr::try_from(11).unwrap(), GyroOdr::Hz12_5);
        assert!(GyroOdr::try_from(12).is_err());
    }

    #[test]
    fn sensitivity() {
        assert_eq!(AccelRange::G2.sensitivity_scale_factor(), 16384.0);
        assert_eq!(GyroRange::Dps250.sensitivity_scale_factor(), 131.0);
    }

    #[test]
    fn mode_validation() {
        let mut config = Config {
            accel_odr: AccelOdr::Hz6_25,
            ..Config::default()
        };
        assert_eq!(config.validate(), Err(Error::InvalidConfiguration));

        config.accel_mode = AccelMode::LowPower;
        assert_eq!(config.validate(), Ok(()));

        config.accel_odr = AccelOdr::Hz32k;
        assert_eq!(config.validate(), Err(Error::InvalidConfiguration));

        config.accel_odr = AccelOdr::Hz100;
        config.accel_filter = UiFilterBandwidth::OdrDiv2;
        assert_eq!(config.validate(), Err(Error::InvalidConfiguration));
        config.accel_filter = UiFilterBandwidth::Max400OdrDiv20;
        assert_eq!(config.validate(), Ok(()));
    }
}
