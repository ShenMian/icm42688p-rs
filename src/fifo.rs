use crate::{AccelRange, Error, FifoMode, GyroRange, TEMPERATURE_OFFSET, TEMPERATURE_SENSITIVITY};

/// FIFO empty flag in a packet header.
pub const FIFO_HEADER_EMPTY: u8 = 1 << 7;

/// Maximum size of a FIFO packet in bytes.
pub const MAX_FIFO_PACKET_SIZE: usize = 20;

/// Sensitivity of accelerometer samples in a 20-bit FIFO packet, in LSB/g.
const HIRES_ACCEL_SENSITIVITY: f32 = 8192.0;

/// Sensitivity of gyroscope samples in a 20-bit FIFO packet, in LSB/(°/s).
const HIRES_GYRO_SENSITIVITY: f32 = 131.0;

const FIFO_TEMPERATURE_8_BIT_SENSITIVITY: f32 = 2.07;

/// Parsed FIFO packet header.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct FifoHeader(u8);

/// Timestamp or FSYNC information carried by a FIFO packet.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub enum FifoTimestamp {
    /// No timestamp or FSYNC information.
    #[default]
    None,
    /// Reserved encoding.
    Reserved,
    /// ODR timestamp.
    Odr,
    /// FSYNC time.
    Fsync,
}

impl From<u8> for FifoHeader {
    fn from(byte: u8) -> Self {
        Self(byte)
    }
}

impl From<FifoHeader> for u8 {
    fn from(header: FifoHeader) -> Self {
        header.0
    }
}

impl FifoHeader {
    /// Returns true if the FIFO is empty.
    pub const fn is_empty(&self) -> bool {
        self.0 & FIFO_HEADER_EMPTY != 0
    }

    /// Returns true if the packet contains an accelerometer sample.
    pub const fn contains_accel(&self) -> bool {
        self.0 & (1 << 6) != 0
    }

    /// Returns true if the packet contains a gyroscope sample.
    pub const fn contains_gyro(&self) -> bool {
        self.0 & (1 << 5) != 0
    }

    /// Returns true if the packet contains a 20-bit sample.
    pub const fn is_high_resolution(&self) -> bool {
        self.0 & (1 << 4) != 0
    }

    /// Timestamp or FSYNC information carried by the packet.
    pub const fn timestamp(&self) -> FifoTimestamp {
        match (self.0 >> 2) & 0b11 {
            0b00 => FifoTimestamp::None,
            0b01 => FifoTimestamp::Reserved,
            0b10 => FifoTimestamp::Odr,
            0b11 => FifoTimestamp::Fsync,
            _ => unreachable!(),
        }
    }

    /// Returns true if the accelerometer ODR changed since the previous packet.
    pub const fn accel_odr_changed(&self) -> bool {
        self.0 & (1 << 1) != 0
    }

    /// Returns true if the gyroscope ODR changed since the previous packet.
    pub const fn gyro_odr_changed(&self) -> bool {
        self.0 & 1 != 0
    }

    /// Total packet length in bytes, including the header.
    pub const fn packet_len(&self) -> usize {
        if self.is_high_resolution() {
            MAX_FIFO_PACKET_SIZE
        } else if self.contains_accel() && self.contains_gyro() {
            16
        } else if self.contains_accel() || self.contains_gyro() {
            8
        } else {
            1
        }
    }
}

/// Decoded FIFO packet.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct FifoPacket {
    header: FifoHeader,
    accel: Option<[i32; 3]>,
    gyro: Option<[i32; 3]>,
    temperature: i16,
    temperature_is_16_bit: bool,
    timestamp: Option<u16>,
}

