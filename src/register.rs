//! Register definitions for the ICM-42688-P.
//!
//! The register map follows the datasheet (DS-000347, revision 1.8).

/// User register bank.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
#[repr(u8)]
pub enum Bank {
    /// Core configuration, sensor data, FIFO and interrupt registers.
    #[default]
    Zero = 0,
    /// Gyroscope static configuration and interface registers.
    One = 1,
    /// Accelerometer static configuration registers.
    Two = 2,
    /// Clock divider register.
    Three = 3,
    /// APEX configuration, wake-on-motion and offset registers.
    Four = 4,
}

impl Bank {
    /// Bank selection value written to `REG_BANK_SEL`.
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// A register that can be addressed by the driver.
pub trait Register {
    /// Register address within its bank.
    fn address(&self) -> u8;

    /// Bank containing the register.
    fn bank(&self) -> Bank;

    /// Whether the register can be read.
    fn is_readable(&self) -> bool;

    /// Whether the register can be written.
    fn is_writable(&self) -> bool;
}

/// Bit field inside an 8-bit register.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct BitRange {
    /// Offset of the least significant bit.
    pub offset: u8,
    /// Number of bits in the field.
    pub length: u8,
}

impl BitRange {
    /// Creates a new bit field.
    pub const fn new(offset: u8, length: u8) -> Self {
        Self { offset, length }
    }

    /// Unshifted mask covering the field.
    pub const fn mask(&self) -> u8 {
        if self.length >= 8 {
            u8::MAX
        } else {
            ((1u16 << self.length) - 1) as u8
        }
    }

    /// Mask covering the field in its register position.
    pub const fn shifted_mask(&self) -> u8 {
        self.mask() << self.offset
    }

    /// Extracts the field from a register value.
    pub const fn extract(&self, value: u8) -> u8 {
        (value >> self.offset) & self.mask()
    }

    /// Replaces the field in a register value, keeping all other bits.
    pub const fn insert(&self, value: u8, bits: u8) -> u8 {
        (value & !self.shifted_mask()) | ((bits & self.mask()) << self.offset)
    }
}

