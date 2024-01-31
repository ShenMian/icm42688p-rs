use std::convert::Infallible;

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{ErrorType as PinErrorType, OutputPin};
use embedded_hal::spi::{ErrorType as SpiErrorType, SpiBus};
use icm42688p::register::{Bank0, Bank1};
use icm42688p::{
    AccelMode, AccelOdr, AccelRange, Config, Error, FifoConfig, FifoCount, FifoMode, Icm42688p,
    InterruptDrive, InterruptMode, InterruptPin, InterruptPinConfig, InterruptPolarity,
    InterruptSources,
};

const BANKS: usize = 5;
const REGISTERS: usize = 128;

struct MockSpi {
    registers: [[u8; REGISTERS]; BANKS],
    bank: usize,
    address: Option<u8>,
    read: bool,
    fifo_read: bool,
    fifo_data: Vec<u8>,
    fifo_index: usize,
}

impl MockSpi {
    fn new() -> Self {
        let mut registers = [[0u8; REGISTERS]; BANKS];
        registers[0][0x75] = 0x47;
        Self {
            registers,
            bank: 0,
            address: None,
            read: false,
            fifo_read: false,
            fifo_data: Vec::new(),
            fifo_index: 0,
        }
    }
}

impl SpiErrorType for MockSpi {
    type Error = Infallible;
}

impl SpiBus<u8> for MockSpi {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        assert!(self.read, "read without a read address");

        if self.fifo_read {
            for word in words {
                *word = if self.fifo_index < self.fifo_data.len() {
                    let value = self.fifo_data[self.fifo_index];
                    self.fifo_index += 1;
                    value
                } else {
                    0xFF
                };
            }
            return Ok(());
        }

        let mut address = self.address.take().expect("read without an address");
        for word in words {
            *word = self.registers[self.bank][address as usize];
            address = address.wrapping_add(1) % REGISTERS as u8;
        }
        Ok(())
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        if words.is_empty() {
            return Ok(());
        }

        let (mut address, data) = if let Some(address) = self.address.take() {
            assert!(!self.read, "write after a read address");
            (address, words)
        } else {
            let address = words[0] & 0x7F;
            self.read = words[0] & 0x80 != 0;
            self.fifo_read = self.read && address == 0x30;
            if self.read || words.len() == 1 {
                self.address = Some(address);
                return Ok(());
            }
            (address, &words[1..])
        };

        for &word in data {
            self.registers[self.bank][address as usize] = word;
            if address == 0x76 {
                self.bank = usize::from(word & 0x07);
            }
            address = address.wrapping_add(1) % REGISTERS as u8;
        }
        Ok(())
    }

    fn transfer(&mut self, _read: &mut [u8], _write: &[u8]) -> Result<(), Self::Error> {
        unreachable!("the driver uses separate write and read calls")
    }

    fn transfer_in_place(&mut self, _words: &mut [u8]) -> Result<(), Self::Error> {
        unreachable!("the driver uses separate write and read calls")
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

struct MockPin {
    high: bool,
}

impl PinErrorType for MockPin {
    type Error = Infallible;
}

impl OutputPin for MockPin {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.high = false;
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.high = true;
        Ok(())
    }
}

struct MockDelay;

impl DelayNs for MockDelay {
    fn delay_ns(&mut self, _ns: u32) {}
}

fn device_with(spi: MockSpi) -> Icm42688p<MockSpi, MockPin, MockDelay> {
    Icm42688p::new(spi, MockPin { high: true }, MockDelay).expect("device should initialize")
}

fn device() -> Icm42688p<MockSpi, MockPin, MockDelay> {
    device_with(MockSpi::new())
}

#[test]
fn rejects_bad_device_id() {
    let mut spi = MockSpi::new();
    spi.registers[0][0x75] = 0x46;
    let result = Icm42688p::new(spi, MockPin { high: true }, MockDelay);
    assert_eq!(result.err(), Some(Error::InvalidDeviceId));
}

#[test]
fn reads_sensor_data() {
    let mut spi = MockSpi::new();
    spi.registers[0][0x1D..=0x2A].copy_from_slice(&[
        0x0B, 0xB8, 0x01, 0x02, 0xFF, 0xFE, 0x00, 0x00, 0x00, 0x10, 0xFF, 0xF0, 0x7F, 0xFF,
    ]);
    let mut imu = device_with(spi);

    let data = imu.read_sensor_data().unwrap();
    assert_eq!(data.temperature_raw, 3000);
    assert_eq!(data.acceleration_raw, [258, -2, 0]);
    assert_eq!(data.angular_velocity_raw, [16, -16, 32767]);
    assert!((data.temperature_celsius() - (3000.0 / 132.48 + 25.0)).abs() < 0.001);
    assert_eq!(data.acceleration_g(AccelRange::G16)[0], 258.0 / 2048.0);
    assert_eq!(
        data.angular_velocity_dps(Default::default())[1],
        -16.0 / 16.4
    );
}

#[test]
fn configures_accel_range_without_changing_odr() {
    let mut spi = MockSpi::new();
    spi.registers[0][0x50] = AccelOdr::Hz1k as u8;
    let mut imu = device_with(spi);

    imu.set_accel_range(AccelRange::G2).unwrap();
    assert_eq!(imu.accel_range().unwrap(), AccelRange::G2);
    assert_eq!(imu.accel_odr().unwrap(), AccelOdr::Hz1k);

    let (spi, _, _) = imu.release();
    assert_eq!(spi.registers[0][0x50], 0x66);
}