impl FifoPacket {
    /// Parses a FIFO packet from a byte buffer.
    ///
    /// The buffer must start with the packet header and contain the complete
    /// packet. Extra bytes are ignored.
    pub fn parse(buffer: &[u8]) -> Result<Self, Error> {
        let header = FifoHeader::from(*buffer.first().ok_or(Error::InvalidData)?);
        if header.is_empty() {
            return Err(Error::InvalidData);
        }

        let len = header.packet_len();
        if buffer.len() < len || len == 1 {
            return Err(Error::InvalidData);
        }
        if header.is_high_resolution() && (!header.contains_accel() || !header.contains_gyro()) {
            return Err(Error::InvalidData);
        }
        let buffer = &buffer[..len];

        let mut accel = None;
        let mut gyro = None;
        let temperature;
        let mut temperature_is_16_bit = false;
        let mut timestamp = None;

        if header.is_high_resolution() {
            let extension = &buffer[17..20];
            accel = Some([
                sign_extend_20(
                    (read_i16(&buffer[1..3]) as i32) << 4 | i32::from(extension[0] >> 4),
                ),
                sign_extend_20(
                    (read_i16(&buffer[3..5]) as i32) << 4 | i32::from(extension[1] >> 4),
                ),
                sign_extend_20(
                    (read_i16(&buffer[5..7]) as i32) << 4 | i32::from(extension[2] >> 4),
                ),
            ]);
            gyro = Some([
                sign_extend_20(
                    (read_i16(&buffer[7..9]) as i32) << 4 | i32::from(extension[0] & 0x0F),
                ),
                sign_extend_20(
                    (read_i16(&buffer[9..11]) as i32) << 4 | i32::from(extension[1] & 0x0F),
                ),
                sign_extend_20(
                    (read_i16(&buffer[11..13]) as i32) << 4 | i32::from(extension[2] & 0x0F),
                ),
            ]);
            temperature = read_i16(&buffer[13..15]);
            temperature_is_16_bit = true;
            if !matches!(header.timestamp(), FifoTimestamp::None) {
                timestamp = Some(read_u16(&buffer[15..17]));
            }
        } else {
            let mut index = 1;
            if header.contains_accel() {
                accel = Some([
                    i32::from(read_i16(&buffer[index..index + 2])),
                    i32::from(read_i16(&buffer[index + 2..index + 4])),
                    i32::from(read_i16(&buffer[index + 4..index + 6])),
                ]);
                index += 6;
            }
            if header.contains_gyro() {
                gyro = Some([
                    i32::from(read_i16(&buffer[index..index + 2])),
                    i32::from(read_i16(&buffer[index + 2..index + 4])),
                    i32::from(read_i16(&buffer[index + 4..index + 6])),
                ]);
                index += 6;
            }
            temperature = i16::from(buffer[index] as i8);
            if header.contains_accel()
                && header.contains_gyro()
                && !matches!(header.timestamp(), FifoTimestamp::None)
            {
                timestamp = Some(read_u16(&buffer[index + 1..index + 3]));
            }
        }

        Ok(Self {
            header,
            accel,
            gyro,
            temperature,
            temperature_is_16_bit,
            timestamp,
        })
    }

    /// Packet header.
    pub const fn header(&self) -> FifoHeader {
        self.header
    }

    /// Raw accelerometer sample.
    ///
    /// 16-bit packets return sign-extended 16-bit values; 20-bit packets
    /// return sign-extended 20-bit values.
    pub const fn acceleration_raw(&self) -> Option<[i32; 3]> {
        self.accel
    }

    /// Raw gyroscope sample.
    ///
    /// 16-bit packets return sign-extended 16-bit values; 20-bit packets
    /// return sign-extended 20-bit values.
    pub const fn angular_velocity_raw(&self) -> Option<[i32; 3]> {
        self.gyro
    }

    /// Accelerometer sample in g.
    ///
    /// High-resolution packets always use the fixed ±16 g scale.
    pub fn acceleration_g(&self, range: AccelRange) -> Option<[f32; 3]> {
        let factor = if self.header.is_high_resolution() {
            HIRES_ACCEL_SENSITIVITY
        } else {
            range.sensitivity_scale_factor()
        };
        self.accel
            .map(|sample| sample.map(|value| value as f32 / factor))
    }