/// Bank 0 register addresses.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Bank0 {
    /// Device configuration.
    DeviceConfig = 0x11,
    /// Drive configuration.
    DriveConfig = 0x13,
    /// Interrupt pin configuration.
    IntConfig = 0x14,
    /// FIFO mode configuration.
    FifoConfig = 0x16,

    /// Upper byte of temperature data.
    TempData1 = 0x1D,
    /// Lower byte of temperature data.
    TempData0 = 0x1E,

    /// Accelerometer X-axis data, upper byte.
    AccelDataX1 = 0x1F,
    /// Accelerometer X-axis data, lower byte.
    AccelDataX0 = 0x20,
    /// Accelerometer Y-axis data, upper byte.
    AccelDataY1 = 0x21,
    /// Accelerometer Y-axis data, lower byte.
    AccelDataY0 = 0x22,
    /// Accelerometer Z-axis data, upper byte.
    AccelDataZ1 = 0x23,
    /// Accelerometer Z-axis data, lower byte.
    AccelDataZ0 = 0x24,

    /// Gyroscope X-axis data, upper byte.
    GyroDataX1 = 0x25,
    /// Gyroscope X-axis data, lower byte.
    GyroDataX0 = 0x26,
    /// Gyroscope Y-axis data, upper byte.
    GyroDataY1 = 0x27,
    /// Gyroscope Y-axis data, lower byte.
    GyroDataY0 = 0x28,
    /// Gyroscope Z-axis data, upper byte.
    GyroDataZ1 = 0x29,
    /// Gyroscope Z-axis data, lower byte.
    GyroDataZ0 = 0x2A,

    /// FSYNC timestamp, upper byte.
    TmstFsyncH = 0x2B,
    /// FSYNC timestamp, lower byte.
    TmstFsyncL = 0x2C,

    /// Interrupt status.
    IntStatus = 0x2D,
    /// FIFO count, upper byte.
    FifoCountH = 0x2E,
    /// FIFO count, lower byte.
    FifoCountL = 0x2F,
    /// FIFO data port.
    FifoData = 0x30,

    /// Pedometer step count, lower byte.
    ApexData0 = 0x31,
    /// Pedometer step count, upper byte.
    ApexData1 = 0x32,
    /// Pedometer step cadence.
    ApexData2 = 0x33,
    /// Pedometer activity class.
    ApexData3 = 0x34,
    /// Tap detection output.
    ApexData4 = 0x35,
    /// Double tap timing.
    ApexData5 = 0x36,

    /// Wake-on-motion and significant motion interrupt status.
    IntStatus2 = 0x37,
    /// APEX interrupt status.
    IntStatus3 = 0x38,

    /// Signal path reset and FIFO flush.
    SignalPathReset = 0x4B,
    /// Interface configuration.
    IntfConfig0 = 0x4C,
    /// Interface configuration.
    IntfConfig1 = 0x4D,
    /// Power management.
    PwrMgmt0 = 0x4E,
    /// Gyroscope full-scale and ODR.
    GyroConfig0 = 0x4F,
    /// Accelerometer full-scale and ODR.
    AccelConfig0 = 0x50,
    /// Gyroscope filter configuration.
    GyroConfig1 = 0x51,
    /// Accelerometer and gyroscope UI filter bandwidth.
    GyroAccelConfig0 = 0x52,
    /// Accelerometer filter configuration.
    AccelConfig1 = 0x53,
    /// Timestamp configuration.
    TmstConfig = 0x54,

    /// APEX configuration.
    ApexConfig0 = 0x56,
    /// Significant motion detection configuration.
    SmdConfig = 0x57,

    /// FIFO configuration.
    FifoConfig1 = 0x5F,
    /// FIFO watermark, lower byte.
    FifoConfig2 = 0x60,
    /// FIFO watermark, upper bits.
    FifoConfig3 = 0x61,
    /// FSYNC configuration.
    FsyncConfig = 0x62,
    /// Interrupt clear configuration.
    IntConfig0 = 0x63,
    /// Interrupt timing configuration.
    IntConfig1 = 0x64,
    /// Interrupt sources routed to INT1.
    IntSource0 = 0x65,
    /// Motion interrupt sources routed to INT1.
    IntSource1 = 0x66,
    /// Interrupt sources routed to INT2.
    IntSource3 = 0x68,
    /// Motion interrupt sources routed to INT2.
    IntSource4 = 0x69,

    /// Number of lost FIFO packets, lower byte.
    FifoLostPkt0 = 0x6C,
    /// Number of lost FIFO packets, upper byte.
    FifoLostPkt1 = 0x6D,

    /// Self-test configuration.
    SelfTestConfig = 0x70,

    /// Device ID.
    WhoAmI = 0x75,
    /// Register bank selection.
    RegBankSel = 0x76,
}

impl Register for Bank0 {
    fn address(&self) -> u8 {
        *self as u8
    }

    fn bank(&self) -> Bank {
        Bank::Zero
    }

