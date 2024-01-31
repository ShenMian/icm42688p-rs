//! An SPI embedded-hal driver for ICM-42688-P.
//!
//! The driver uses [`embedded_hal::spi::SpiBus`] for the bus and a separate
//! [`embedded_hal::digital::OutputPin`] for chip select. The SPI bus must be
//! configured for mode 0 or mode 3 (the device default), MSB first.
//!
//! # Orientation of axes
//!
//! ```text
//! +Z
//! ^   +Y head
//! | 7
//! |/
//! +-------> +X
//! ```
//!
//! # Example
//!
//! ```ignore
//! use icm42688p::{Config, Icm42688p};
//!
//! let mut imu = Icm42688p::new(spi, chip_select, delay)?;
//! imu.reset()?;
//! imu.configure(Config::default())?;
//!
//! let [x, y, z] = imu.acceleration_g()?;
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use embedded_hal::{delay::DelayNs, digital::OutputPin, spi::SpiBus};

mod config;
mod error;
mod fifo;
mod interrupt;

/// Low-level register definitions.
pub mod register;

pub use config::{
    AccelMode, AccelOdr, AccelRange, Config, FifoMode, FilterOrder, GyroMode, GyroOdr, GyroRange,
    TemperatureFilterBandwidth, UiFilterBandwidth,
};
pub use error::Error;
pub use fifo::{
    FifoConfig, FifoCount, FifoHeader, FifoPacket, FifoTimestamp, FIFO_HEADER_EMPTY,
    MAX_FIFO_PACKET_SIZE,
};
pub use interrupt::{
    ApexInterruptStatus, InterruptDrive, InterruptMode, InterruptPin, InterruptPinConfig,
    InterruptPolarity, InterruptPulseDuration, InterruptSources, InterruptStatus,
    MotionInterruptSources, MotionInterruptStatus,
};
use register::fields;
use register::*;

const ICM42688P_DEVICE_ID: u8 = 0x47;
const REG_BANK_SEL_ADDRESS: u8 = 0x76;

const SPI_WRITE_OPERATION: u8 = 0b0000_0000;
const SPI_READ_OPERATION: u8 = 0b1000_0000;

pub(crate) const TEMPERATURE_SENSITIVITY: f32 = 132.48;
pub(crate) const TEMPERATURE_OFFSET: f32 = 25.0;

/// Raw sensor data read from the device.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct SensorData {
    /// Accelerometer X, Y and Z axis samples in LSB.
    pub acceleration_raw: [i16; 3],
    /// Gyroscope X, Y and Z axis samples in LSB.
    pub angular_velocity_raw: [i16; 3],
    /// Temperature sample in LSB.
    pub temperature_raw: i16,
}

impl SensorData {
    /// Accelerometer samples in g.
    pub fn acceleration_g(&self, range: AccelRange) -> [f32; 3] {
        let factor = range.sensitivity_scale_factor();
        self.acceleration_raw.map(|value| value as f32 / factor)
    }

    /// Gyroscope samples in degrees per second.
    pub fn angular_velocity_dps(&self, range: GyroRange) -> [f32; 3] {
        let factor = range.sensitivity_scale_factor();
        self.angular_velocity_raw.map(|value| value as f32 / factor)
    }

    /// Gyroscope samples in radians per second.
    pub fn angular_velocity_rad_per_sec(&self, range: GyroRange) -> [f32; 3] {
        let factor = core::f32::consts::PI / 180.0;
        self.angular_velocity_dps(range).map(|value| value * factor)
    }

    /// Temperature in degrees Celsius.
    pub fn temperature_celsius(&self) -> f32 {
        self.temperature_raw as f32 / TEMPERATURE_SENSITIVITY + TEMPERATURE_OFFSET
    }
}

/// ICM-42688-P driver.
///
/// Host interface limits:
/// - I3C: maximum 12.5 MHz.
/// - I2C: maximum 1 MHz.
/// - SPI: maximum 24 MHz.
pub struct Icm42688p<Spi, Cs, D> {
    spi: Spi,
    cs: Cs,
    delay: D,
    bank: Bank,
}