    /// Gyroscope sample in degrees per second.
    ///
    /// High-resolution packets always use the fixed ±2000 °/s scale.
    pub fn angular_velocity_dps(&self, range: GyroRange) -> Option<[f32; 3]> {
        let factor = if self.header.is_high_resolution() {
            HIRES_GYRO_SENSITIVITY
        } else {
            range.sensitivity_scale_factor()
        };
        self.gyro
            .map(|sample| sample.map(|value| value as f32 / factor))
    }

    /// Raw temperature sample.
    ///
    /// 16-bit packets store a 16-bit sample, while 8-bit packets store a
    /// sign-extended 8-bit sample. The field is present in every packet; use
    /// [`FifoConfig::temperature_enabled`] to enable temperature data.
    pub const fn temperature_raw(&self) -> i16 {
        self.temperature
    }

    /// Returns true if the packet contains a 16-bit temperature sample.
    pub const fn is_temperature_16_bit(&self) -> bool {
        self.temperature_is_16_bit
    }

    /// Temperature in degrees Celsius.
    pub fn temperature_celsius(&self) -> f32 {
        let factor = if self.temperature_is_16_bit {
            TEMPERATURE_SENSITIVITY
        } else {
            FIFO_TEMPERATURE_8_BIT_SENSITIVITY
        };
        self.temperature as f32 / factor + TEMPERATURE_OFFSET
    }

    /// Timestamp or FSYNC time carried by the packet.
    pub const fn timestamp(&self) -> Option<u16> {
        self.timestamp
    }
}

/// FIFO configuration.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct FifoConfig {
    /// FIFO mode.
    pub mode: FifoMode,
    /// Watermark in bytes or records, depending on `count_records`.
    pub watermark: u16,
    /// Enables accelerometer packets.
    pub accel_enabled: bool,
    /// Enables gyroscope packets.
    pub gyro_enabled: bool,
    /// Enables temperature data.
    pub temperature_enabled: bool,
    /// Enables 20-bit packets.
    pub high_resolution: bool,
    /// Enables FSYNC time in packets.
    pub timestamp_fsync: bool,
    /// Triggers the watermark interrupt on every ODR.
    pub watermark_on_odr: bool,
    /// Allows partial FIFO reads that resume from the last read point.
    pub resume_partial_read: bool,
    /// Copies the last valid sample instead of inserting an invalid code.
    pub hold_last_data: bool,
    /// Reports FIFO count in records instead of bytes.
    pub count_records: bool,
}

impl Default for FifoConfig {
    fn default() -> Self {
        Self {
            mode: FifoMode::Bypass,
            watermark: 0,
            accel_enabled: false,
            gyro_enabled: false,
            temperature_enabled: false,
            high_resolution: false,
            timestamp_fsync: false,
            watermark_on_odr: false,
            resume_partial_read: false,
            hold_last_data: false,
            count_records: false,
        }
    }
}

/// FIFO fill level in the unit selected by the FIFO configuration.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum FifoCount {
    /// Number of bytes in the FIFO.
    Bytes(u16),
    /// Number of records in the FIFO.
    Records(u16),
}

impl FifoCount {
    /// Raw count value, without the unit.
    pub const fn value(&self) -> u16 {
        match self {
            Self::Bytes(value) | Self::Records(value) => *value,
        }
    }
}

const fn read_u16(bytes: &[u8]) -> u16 {
    u16::from_be_bytes([bytes[0], bytes[1]])
}

const fn read_i16(bytes: &[u8]) -> i16 {
    i16::from_be_bytes([bytes[0], bytes[1]])
}