    fn is_readable(&self) -> bool {
        matches!(
            self,
            Self::DeviceConfig
                | Self::DriveConfig
                | Self::IntConfig
                | Self::FifoConfig
                | Self::TempData1
                | Self::TempData0
                | Self::AccelDataX1
                | Self::AccelDataX0
                | Self::AccelDataY1
                | Self::AccelDataY0
                | Self::AccelDataZ1
                | Self::AccelDataZ0
                | Self::GyroDataX1
                | Self::GyroDataX0
                | Self::GyroDataY1
                | Self::GyroDataY0
                | Self::GyroDataZ1
                | Self::GyroDataZ0
                | Self::TmstFsyncH
                | Self::TmstFsyncL
                | Self::IntStatus
                | Self::FifoCountH
                | Self::FifoCountL
                | Self::FifoData
                | Self::ApexData0
                | Self::ApexData1
                | Self::ApexData2
                | Self::ApexData3
                | Self::ApexData4
                | Self::ApexData5
                | Self::IntStatus2
                | Self::IntStatus3
                | Self::IntfConfig0
                | Self::IntfConfig1
                | Self::PwrMgmt0
                | Self::GyroConfig0
                | Self::AccelConfig0
                | Self::GyroConfig1
                | Self::GyroAccelConfig0
                | Self::AccelConfig1
                | Self::TmstConfig
                | Self::ApexConfig0
                | Self::SmdConfig
                | Self::FifoConfig1
                | Self::FifoConfig2
                | Self::FifoConfig3
                | Self::FsyncConfig
                | Self::IntConfig0
                | Self::IntConfig1
                | Self::IntSource0
                | Self::IntSource1
                | Self::IntSource3
                | Self::IntSource4
                | Self::FifoLostPkt0
                | Self::FifoLostPkt1
                | Self::SelfTestConfig
                | Self::WhoAmI
                | Self::RegBankSel
        )
    }

    fn is_writable(&self) -> bool {
        !matches!(
            self,
            Self::TempData1
                | Self::TempData0
                | Self::AccelDataX1
                | Self::AccelDataX0
                | Self::AccelDataY1
                | Self::AccelDataY0
                | Self::AccelDataZ1
                | Self::AccelDataZ0
                | Self::GyroDataX1
                | Self::GyroDataX0
                | Self::GyroDataY1
                | Self::GyroDataY0
                | Self::GyroDataZ1
                | Self::GyroDataZ0
                | Self::TmstFsyncH
                | Self::TmstFsyncL
                | Self::IntStatus
                | Self::FifoCountH
                | Self::FifoCountL
                | Self::FifoData
                | Self::ApexData0
                | Self::ApexData1
                | Self::ApexData2
                | Self::ApexData3
                | Self::ApexData4
                | Self::ApexData5
                | Self::IntStatus2
                | Self::IntStatus3
                | Self::FifoLostPkt0
                | Self::FifoLostPkt1
                | Self::WhoAmI
        )
    }
}

/// Bank 1 register addresses.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Bank1 {
    /// Axis enable configuration.
    SensorConfig0 = 0x03,
    /// Gyroscope anti-alias and notch filter configuration.
    GyroConfigStatic2 = 0x0B,
    /// Gyroscope anti-alias filter delta.
    GyroConfigStatic3 = 0x0C,
    /// Gyroscope anti-alias filter delta squared, lower byte.
    GyroConfigStatic4 = 0x0D,
    /// Gyroscope anti-alias filter bitshift and delta squared, upper bits.
    GyroConfigStatic5 = 0x0E,
    /// Gyroscope X-axis notch filter value.
    GyroConfigStatic6 = 0x0F,
    /// Gyroscope Y-axis notch filter value.
    GyroConfigStatic7 = 0x10,
    /// Gyroscope Z-axis notch filter value.
    GyroConfigStatic8 = 0x11,
    /// Gyroscope notch filter selection bits.
    GyroConfigStatic9 = 0x12,
    /// Gyroscope notch filter bandwidth.
    GyroConfigStatic10 = 0x13,

    /// X-axis gyroscope self-test data.
    XgStData = 0x5F,
    /// Y-axis gyroscope self-test data.
    YgStData = 0x60,
    /// Z-axis gyroscope self-test data.
    ZgStData = 0x61,

    /// Timestamp value, lower byte.
    TmstVal0 = 0x62,
    /// Timestamp value, middle byte.
    TmstVal1 = 0x63,
    /// Timestamp value, upper bits.
    TmstVal2 = 0x64,

    /// Interface configuration.
    IntfConfig4 = 0x7A,
    /// Interface configuration.
    IntfConfig5 = 0x7B,
    /// Interface configuration.
    IntfConfig6 = 0x7C,
}