impl<Spi, Cs, D> Icm42688p<Spi, Cs, D>
where
    Spi: SpiBus<u8>,
    Cs: OutputPin,
    D: DelayNs,
{
    /// Creates a driver and verifies the device ID.
    ///
    /// The device is left in its current state. Call [`Self::reset`] and
    /// [`Self::configure`] to start from a known configuration.
    pub fn new(spi: Spi, cs: Cs, delay: D) -> Result<Self, Error> {
        let mut instance = Self {
            spi,
            cs,
            delay,
            bank: Bank::Zero,
        };
        instance.unselect_chip()?;
        // REG_BANK_SEL is accessible from every bank, so this recovers from a
        // warm reset that left the device in another bank.
        instance.write_raw_burst(REG_BANK_SEL_ADDRESS, &[Bank::Zero.as_u8()])?;
        if instance.device_id()? != ICM42688P_DEVICE_ID {
            return Err(Error::InvalidDeviceId);
        }
        Ok(instance)
    }

    /// Creates a driver, performs a soft reset and applies `config`.
    pub fn with_config(spi: Spi, cs: Cs, delay: D, config: Config) -> Result<Self, Error> {
        let mut instance = Self::new(spi, cs, delay)?;
        instance.reset()?;
        instance.configure(config)?;
        Ok(instance)
    }

    /// Releases the SPI bus, chip-select pin and delay provider.
    pub fn release(self) -> (Spi, Cs, D) {
        (self.spi, self.cs, self.delay)
    }

    /// Performs a soft reset and waits for the device to become ready.
    ///
    /// All registers return to their reset values and both sensors are off.
    pub fn reset(&mut self) -> Result<(), Error> {
        self.write_register(
            &Bank0::DeviceConfig,
            fields::DeviceConfig::SOFT_RESET_CONFIG.shifted_mask(),
        )?;
        self.delay.delay_ms(1);
        self.bank = Bank::Zero;
        if self.device_id()? != ICM42688P_DEVICE_ID {
            return Err(Error::InvalidDeviceId);
        }
        Ok(())
    }

    /// Reads the `WHO_AM_I` register.
    pub fn device_id(&mut self) -> Result<u8, Error> {
        self.read_register(&Bank0::WhoAmI)
    }

    /// Applies a complete sensor configuration.
    ///
    /// Sensors are switched off while the configuration registers are
    /// modified and switched on afterwards.
    pub fn configure(&mut self, config: Config) -> Result<(), Error> {
        config.validate()?;

        self.set_accel_mode(AccelMode::Off)?;
        self.set_gyro_mode(GyroMode::Off)?;

        self.set_accel_range(config.accel_range)?;
        self.set_gyro_range(config.gyro_range)?;
        self.set_accel_odr(config.accel_odr)?;
        self.set_gyro_odr(config.gyro_odr)?;
        self.set_temperature_enabled(config.temperature_enabled)?;
        self.set_accel_ui_filter(config.accel_filter, config.accel_filter_order)?;
        self.set_gyro_ui_filter(config.gyro_filter, config.gyro_filter_order)?;
        self.set_temperature_filter(config.temperature_filter)?;

        self.set_gyro_mode(config.gyro_mode)?;
        self.set_accel_mode(config.accel_mode)
    }

    /// Reads acceleration, angular velocity and temperature in one burst.
    pub fn read_sensor_data(&mut self) -> Result<SensorData, Error> {
        let mut buffer = [0u8; 14];
        self.read_registers(&Bank0::TempData1, &mut buffer)?;
        Ok(SensorData {
            temperature_raw: i16::from_be_bytes([buffer[0], buffer[1]]),
            acceleration_raw: [
                i16::from_be_bytes([buffer[2], buffer[3]]),
                i16::from_be_bytes([buffer[4], buffer[5]]),
                i16::from_be_bytes([buffer[6], buffer[7]]),
            ],
            angular_velocity_raw: [
                i16::from_be_bytes([buffer[8], buffer[9]]),
                i16::from_be_bytes([buffer[10], buffer[11]]),
                i16::from_be_bytes([buffer[12], buffer[13]]),
            ],
        })
    }

    /// Reads the raw accelerometer samples.
    pub fn acceleration_raw(&mut self) -> Result<[i16; 3], Error> {
        let mut buffer = [0u8; 6];
        self.read_registers(&Bank0::AccelDataX1, &mut buffer)?;
        Ok([
            i16::from_be_bytes([buffer[0], buffer[1]]),
            i16::from_be_bytes([buffer[2], buffer[3]]),
            i16::from_be_bytes([buffer[4], buffer[5]]),
        ])
    }

    /// Reads the raw gyroscope samples.
    pub fn angular_velocity_raw(&mut self) -> Result<[i16; 3], Error> {
        let mut buffer = [0u8; 6];
        self.read_registers(&Bank0::GyroDataX1, &mut buffer)?;
        Ok([
            i16::from_be_bytes([buffer[0], buffer[1]]),
            i16::from_be_bytes([buffer[2], buffer[3]]),
            i16::from_be_bytes([buffer[4], buffer[5]]),
        ])
    }

    /// Reads the raw temperature sample.
    pub fn temperature_raw(&mut self) -> Result<i16, Error> {
        let mut buffer = [0u8; 2];
        self.read_registers(&Bank0::TempData1, &mut buffer)?;
        Ok(i16::from_be_bytes(buffer))
    }

    /// Returns acceleration in g.
    pub fn acceleration_g(&mut self) -> Result<[f32; 3], Error> {
        let [x, y, z] = self.acceleration_raw()?;
        let factor = self.accel_range()?.sensitivity_scale_factor();
        Ok([x as f32 / factor, y as f32 / factor, z as f32 / factor])
    }

    /// Returns angular velocity in degrees per second.
    pub fn angular_velocity_dps(&mut self) -> Result<[f32; 3], Error> {
        let [x, y, z] = self.angular_velocity_raw()?;
        let factor = self.gyro_range()?.sensitivity_scale_factor();
        Ok([x as f32 / factor, y as f32 / factor, z as f32 / factor])
    }

    /// Returns angular velocity in radians per second.
    pub fn angular_velocity_rad_per_sec(&mut self) -> Result<[f32; 3], Error> {
        let [x, y, z] = self.angular_velocity_dps()?;
        let factor = core::f32::consts::PI / 180.0;
        Ok([x * factor, y * factor, z * factor])
    }

    /// Returns the temperature in degrees Celsius.
    pub fn temperature_celsius(&mut self) -> Result<f32, Error> {
        Ok(self.temperature_raw()? as f32 / TEMPERATURE_SENSITIVITY + TEMPERATURE_OFFSET)
    }

    /// Returns the temperature in degrees Fahrenheit.
    pub fn temperature_fahrenheit(&mut self) -> Result<f32, Error> {
        Ok(self.temperature_celsius()? * 1.8 + 32.0)
    }

    /// Sets the accelerometer full-scale range.
    pub fn set_accel_range(&mut self, range: AccelRange) -> Result<(), Error> {
        self.update_register(
            &Bank0::AccelConfig0,
            fields::AccelConfig0::FS_SEL,
            range as u8,
        )
    }

    /// Returns the accelerometer full-scale range.
    pub fn accel_range(&mut self) -> Result<AccelRange, Error> {
        AccelRange::try_from(
            fields::AccelConfig0::FS_SEL.extract(self.read_register(&Bank0::AccelConfig0)?),
        )
    }

    /// Sets the accelerometer output data rate.
    pub fn set_accel_odr(&mut self, odr: AccelOdr) -> Result<(), Error> {
        match self.accel_mode()? {
            AccelMode::Off => {}
            AccelMode::LowNoise if !odr.supports_low_noise() => {
                return Err(Error::InvalidConfiguration);
            }
            AccelMode::LowPower if !odr.supports_low_power() => {
                return Err(Error::InvalidConfiguration);
            }
            _ => {}
        }
        self.update_register(&Bank0::AccelConfig0, fields::AccelConfig0::ODR, odr as u8)
    }

    /// Returns the accelerometer output data rate.
    pub fn accel_odr(&mut self) -> Result<AccelOdr, Error> {
        AccelOdr::try_from(
            fields::AccelConfig0::ODR.extract(self.read_register(&Bank0::AccelConfig0)?),
        )
    }

    /// Sets the gyroscope full-scale range.
    pub fn set_gyro_range(&mut self, range: GyroRange) -> Result<(), Error> {
        self.update_register(
            &Bank0::GyroConfig0,
            fields::GyroConfig0::FS_SEL,
            range as u8,
        )
    }

    /// Returns the gyroscope full-scale range.
    pub fn gyro_range(&mut self) -> Result<GyroRange, Error> {
        GyroRange::try_from(
            fields::GyroConfig0::FS_SEL.extract(self.read_register(&Bank0::GyroConfig0)?),
        )
    }

    /// Sets the gyroscope output data rate.
    pub fn set_gyro_odr(&mut self, odr: GyroOdr) -> Result<(), Error> {
        self.update_register(&Bank0::GyroConfig0, fields::GyroConfig0::ODR, odr as u8)
    }

    /// Returns the gyroscope output data rate.
    pub fn gyro_odr(&mut self) -> Result<GyroOdr, Error> {
        GyroOdr::try_from(
            fields::GyroConfig0::ODR.extract(self.read_register(&Bank0::GyroConfig0)?),
        )
    }

    /// Sets the accelerometer mode.
    pub fn set_accel_mode(&mut self, mode: AccelMode) -> Result<(), Error> {
        if mode != AccelMode::Off {
            let odr = self.accel_odr()?;
            let supported = match mode {
                AccelMode::LowNoise => odr.supports_low_noise(),
                AccelMode::LowPower => odr.supports_low_power(),
                AccelMode::Off => true,
            };
            if !supported {
                return Err(Error::InvalidConfiguration);
            }
        }

        let mut value = self.read_register(&Bank0::PwrMgmt0)?;
        let previous = AccelMode::try_from(fields::PwrMgmt0::ACCEL_MODE.extract(value))?;
        value = fields::PwrMgmt0::ACCEL_MODE.insert(value, mode as u8);
        self.write_register(&Bank0::PwrMgmt0, value)?;
        if previous == AccelMode::Off && mode != AccelMode::Off {
            self.delay.delay_us(200);
        }
        Ok(())
    }

    /// Returns the accelerometer mode.
    pub fn accel_mode(&mut self) -> Result<AccelMode, Error> {
        AccelMode::try_from(
            fields::PwrMgmt0::ACCEL_MODE.extract(self.read_register(&Bank0::PwrMgmt0)?),
        )
    }

    /// Sets the gyroscope mode.
    pub fn set_gyro_mode(&mut self, mode: GyroMode) -> Result<(), Error> {
        let mut value = self.read_register(&Bank0::PwrMgmt0)?;
        let previous = GyroMode::try_from(fields::PwrMgmt0::GYRO_MODE.extract(value))?;
        value = fields::PwrMgmt0::GYRO_MODE.insert(value, mode as u8);
        self.write_register(&Bank0::PwrMgmt0, value)?;
        if previous == GyroMode::Off && mode != GyroMode::Off {
            self.delay.delay_us(200);
        }
        Ok(())
    }

    /// Returns the gyroscope mode.
    pub fn gyro_mode(&mut self) -> Result<GyroMode, Error> {
        GyroMode::try_from(
            fields::PwrMgmt0::GYRO_MODE.extract(self.read_register(&Bank0::PwrMgmt0)?),
        )
    }

    /// Enables or disables the temperature sensor.
    pub fn set_temperature_enabled(&mut self, enabled: bool) -> Result<(), Error> {
        self.update_register(
            &Bank0::PwrMgmt0,
            fields::PwrMgmt0::TEMP_DIS,
            u8::from(!enabled),
        )
    }

    /// Returns true if the temperature sensor is enabled.
    pub fn temperature_enabled(&mut self) -> Result<bool, Error> {
        Ok(fields::PwrMgmt0::TEMP_DIS.extract(self.read_register(&Bank0::PwrMgmt0)?) == 0)
    }

    /// Sets the accelerometer UI filter.
    ///
    /// Both sensors must be off while filter registers are changed.
    pub fn set_accel_ui_filter(
        &mut self,
        bandwidth: UiFilterBandwidth,
        order: FilterOrder,
    ) -> Result<(), Error> {
        self.ensure_sensors_off()?;
        self.update_register(
            &Bank0::GyroAccelConfig0,
            fields::GyroAccelConfig0::ACCEL_UI_FILT_BW,
            bandwidth as u8,
        )?;
        self.update_register(
            &Bank0::AccelConfig1,
            fields::AccelConfig1::ACCEL_UI_FILT_ORD,
            order as u8,
        )
    }

    /// Sets the gyroscope UI filter.
    ///
    /// Both sensors must be off while filter registers are changed.
    pub fn set_gyro_ui_filter(
        &mut self,
        bandwidth: UiFilterBandwidth,
        order: FilterOrder,
    ) -> Result<(), Error> {
        self.ensure_sensors_off()?;
        self.update_register(
            &Bank0::GyroAccelConfig0,
            fields::GyroAccelConfig0::GYRO_UI_FILT_BW,
            bandwidth as u8,
        )?;
        self.update_register(
            &Bank0::GyroConfig1,
            fields::GyroConfig1::GYRO_UI_FILT_ORD,
            order as u8,
        )
    }

    /// Sets the temperature sensor filter bandwidth.
    ///
    /// Both sensors must be off while filter registers are changed.
    pub fn set_temperature_filter(
        &mut self,
        bandwidth: TemperatureFilterBandwidth,
    ) -> Result<(), Error> {
        self.ensure_sensors_off()?;
        self.update_register(
            &Bank0::GyroConfig1,
            fields::GyroConfig1::TEMP_FILT_BW,
            bandwidth as u8,
        )
    }

    /// Sets the FIFO mode.
    pub fn set_fifo_mode(&mut self, mode: FifoMode) -> Result<(), Error> {
        self.update_register(
            &Bank0::FifoConfig,
            fields::FifoConfig::FIFO_MODE,
            mode as u8,
        )
    }

    /// Returns the FIFO mode.
    pub fn fifo_mode(&mut self) -> Result<FifoMode, Error> {
        FifoMode::try_from(
            fields::FifoConfig::FIFO_MODE.extract(self.read_register(&Bank0::FifoConfig)?),
        )
    }

    /// Applies a FIFO configuration.
    pub fn set_fifo_config(&mut self, config: FifoConfig) -> Result<(), Error> {
        if config.watermark > 0x0FFF {
            return Err(Error::InvalidConfiguration);
        }

        let mut value = 0u8;
        value = fields::FifoConfig1::ACCEL_EN.insert(value, u8::from(config.accel_enabled));
        value = fields::FifoConfig1::GYRO_EN.insert(value, u8::from(config.gyro_enabled));
        value = fields::FifoConfig1::TEMP_EN.insert(value, u8::from(config.temperature_enabled));
        value = fields::FifoConfig1::HIRES_EN.insert(value, u8::from(config.high_resolution));
        value = fields::FifoConfig1::TMST_FSYNC_EN.insert(value, u8::from(config.timestamp_fsync));
        value = fields::FifoConfig1::WM_GT_TH.insert(value, u8::from(config.watermark_on_odr));
        value = fields::FifoConfig1::RESUME_PARTIAL_RD
            .insert(value, u8::from(config.resume_partial_read));
        self.write_register(&Bank0::FifoConfig1, value)?;

        self.write_register(&Bank0::FifoConfig2, config.watermark as u8)?;
        self.update_register(
            &Bank0::FifoConfig3,
            fields::FifoConfig3::FIFO_WM_HIGH,
            (config.watermark >> 8) as u8,
        )?;

        self.update_register(
            &Bank0::IntfConfig0,
            fields::IntfConfig0::FIFO_HOLD_LAST_DATA_EN,
            u8::from(config.hold_last_data),
        )?;
        self.update_register(
            &Bank0::IntfConfig0,
            fields::IntfConfig0::FIFO_COUNT_REC,
            u8::from(config.count_records),
        )?;

        self.set_fifo_mode(config.mode)
    }

    /// Returns the current FIFO configuration.
    pub fn fifo_config(&mut self) -> Result<FifoConfig, Error> {
        let mode = FifoMode::try_from(
            fields::FifoConfig::FIFO_MODE.extract(self.read_register(&Bank0::FifoConfig)?),
        )?;
        let value = self.read_register(&Bank0::FifoConfig1)?;
        let watermark = u16::from(self.read_register(&Bank0::FifoConfig2)?)
            | (u16::from(
                fields::FifoConfig3::FIFO_WM_HIGH.extract(self.read_register(&Bank0::FifoConfig3)?),
            ) << 8);
        let intf_config0 = self.read_register(&Bank0::IntfConfig0)?;

        Ok(FifoConfig {
            mode,
            watermark,
            accel_enabled: fields::FifoConfig1::ACCEL_EN.extract(value) != 0,
            gyro_enabled: fields::FifoConfig1::GYRO_EN.extract(value) != 0,
            temperature_enabled: fields::FifoConfig1::TEMP_EN.extract(value) != 0,
            high_resolution: fields::FifoConfig1::HIRES_EN.extract(value) != 0,
            timestamp_fsync: fields::FifoConfig1::TMST_FSYNC_EN.extract(value) != 0,
            watermark_on_odr: fields::FifoConfig1::WM_GT_TH.extract(value) != 0,
            resume_partial_read: fields::FifoConfig1::RESUME_PARTIAL_RD.extract(value) != 0,
            hold_last_data: fields::IntfConfig0::FIFO_HOLD_LAST_DATA_EN.extract(intf_config0) != 0,
            count_records: fields::IntfConfig0::FIFO_COUNT_REC.extract(intf_config0) != 0,
        })
    }

    /// Sets the FIFO watermark.
    pub fn set_fifo_watermark(&mut self, watermark: u16) -> Result<(), Error> {
        if watermark > 0x0FFF {
            return Err(Error::InvalidConfiguration);
        }
        self.write_register(&Bank0::FifoConfig2, watermark as u8)?;
        self.update_register(
            &Bank0::FifoConfig3,
            fields::FifoConfig3::FIFO_WM_HIGH,
            (watermark >> 8) as u8,
        )
    }

    /// Returns the FIFO watermark.
    pub fn fifo_watermark(&mut self) -> Result<u16, Error> {
        Ok(u16::from(self.read_register(&Bank0::FifoConfig2)?)
            | (u16::from(
                fields::FifoConfig3::FIFO_WM_HIGH.extract(self.read_register(&Bank0::FifoConfig3)?),
            ) << 8))
    }

    /// Flushes the FIFO.
    pub fn flush_fifo(&mut self) -> Result<(), Error> {
        self.write_register(
            &Bank0::SignalPathReset,
            fields::SignalPathReset::FIFO_FLUSH.shifted_mask(),
        )
    }

    /// Returns the FIFO fill level.
    ///
    /// The unit follows the `count_records` FIFO configuration.
    pub fn fifo_count(&mut self) -> Result<FifoCount, Error> {
        let mut buffer = [0u8; 2];
        self.read_registers(&Bank0::FifoCountH, &mut buffer)?;
        let count = u16::from_be_bytes(buffer);
        let count_records = fields::IntfConfig0::FIFO_COUNT_REC
            .extract(self.read_register(&Bank0::IntfConfig0)?)
            != 0;

        Ok(if count_records {
            FifoCount::Records(count)
        } else {
            FifoCount::Bytes(count)
        })
    }

    /// Returns the number of packets lost because the FIFO was full.
    pub fn fifo_lost_packets(&mut self) -> Result<u16, Error> {
        let mut buffer = [0u8; 2];
        self.read_registers(&Bank0::FifoLostPkt0, &mut buffer)?;
        Ok(u16::from_le_bytes(buffer))
    }

    /// Reads raw bytes from the FIFO.
    ///
    /// When splitting a read across multiple transactions, enable
    /// [`FifoConfig::resume_partial_read`].
    pub fn read_fifo_bytes(&mut self, buffer: &mut [u8]) -> Result<(), Error> {
        self.read_registers(&Bank0::FifoData, buffer)
    }

    /// Reads and decodes the next FIFO packet.
    ///
    /// Returns `None` when the FIFO is empty. The whole packet is read in one
    /// chip-select transaction, so it does not depend on partial-read support.
    pub fn read_fifo_packet(&mut self) -> Result<Option<FifoPacket>, Error> {
        self.select_bank(Bank::Zero)?;
        self.select_chip()?;
        let result: Result<Option<FifoPacket>, Error> = (|| {
            self.spi
                .write(&[Bank0::FifoData.address() | SPI_READ_OPERATION])
                .map_err(|_| Error::Spi)?;
            self.spi.flush().map_err(|_| Error::Spi)?;

            let mut header = [0u8; 1];
            self.spi.read(&mut header).map_err(|_| Error::Spi)?;
            let header = FifoHeader::from(header[0]);
            if header.is_empty() {
                return Ok(None);
            }
            let len = header.packet_len();
            if len == 1 {
                return Err(Error::InvalidData);
            }

            let mut buffer = [0u8; MAX_FIFO_PACKET_SIZE];
            buffer[0] = u8::from(header);
            self.spi.read(&mut buffer[1..len]).map_err(|_| Error::Spi)?;
            Ok(Some(FifoPacket::parse(&buffer[..len])?))
        })();
        let pin = self.unselect_chip();
        match result {
            Ok(packet) => {
                pin?;
                Ok(packet)
            }
            Err(error) => Err(error),
        }
    }

    /// Configures an interrupt output pin.
    pub fn configure_interrupt_pin(
        &mut self,
        pin: InterruptPin,
        config: InterruptPinConfig,
    ) -> Result<(), Error> {
        let mut value = self.read_register(&Bank0::IntConfig)?;
        match pin {
            InterruptPin::Int1 => {
                value = fields::IntConfig::INT1_MODE.insert(value, config.mode as u8);
                value = fields::IntConfig::INT1_DRIVE_CIRCUIT.insert(value, config.drive as u8);
                value = fields::IntConfig::INT1_POLARITY.insert(value, config.polarity as u8);
            }
            InterruptPin::Int2 => {
                value = fields::IntConfig::INT2_MODE.insert(value, config.mode as u8);
                value = fields::IntConfig::INT2_DRIVE_CIRCUIT.insert(value, config.drive as u8);
                value = fields::IntConfig::INT2_POLARITY.insert(value, config.polarity as u8);
            }
        }
        self.write_register(&Bank0::IntConfig, value)?;

        // INT_ASYNC_RESET must be cleared for proper INT1/INT2 operation.
        self.update_register(&Bank0::IntConfig1, fields::IntConfig1::INT_ASYNC_RESET, 0)
    }

    /// Returns the configuration of an interrupt output pin.
    pub fn interrupt_pin_config(&mut self, pin: InterruptPin) -> Result<InterruptPinConfig, Error> {
        let value = self.read_register(&Bank0::IntConfig)?;
        Ok(match pin {
            InterruptPin::Int1 => InterruptPinConfig {
                mode: InterruptMode::from(fields::IntConfig::INT1_MODE.extract(value)),
                drive: InterruptDrive::from(fields::IntConfig::INT1_DRIVE_CIRCUIT.extract(value)),
                polarity: InterruptPolarity::from(fields::IntConfig::INT1_POLARITY.extract(value)),
            },
            InterruptPin::Int2 => InterruptPinConfig {
                mode: InterruptMode::from(fields::IntConfig::INT2_MODE.extract(value)),
                drive: InterruptDrive::from(fields::IntConfig::INT2_DRIVE_CIRCUIT.extract(value)),
                polarity: InterruptPolarity::from(fields::IntConfig::INT2_POLARITY.extract(value)),
            },
        })
    }

    /// Routes the given interrupt sources to an interrupt pin.
    pub fn set_interrupt_sources(
        &mut self,
        pin: InterruptPin,
        sources: InterruptSources,
    ) -> Result<(), Error> {
        let reg: &dyn Register = match pin {
            InterruptPin::Int1 => &Bank0::IntSource0,
            InterruptPin::Int2 => &Bank0::IntSource3,
        };
        self.write_register(reg, sources.bits())
    }

    /// Returns the interrupt sources routed to an interrupt pin.
    pub fn interrupt_sources(&mut self, pin: InterruptPin) -> Result<InterruptSources, Error> {
        let reg: &dyn Register = match pin {
            InterruptPin::Int1 => &Bank0::IntSource0,
            InterruptPin::Int2 => &Bank0::IntSource3,
        };
        Ok(InterruptSources::from_bits_truncate(
            self.read_register(reg)?,
        ))
    }

    /// Routes the given motion interrupt sources to an interrupt pin.
    pub fn set_motion_interrupt_sources(
        &mut self,
        pin: InterruptPin,
        sources: MotionInterruptSources,
    ) -> Result<(), Error> {
        let reg: &dyn Register = match pin {
            InterruptPin::Int1 => &Bank0::IntSource1,
            InterruptPin::Int2 => &Bank0::IntSource4,
        };
        self.write_register(reg, sources.bits())
    }

    /// Returns the motion interrupt sources routed to an interrupt pin.
    pub fn motion_interrupt_sources(
        &mut self,
        pin: InterruptPin,
    ) -> Result<MotionInterruptSources, Error> {
        let reg: &dyn Register = match pin {
            InterruptPin::Int1 => &Bank0::IntSource1,
            InterruptPin::Int2 => &Bank0::IntSource4,
        };
        Ok(MotionInterruptSources::from_bits_truncate(
            self.read_register(reg)?,
        ))
    }

    /// Returns the interrupt status. Reading clears the flags.
    pub fn interrupt_status(&mut self) -> Result<InterruptStatus, Error> {
        Ok(InterruptStatus::from_bits_truncate(
            self.read_register(&Bank0::IntStatus)?,
        ))
    }

    /// Returns the motion interrupt status. Reading clears the flags.
    pub fn motion_interrupt_status(&mut self) -> Result<MotionInterruptStatus, Error> {
        Ok(MotionInterruptStatus::from_bits_truncate(
            self.read_register(&Bank0::IntStatus2)?,
        ))
    }

    /// Returns the APEX interrupt status. Reading clears the flags.
    pub fn apex_interrupt_status(&mut self) -> Result<ApexInterruptStatus, Error> {
        Ok(ApexInterruptStatus::from_bits_truncate(
            self.read_register(&Bank0::IntStatus3)?,
        ))
    }

    /// Sets the interrupt pulse duration.
    pub fn set_interrupt_pulse_duration(
        &mut self,
        duration: InterruptPulseDuration,
    ) -> Result<(), Error> {
        self.update_register(
            &Bank0::IntConfig1,
            fields::IntConfig1::INT_TPULSE_DURATION,
            duration as u8,
        )
    }

    /// Enables or disables the minimum interrupt de-assertion delay.
    ///
    /// The delay should be disabled for ODR of 4 kHz and above.
    pub fn set_interrupt_deassert_delay(&mut self, enabled: bool) -> Result<(), Error> {
        self.update_register(
            &Bank0::IntConfig1,
            fields::IntConfig1::INT_TDEASSERT_DISABLE,
            u8::from(!enabled),
        )
    }

    /// Reads a single register.
    pub fn read_register(&mut self, reg: &dyn Register) -> Result<u8, Error> {
        if !reg.is_readable() {
            return Err(Error::InvalidRegister);
        }
        self.select_bank(reg.bank())?;
        self.read_raw(reg.address())
    }

    /// Reads a burst of registers starting at `reg`.
    pub fn read_registers(&mut self, reg: &dyn Register, buffer: &mut [u8]) -> Result<(), Error> {
        if buffer.is_empty() {
            return Ok(());
        }
        if !reg.is_readable() {
            return Err(Error::InvalidRegister);
        }
        self.select_bank(reg.bank())?;
        self.read_raw_burst(reg.address(), buffer)
    }

    /// Writes a single register.
    pub fn write_register(&mut self, reg: &dyn Register, value: u8) -> Result<(), Error> {
        if !reg.is_writable() {
            return Err(Error::InvalidRegister);
        }
        self.select_bank(reg.bank())?;
        self.write_raw_burst(reg.address(), &[value])
    }

    /// Replaces a bit field in a register.
    pub fn update_register(
        &mut self,
        reg: &dyn Register,
        field: BitRange,
        value: u8,
    ) -> Result<(), Error> {
        if u16::from(field.offset) + u16::from(field.length) > 8 {
            return Err(Error::InvalidConfiguration);
        }
        if value > field.mask() {
            return Err(Error::InvalidConfiguration);
        }
        if !reg.is_readable() || !reg.is_writable() {
            return Err(Error::InvalidRegister);
        }
        let current = self.read_register(reg)?;
        self.write_register(reg, field.insert(current, value))
    }

    fn ensure_sensors_off(&mut self) -> Result<(), Error> {
        let value = self.read_register(&Bank0::PwrMgmt0)?;
        let accel = AccelMode::try_from(fields::PwrMgmt0::ACCEL_MODE.extract(value))?;
        let gyro = GyroMode::try_from(fields::PwrMgmt0::GYRO_MODE.extract(value))?;
        if accel == AccelMode::Off && gyro == GyroMode::Off {
            Ok(())
        } else {
            Err(Error::InvalidConfiguration)
        }
    }

    fn select_bank(&mut self, bank: Bank) -> Result<(), Error> {
        if self.bank == bank {
            return Ok(());
        }
        self.write_raw_burst(REG_BANK_SEL_ADDRESS, &[bank.as_u8()])?;
        self.bank = bank;
        Ok(())
    }

    fn read_raw(&mut self, address: u8) -> Result<u8, Error> {
        let mut buffer = [0u8; 1];
        self.read_raw_burst(address, &mut buffer)?;
        Ok(buffer[0])
    }

    fn read_raw_burst(&mut self, address: u8, buffer: &mut [u8]) -> Result<(), Error> {
        if buffer.is_empty() {
            return Ok(());
        }

        self.select_chip()?;
        let result = (|| {
            self.spi
                .write(&[address | SPI_READ_OPERATION])
                .map_err(|_| Error::Spi)?;
            self.spi.flush().map_err(|_| Error::Spi)?;
            self.spi.read(buffer).map_err(|_| Error::Spi)
        })();
        let pin = self.unselect_chip();
        result.and(pin)
    }

    fn write_raw_burst(&mut self, address: u8, data: &[u8]) -> Result<(), Error> {
        self.select_chip()?;
        let result = (|| {
            self.spi
                .write(&[address | SPI_WRITE_OPERATION])
                .map_err(|_| Error::Spi)?;
            if !data.is_empty() {
                self.spi.write(data).map_err(|_| Error::Spi)?;
            }
            self.spi.flush().map_err(|_| Error::Spi)
        })();
        let pin = self.unselect_chip();
        result.and(pin)
    }

    fn select_chip(&mut self) -> Result<(), Error> {
        self.cs.set_low().map_err(|_| Error::Pin)
    }

    fn unselect_chip(&mut self) -> Result<(), Error> {
        self.cs.set_high().map_err(|_| Error::Pin)
    }
}