const fn sign_extend_20(value: i32) -> i32 {
    (value << 12) >> 12
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_fields() {
        let header = FifoHeader::from(0b0110_1000);
        assert!(!header.is_empty());
        assert!(header.contains_accel());
        assert!(header.contains_gyro());
        assert!(!header.is_high_resolution());
        assert_eq!(header.timestamp(), FifoTimestamp::Odr);
        assert_eq!(header.packet_len(), 16);

        let empty = FifoHeader::from(0x80);
        assert!(empty.is_empty());
        assert_eq!(empty.packet_len(), 1);
    }

    #[test]
    fn parse_16_bit_packet() {
        let packet = [
            0b0110_1000,
            0x01,
            0x02,
            0x03,
            0x04,
            0x05,
            0x06,
            0x07,
            0x08,
            0x09,
            0x0A,
            0x0B,
            0x0C,
            0x0D,
            0x0E,
            0x0F,
        ];
        let parsed = FifoPacket::parse(&packet).unwrap();
        assert_eq!(parsed.acceleration_raw(), Some([0x0102, 0x0304, 0x0506]));
        assert_eq!(
            parsed.angular_velocity_raw(),
            Some([0x0708, 0x090A, 0x0B0C])
        );
        assert_eq!(parsed.timestamp(), Some(0x0E0F));
        assert!(parsed.temperature_celsius() > 25.0);
    }

    #[test]
    fn parse_accel_only_packet() {
        let packet = [0b0100_0000, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x0D];
        let parsed = FifoPacket::parse(&packet).unwrap();
        assert_eq!(parsed.acceleration_raw(), Some([0x0102, 0x0304, 0x0506]));
        assert_eq!(parsed.angular_velocity_raw(), None);
        assert_eq!(parsed.timestamp(), None);
        assert!((parsed.temperature_celsius() - (13.0 / 2.07 + 25.0)).abs() < 0.001);
    }

    #[test]
    fn parse_gyro_only_packet() {
        let packet = [0b0010_0000, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0xF0];
        let parsed = FifoPacket::parse(&packet).unwrap();
        assert_eq!(parsed.acceleration_raw(), None);
        assert_eq!(
            parsed.angular_velocity_raw(),
            Some([0x0102, 0x0304, 0x0506])
        );
        assert_eq!(parsed.timestamp(), None);
        assert!((parsed.temperature_celsius() - (-16.0 / 2.07 + 25.0)).abs() < 0.001);
    }

    #[test]
    fn parse_20_bit_packet() {
        let packet = [
            0b0111_1000,
            0x12,
            0x34,
            0x00,
            0x10,
            0xFF,
            0xFE,
            0x0A,
            0xBC,
            0x00,
            0x20,
            0xFF,
            0xFC,
            0x0B,
            0xB8,
            0x12,
            0x34,
            0x5A,
            0x3B,
            0xC7,
        ];
        let parsed = FifoPacket::parse(&packet).unwrap();
        assert_eq!(parsed.acceleration_raw(), Some([0x12345, 0x00103, -20]));
        assert_eq!(parsed.angular_velocity_raw(), Some([0x0ABCA, 0x0020B, -57]));
        assert_eq!(parsed.timestamp(), Some(0x1234));
        assert!((parsed.temperature_celsius() - (3000.0 / 132.48 + 25.0)).abs() < 0.001);
        assert!(
            (parsed.acceleration_g(AccelRange::G2).unwrap()[0] - 0x12345 as f32 / 8192.0).abs()
                < 0.001
        );
        assert!(
            (parsed.angular_velocity_dps(GyroRange::Dps250).unwrap()[0] - 0x0ABCA as f32 / 131.0)
                .abs()
                < 0.001
        );
    }

    #[test]
    fn reject_empty_packet() {
        assert_eq!(FifoPacket::parse(&[0x80]), Err(Error::InvalidData));
        assert_eq!(FifoPacket::parse(&[]), Err(Error::InvalidData));
        assert_eq!(FifoPacket::parse(&[0x68, 0x00]), Err(Error::InvalidData));
    }
}