impl Register for Bank1 {
    fn address(&self) -> u8 {
        *self as u8
    }

    fn bank(&self) -> Bank {
        Bank::One
    }

    fn is_readable(&self) -> bool {
        true
    }

    fn is_writable(&self) -> bool {
        !matches!(self, Self::TmstVal0 | Self::TmstVal1 | Self::TmstVal2)
    }
}

/// Bank 2 register addresses.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Bank2 {
    /// Accelerometer anti-alias filter delta and disable.
    AccelConfigStatic2 = 0x03,
    /// Accelerometer anti-alias filter delta squared, lower byte.
    AccelConfigStatic3 = 0x04,
    /// Accelerometer anti-alias filter bitshift and delta squared, upper bits.
    AccelConfigStatic4 = 0x05,

    /// X-axis accelerometer self-test data.
    XaStData = 0x3B,
    /// Y-axis accelerometer self-test data.
    YaStData = 0x3C,
    /// Z-axis accelerometer self-test data.
    ZaStData = 0x3D,
}

impl Register for Bank2 {
    fn address(&self) -> u8 {
        *self as u8
    }

    fn bank(&self) -> Bank {
        Bank::Two
    }

    fn is_readable(&self) -> bool {
        true
    }

    fn is_writable(&self) -> bool {
        true
    }
}

/// Bank 3 register addresses.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Bank3 {
    /// Clock divider.
    Clkdiv = 0x2A,
}

impl Register for Bank3 {
    fn address(&self) -> u8 {
        *self as u8
    }

    fn bank(&self) -> Bank {
        Bank::Three
    }

    fn is_readable(&self) -> bool {
        true
    }

    fn is_writable(&self) -> bool {
        false
    }
}

/// Bank 4 register addresses.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Bank4 {
    /// APEX configuration.
    ApexConfig1 = 0x40,
    /// APEX configuration.
    ApexConfig2 = 0x41,
    /// APEX configuration.
    ApexConfig3 = 0x42,
    /// APEX configuration.
    ApexConfig4 = 0x43,
    /// APEX configuration.
    ApexConfig5 = 0x44,
    /// APEX configuration.
    ApexConfig6 = 0x45,
    /// APEX configuration.
    ApexConfig7 = 0x46,
    /// APEX configuration.
    ApexConfig8 = 0x47,
    /// APEX configuration.
    ApexConfig9 = 0x48,

    /// X-axis wake-on-motion threshold.
    AccelWomXThr = 0x4A,
    /// Y-axis wake-on-motion threshold.
    AccelWomYThr = 0x4B,
    /// Z-axis wake-on-motion threshold.
    AccelWomZThr = 0x4C,

    /// APEX interrupt sources routed to INT1.
    IntSource6 = 0x4D,
    /// APEX interrupt sources routed to INT2.
    IntSource7 = 0x4E,
    /// Interrupt sources routed to I3C in-band interrupts.
    IntSource8 = 0x4F,
    /// Interrupt sources routed to I3C in-band interrupts.
    IntSource9 = 0x50,
    /// APEX interrupt sources routed to I3C in-band interrupts.
    IntSource10 = 0x51,

    /// Gyroscope X-axis offset, bits 7:0.
    OffsetUser0 = 0x77,
    /// Gyroscope X/Y-axis offset, bits 11:8.
    OffsetUser1 = 0x78,
    /// Gyroscope Y-axis offset, bits 7:0.
    OffsetUser2 = 0x79,
    /// Gyroscope Z-axis offset, bits 7:0.
    OffsetUser3 = 0x7A,
    /// Gyroscope Z-axis and accelerometer X-axis offset, bits 11:8.
    OffsetUser4 = 0x7B,
    /// Accelerometer X-axis offset, bits 7:0.
    OffsetUser5 = 0x7C,
    /// Accelerometer Y-axis offset, bits 7:0.
    OffsetUser6 = 0x7D,
    /// Accelerometer Y/Z-axis offset, bits 11:8.
    OffsetUser7 = 0x7E,
    /// Accelerometer Z-axis offset, bits 7:0.
    OffsetUser8 = 0x7F,
}