#[test]
fn applies_default_configuration() {
    let mut imu = device();
    imu.configure(Config::default()).unwrap();

    assert_eq!(imu.accel_mode().unwrap(), AccelMode::LowNoise);
    assert_eq!(imu.gyro_mode().unwrap(), icm42688p::GyroMode::LowNoise);
    assert_eq!(imu.accel_range().unwrap(), AccelRange::G16);
    assert_eq!(imu.gyro_range().unwrap(), icm42688p::GyroRange::Dps2000);
    assert_eq!(imu.accel_odr().unwrap(), AccelOdr::Hz1k);
    assert_eq!(imu.gyro_odr().unwrap(), icm42688p::GyroOdr::Hz1k);
    assert!(imu.temperature_enabled().unwrap());

    let (spi, _, _) = imu.release();
    assert_eq!(spi.registers[0][0x4E] & 0x0F, 0x0F);
    assert_eq!(spi.registers[0][0x52], 0x11);
    assert_eq!(spi.registers[0][0x53] & 0x18, 0x08);
    assert_eq!(spi.registers[0][0x51] & 0x0C, 0x04);
}

#[test]
fn switches_register_banks() {
    let mut spi = MockSpi::new();
    spi.registers[1][0x03] = 0x80;
    let mut imu = device_with(spi);

    assert_eq!(imu.read_register(&Bank1::SensorConfig0).unwrap(), 0x80);
    assert_eq!(imu.device_id().unwrap(), 0x47);

    let (spi, _, _) = imu.release();
    assert_eq!(spi.bank, 0);
}

#[test]
fn round_trips_fifo_configuration() {
    let mut imu = device();
    let config = FifoConfig {
        mode: FifoMode::Stream,
        watermark: 0x123,
        accel_enabled: true,
        gyro_enabled: true,
        temperature_enabled: true,
        high_resolution: false,
        timestamp_fsync: false,
        watermark_on_odr: true,
        resume_partial_read: true,
        hold_last_data: true,
        count_records: true,
    };

    imu.set_fifo_config(config).unwrap();
    assert_eq!(imu.fifo_config().unwrap(), config);
    assert_eq!(imu.fifo_watermark().unwrap(), 0x123);
    assert_eq!(imu.fifo_mode().unwrap(), FifoMode::Stream);
}

#[test]
fn reads_fifo_packets() {
    let mut spi = MockSpi::new();
    spi.fifo_data = vec![
        0x68, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
        0x0F,
    ];
    let mut imu = device_with(spi);
    imu.read_register(&Bank1::SensorConfig0).unwrap();

    let packet = imu.read_fifo_packet().unwrap().unwrap();
    assert_eq!(packet.acceleration_raw(), Some([0x0102, 0x0304, 0x0506]));
    assert_eq!(
        packet.angular_velocity_raw(),
        Some([0x0708, 0x090A, 0x0B0C])
    );
    assert_eq!(packet.timestamp(), Some(0x0E0F));
}

#[test]
fn returns_none_for_empty_fifo() {
    let mut imu = device();
    assert_eq!(imu.read_fifo_packet().unwrap(), None);
}

#[test]
fn reports_fifo_count_unit() {
    let mut spi = MockSpi::new();
    spi.registers[0][0x2E] = 0x01;
    spi.registers[0][0x2F] = 0x23;
    let mut imu = device_with(spi);
    assert_eq!(imu.fifo_count().unwrap(), FifoCount::Bytes(0x0123));

    imu.write_register(&Bank0::IntfConfig0, 0x40).unwrap();
    assert_eq!(imu.fifo_count().unwrap(), FifoCount::Records(0x0123));
}

#[test]
fn configures_interrupts() {
    let mut spi = MockSpi::new();
    spi.registers[0][0x64] = 0x10;
    let mut imu = device_with(spi);

    let config = InterruptPinConfig {
        mode: InterruptMode::Latched,
        drive: InterruptDrive::PushPull,
        polarity: InterruptPolarity::ActiveHigh,
    };
    imu.configure_interrupt_pin(InterruptPin::Int1, config)
        .unwrap();
    assert_eq!(
        imu.interrupt_pin_config(InterruptPin::Int1).unwrap(),
        config
    );

    let sources = InterruptSources::DATA_READY | InterruptSources::FIFO_THRESHOLD;
    imu.set_interrupt_sources(InterruptPin::Int1, sources)
        .unwrap();
    assert_eq!(imu.interrupt_sources(InterruptPin::Int1).unwrap(), sources);

    let (spi, _, _) = imu.release();
    assert_eq!(spi.registers[0][0x14] & 0x07, 0b111);
    assert_eq!(spi.registers[0][0x65], 0b0000_1100);
    assert_eq!(spi.registers[0][0x64] & 0x10, 0);
}

#[test]
fn resets_and_selects_bank_zero() {
    let mut spi = MockSpi::new();
    spi.bank = 3;
    let mut imu = device_with(spi);

    imu.reset().unwrap();
    assert_eq!(imu.device_id().unwrap(), 0x47);

    let (spi, _, _) = imu.release();
    assert_eq!(spi.registers[0][0x11], 1);
    assert_eq!(spi.bank, 0);
}

#[test]
fn rejects_invalid_register_operations() {
    let mut imu = device();
    assert_eq!(
        imu.write_register(&Bank0::AccelDataX1, 0).unwrap_err(),
        Error::InvalidRegister
    );
    assert_eq!(
        imu.read_register(&Bank0::SignalPathReset).unwrap_err(),
        Error::InvalidRegister
    );
}
