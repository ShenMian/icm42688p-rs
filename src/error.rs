use core::fmt;

/// Driver error.
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Error {
    /// Failed to drive the chip-select pin.
    Pin,
    /// SPI transfer failed.
    Spi,
    /// The device did not report the ICM-42688-P device ID.
    InvalidDeviceId,
    /// The register does not support the requested operation.
    InvalidRegister,
    /// The requested configuration cannot be represented by the device.
    InvalidConfiguration,
    /// The data returned from the sensor is invalid.
    InvalidData,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pin => f.write_str("chip-select pin operation failed"),
            Self::Spi => f.write_str("SPI transfer failed"),
            Self::InvalidDeviceId => f.write_str("unexpected device ID"),
            Self::InvalidRegister => f.write_str("invalid register operation"),
            Self::InvalidConfiguration => f.write_str("invalid configuration"),
            Self::InvalidData => f.write_str("invalid data received from the sensor"),
        }
    }
}

impl core::error::Error for Error {}