impl Register for Bank4 {
    fn address(&self) -> u8 {
        *self as u8
    }

    fn bank(&self) -> Bank {
        Bank::Four
    }

    fn is_readable(&self) -> bool {
        true
    }

    fn is_writable(&self) -> bool {
        true
    }
}

/// Register field definitions.
pub mod fields {
    use super::BitRange;

    /// `DeviceConfig` (bank 0, address 0x11).
    pub struct DeviceConfig;

    impl DeviceConfig {
        /// SPI mode selection: 0 for modes 0/3, 1 for modes 1/2.
        pub const SPI_MODE: BitRange = BitRange::new(4, 1);
        /// Software reset. Write 1 and wait 1 ms.
        pub const SOFT_RESET_CONFIG: BitRange = BitRange::new(0, 1);
    }

    /// `IntConfig` (bank 0, address 0x14).
    pub struct IntConfig;

    impl IntConfig {
        /// INT2 mode: 0 pulsed, 1 latched.
        pub const INT2_MODE: BitRange = BitRange::new(5, 1);
        /// INT2 drive circuit: 0 open drain, 1 push-pull.
        pub const INT2_DRIVE_CIRCUIT: BitRange = BitRange::new(4, 1);
        /// INT2 polarity: 0 active low, 1 active high.
        pub const INT2_POLARITY: BitRange = BitRange::new(3, 1);
        /// INT1 mode: 0 pulsed, 1 latched.
        pub const INT1_MODE: BitRange = BitRange::new(2, 1);
        /// INT1 drive circuit: 0 open drain, 1 push-pull.
        pub const INT1_DRIVE_CIRCUIT: BitRange = BitRange::new(1, 1);
        /// INT1 polarity: 0 active low, 1 active high.
        pub const INT1_POLARITY: BitRange = BitRange::new(0, 1);
    }

    /// `FifoConfig` (bank 0, address 0x16).
    pub struct FifoConfig;

    impl FifoConfig {
        /// FIFO mode.
        pub const FIFO_MODE: BitRange = BitRange::new(6, 2);
    }

    /// `PwrMgmt0` (bank 0, address 0x4E).
    pub struct PwrMgmt0;

    impl PwrMgmt0 {
        /// Disables the temperature sensor.
        pub const TEMP_DIS: BitRange = BitRange::new(5, 1);
        /// Keeps the RC oscillator powered on when accel and gyro are off.
        pub const IDLE: BitRange = BitRange::new(4, 1);
        /// Gyroscope mode.
        pub const GYRO_MODE: BitRange = BitRange::new(2, 2);
        /// Accelerometer mode.
        pub const ACCEL_MODE: BitRange = BitRange::new(0, 2);
    }

    /// `GyroConfig0` (bank 0, address 0x4F).
    pub struct GyroConfig0;

    impl GyroConfig0 {
        /// Gyroscope full-scale selection.
        pub const FS_SEL: BitRange = BitRange::new(5, 3);
        /// Gyroscope output data rate.
        pub const ODR: BitRange = BitRange::new(0, 4);
    }

    /// `AccelConfig0` (bank 0, address 0x50).
    pub struct AccelConfig0;

    impl AccelConfig0 {
        /// Accelerometer full-scale selection.
        pub const FS_SEL: BitRange = BitRange::new(5, 3);
        /// Accelerometer output data rate.
        pub const ODR: BitRange = BitRange::new(0, 4);
    }

    /// `GyroConfig1` (bank 0, address 0x51).
    pub struct GyroConfig1;

    impl GyroConfig1 {
        /// Temperature sensor DLPF bandwidth.
        pub const TEMP_FILT_BW: BitRange = BitRange::new(5, 3);
        /// Gyroscope UI filter order.
        pub const GYRO_UI_FILT_ORD: BitRange = BitRange::new(2, 2);
        /// Gyroscope DEC2_M2 filter order.
        pub const GYRO_DEC2_M2_ORD: BitRange = BitRange::new(0, 2);
    }

    /// `GyroAccelConfig0` (bank 0, address 0x52).
    pub struct GyroAccelConfig0;

    impl GyroAccelConfig0 {
        /// Accelerometer UI filter bandwidth.
        pub const ACCEL_UI_FILT_BW: BitRange = BitRange::new(4, 4);
        /// Gyroscope UI filter bandwidth.
        pub const GYRO_UI_FILT_BW: BitRange = BitRange::new(0, 4);
    }

    /// `AccelConfig1` (bank 0, address 0x53).
    pub struct AccelConfig1;

    impl AccelConfig1 {
        /// Accelerometer UI filter order.
        pub const ACCEL_UI_FILT_ORD: BitRange = BitRange::new(3, 2);
        /// Accelerometer DEC2_M2 filter order.
        pub const ACCEL_DEC2_M2_ORD: BitRange = BitRange::new(1, 2);
    }

    /// `TmstConfig` (bank 0, address 0x54).
    pub struct TmstConfig;

    impl TmstConfig {
        /// Makes `TMST_VALUE` readable through the timestamp registers.
        pub const TMST_TO_REGS_EN: BitRange = BitRange::new(4, 1);
        /// Timestamp resolution: 0 for 1 µs, 1 for 16 µs or one RTC clock.
        pub const TMST_RES: BitRange = BitRange::new(3, 1);
        /// Timestamp delta enable.
        pub const TMST_DELTA_EN: BitRange = BitRange::new(2, 1);
        /// FSYNC timestamp enable.
        pub const TMST_FSYNC_EN: BitRange = BitRange::new(1, 1);
        /// Timestamp enable.
        pub const TMST_EN: BitRange = BitRange::new(0, 1);
    }

    /// `FifoConfig1` (bank 0, address 0x5F).
    pub struct FifoConfig1;

    impl FifoConfig1 {
        /// Allows partial FIFO reads that resume from the last read point.
        pub const RESUME_PARTIAL_RD: BitRange = BitRange::new(6, 1);
        /// Triggers the watermark interrupt on every ODR when the count is at least the watermark.
        pub const WM_GT_TH: BitRange = BitRange::new(5, 1);
        /// Enables 20-bit FIFO packets.
        pub const HIRES_EN: BitRange = BitRange::new(4, 1);
        /// Enables FSYNC time in FIFO packets.
        pub const TMST_FSYNC_EN: BitRange = BitRange::new(3, 1);
        /// Enables temperature data in FIFO packets.
        pub const TEMP_EN: BitRange = BitRange::new(2, 1);
        /// Enables gyroscope data in FIFO packets.
        pub const GYRO_EN: BitRange = BitRange::new(1, 1);
        /// Enables accelerometer data in FIFO packets.
        pub const ACCEL_EN: BitRange = BitRange::new(0, 1);
    }

    /// `FifoConfig3` (bank 0, address 0x61).
    pub struct FifoConfig3;

    impl FifoConfig3 {
        /// Upper four bits of the FIFO watermark.
        pub const FIFO_WM_HIGH: BitRange = BitRange::new(0, 4);
    }

    /// `FsyncConfig` (bank 0, address 0x62).
    pub struct FsyncConfig;

    impl FsyncConfig {
        /// Selects the sensor register whose LSB carries the FSYNC flag.
        pub const FSYNC_UI_SEL: BitRange = BitRange::new(4, 3);
        /// Selects when the FSYNC flag is cleared.
        pub const FSYNC_UI_FLAG_CLEAR_SEL: BitRange = BitRange::new(1, 1);
        /// FSYNC measurement edge: 0 rising, 1 falling.
        pub const FSYNC_POLARITY: BitRange = BitRange::new(0, 1);
    }

    /// `IntConfig0` (bank 0, address 0x63).
    pub struct IntConfig0;

    impl IntConfig0 {
        /// UI data-ready interrupt clear option.
        pub const UI_DRDY_INT_CLEAR: BitRange = BitRange::new(4, 2);
        /// FIFO threshold interrupt clear option.
        pub const FIFO_THS_INT_CLEAR: BitRange = BitRange::new(2, 2);
        /// FIFO full interrupt clear option.
        pub const FIFO_FULL_INT_CLEAR: BitRange = BitRange::new(0, 2);
    }

    /// `IntConfig1` (bank 0, address 0x64).
    pub struct IntConfig1;

    impl IntConfig1 {
        /// Interrupt pulse duration: 0 for 100 µs, 1 for 8 µs.
        pub const INT_TPULSE_DURATION: BitRange = BitRange::new(6, 1);
        /// Disables the interrupt de-assertion delay.
        pub const INT_TDEASSERT_DISABLE: BitRange = BitRange::new(5, 1);
        /// Asynchronous reset of the interrupt pins. Must be 0 for proper operation.
        pub const INT_ASYNC_RESET: BitRange = BitRange::new(4, 1);
    }

    /// `IntfConfig0` (bank 0, address 0x4C).
    pub struct IntfConfig0;

    impl IntfConfig0 {
        /// FIFO invalid-sample handling: 0 inserts an invalid code, 1 copies the last valid sample.
        pub const FIFO_HOLD_LAST_DATA_EN: BitRange = BitRange::new(7, 1);
        /// Reports FIFO count in records instead of bytes.
        pub const FIFO_COUNT_REC: BitRange = BitRange::new(6, 1);
        /// FIFO count endianness: 0 little-endian, 1 big-endian.
        pub const FIFO_COUNT_ENDIAN: BitRange = BitRange::new(5, 1);
        /// Sensor data endianness: 0 little-endian, 1 big-endian.
        pub const SENSOR_DATA_ENDIAN: BitRange = BitRange::new(4, 1);
        /// UI serial interface configuration.
        pub const UI_SIFS_CFG: BitRange = BitRange::new(0, 2);
    }

    /// `IntfConfig1` (bank 0, address 0x4D).
    pub struct IntfConfig1;

    impl IntfConfig1 {
        /// Accelerometer low-power clock source.
        pub const ACCEL_LP_CLK_SEL: BitRange = BitRange::new(3, 1);
        /// Requires an RTC clock input.
        pub const RTC_MODE: BitRange = BitRange::new(2, 1);
        /// Clock source selection.
        pub const CLKSEL: BitRange = BitRange::new(0, 2);
    }

    /// `SignalPathReset` (bank 0, address 0x4B).
    pub struct SignalPathReset;

    impl SignalPathReset {
        /// Enables the DMP.
        pub const DMP_INIT_EN: BitRange = BitRange::new(6, 1);
        /// Resets the DMP memory.
        pub const DMP_MEM_RESET_EN: BitRange = BitRange::new(5, 1);
        /// Restarts the ODR counter and signal path controls.
        pub const ABORT_AND_RESET: BitRange = BitRange::new(3, 1);
        /// Latches the timestamp counter into the timestamp registers.
        pub const TMST_STROBE: BitRange = BitRange::new(2, 1);
        /// Flushes the FIFO.
        pub const FIFO_FLUSH: BitRange = BitRange::new(1, 1);
    }

    /// `SelfTestConfig` (bank 0, address 0x70).
    pub struct SelfTestConfig;

    impl SelfTestConfig {
        /// Accelerometer self-test power.
        pub const ACCEL_ST_POWER: BitRange = BitRange::new(6, 1);
        /// Z-axis accelerometer self-test enable.
        pub const EN_AZ_ST: BitRange = BitRange::new(5, 1);
        /// Y-axis accelerometer self-test enable.
        pub const EN_AY_ST: BitRange = BitRange::new(4, 1);
        /// X-axis accelerometer self-test enable.
        pub const EN_AX_ST: BitRange = BitRange::new(3, 1);
        /// Z-axis gyroscope self-test enable.
        pub const EN_GZ_ST: BitRange = BitRange::new(2, 1);
        /// Y-axis gyroscope self-test enable.
        pub const EN_GY_ST: BitRange = BitRange::new(1, 1);
        /// X-axis gyroscope self-test enable.
        pub const EN_GX_ST: BitRange = BitRange::new(0, 1);
    }

    /// `SensorConfig0` (bank 1, address 0x03).
    pub struct SensorConfig0;

    impl SensorConfig0 {
        /// Disables the Z-axis gyroscope.
        pub const ZG_DISABLE: BitRange = BitRange::new(5, 1);
        /// Disables the Y-axis gyroscope.
        pub const YG_DISABLE: BitRange = BitRange::new(4, 1);
        /// Disables the X-axis gyroscope.
        pub const XG_DISABLE: BitRange = BitRange::new(3, 1);
        /// Disables the Z-axis accelerometer.
        pub const ZA_DISABLE: BitRange = BitRange::new(2, 1);
        /// Disables the Y-axis accelerometer.
        pub const YA_DISABLE: BitRange = BitRange::new(1, 1);
        /// Disables the X-axis accelerometer.
        pub const XA_DISABLE: BitRange = BitRange::new(0, 1);
    }

    /// `GyroConfigStatic2` (bank 1, address 0x0B).
    pub struct GyroConfigStatic2;

    impl GyroConfigStatic2 {
        /// Disables the gyroscope anti-alias filter.
        pub const GYRO_AAF_DIS: BitRange = BitRange::new(1, 1);
        /// Disables the gyroscope notch filter.
        pub const GYRO_NF_DIS: BitRange = BitRange::new(0, 1);
    }

    /// `AccelConfigStatic2` (bank 2, address 0x03).
    pub struct AccelConfigStatic2;

    impl AccelConfigStatic2 {
        /// Disables the accelerometer anti-alias filter.
        pub const ACCEL_AAF_DIS: BitRange = BitRange::new(0, 1);
    }

    /// `IntfConfig4` (bank 1, address 0x7A).
    pub struct IntfConfig4;

    impl IntfConfig4 {
        /// I3C bus mode.
        pub const I3C_BUS_MODE: BitRange = BitRange::new(6, 1);
        /// 0 for 3-wire SPI, 1 for 4-wire SPI.
        pub const SPI_AP_4WIRE: BitRange = BitRange::new(1, 1);
    }

    /// `IntfConfig5` (bank 1, address 0x7B).
    pub struct IntfConfig5;

    impl IntfConfig5 {
        /// Function of pin 9: 0 INT2, 1 FSYNC, 2 CLKIN.
        pub const PIN9_FUNCTION: BitRange = BitRange::new(1, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_range_mask() {
        let field = BitRange::new(5, 3);
        assert_eq!(field.mask(), 0b111);
        assert_eq!(field.shifted_mask(), 0b1110_0000);
        assert_eq!(field.extract(0b1010_0000), 0b101);
        assert_eq!(field.insert(0b0001_1111, 0b101), 0b1011_1111);
    }

    #[test]
    fn bit_range_full_byte() {
        let field = BitRange::new(0, 8);
        assert_eq!(field.mask(), 0xFF);
        assert_eq!(field.shifted_mask(), 0xFF);
        assert_eq!(field.extract(0xA5), 0xA5);
        assert_eq!(field.insert(0x00, 0x5A), 0x5A);
    }
}
