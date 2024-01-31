use bitflags::bitflags;

/// Interrupt output pin.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum InterruptPin {
    /// INT1 pin.
    Int1,
    /// INT2 pin.
    Int2,
}

/// Interrupt output mode.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum InterruptMode {
    /// Pulse mode.
    #[default]
    Pulsed = 0,
    /// Latched mode.
    Latched = 1,
}

impl From<u8> for InterruptMode {
    fn from(value: u8) -> Self {
        if value & 1 == 0 {
            Self::Pulsed
        } else {
            Self::Latched
        }
    }
}

/// Interrupt output drive circuit.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum InterruptDrive {
    /// Open-drain output.
    #[default]
    OpenDrain = 0,
    /// Push-pull output.
    PushPull = 1,
}

impl From<u8> for InterruptDrive {
    fn from(value: u8) -> Self {
        if value & 1 == 0 {
            Self::OpenDrain
        } else {
            Self::PushPull
        }
    }
}

/// Interrupt output polarity.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum InterruptPolarity {
    /// Active low.
    #[default]
    ActiveLow = 0,
    /// Active high.
    ActiveHigh = 1,
}

impl From<u8> for InterruptPolarity {
    fn from(value: u8) -> Self {
        if value & 1 == 0 {
            Self::ActiveLow
        } else {
            Self::ActiveHigh
        }
    }
}

/// Interrupt pulse duration.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum InterruptPulseDuration {
    /// 100 µs, for ODR below 4 kHz.
    #[default]
    Micros100 = 0,
    /// 8 µs, required for ODR of 4 kHz and above.
    Micros8 = 1,
}

/// Configuration of an interrupt output pin.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct InterruptPinConfig {
    /// Output mode.
    pub mode: InterruptMode,
    /// Output drive circuit.
    pub drive: InterruptDrive,
    /// Output polarity.
    pub polarity: InterruptPolarity,
}

bitflags! {
    /// Interrupt sources that can be routed to INT1 or INT2.
    #[derive(Clone, Copy, Eq, PartialEq, Debug, Default)]
    pub struct InterruptSources: u8 {
        /// UI FSYNC interrupt.
        const UI_FSYNC = 1 << 6;
        /// PLL ready interrupt.
        const PLL_READY = 1 << 5;
        /// Reset done interrupt.
        const RESET_DONE = 1 << 4;
        /// UI data ready interrupt.
        const DATA_READY = 1 << 3;
        /// FIFO threshold interrupt.
        const FIFO_THRESHOLD = 1 << 2;
        /// FIFO full interrupt.
        const FIFO_FULL = 1 << 1;
        /// AGC ready interrupt.
        const AGC_READY = 1 << 0;
    }

    /// Motion interrupt sources that can be routed to INT1 or INT2.
    #[derive(Clone, Copy, Eq, PartialEq, Debug, Default)]
    pub struct MotionInterruptSources: u8 {
        /// I3C protocol error interrupt.
        const I3C_PROTOCOL_ERROR = 1 << 6;
        /// Significant motion detection interrupt.
        const SMD = 1 << 3;
        /// Z-axis wake-on-motion interrupt.
        const WOM_Z = 1 << 2;
        /// Y-axis wake-on-motion interrupt.
        const WOM_Y = 1 << 1;
        /// X-axis wake-on-motion interrupt.
        const WOM_X = 1 << 0;
    }

    /// Interrupt status flags from `INT_STATUS`.
    #[derive(Clone, Copy, Eq, PartialEq, Debug, Default)]
    pub struct InterruptStatus: u8 {
        /// UI FSYNC interrupt.
        const UI_FSYNC = 1 << 6;
        /// PLL ready interrupt.
        const PLL_READY = 1 << 5;
        /// Reset done interrupt.
        const RESET_DONE = 1 << 4;
        /// UI data ready interrupt.
        const DATA_READY = 1 << 3;
        /// FIFO threshold interrupt.
        const FIFO_THRESHOLD = 1 << 2;
        /// FIFO full interrupt.
        const FIFO_FULL = 1 << 1;
        /// AGC ready interrupt.
        const AGC_READY = 1 << 0;
    }

    /// Interrupt status flags from `INT_STATUS2`.
    #[derive(Clone, Copy, Eq, PartialEq, Debug, Default)]
    pub struct MotionInterruptStatus: u8 {
        /// Significant motion detection interrupt.
        const SMD = 1 << 3;
        /// Z-axis wake-on-motion interrupt.
        const WOM_Z = 1 << 2;
        /// Y-axis wake-on-motion interrupt.
        const WOM_Y = 1 << 1;
        /// X-axis wake-on-motion interrupt.
        const WOM_X = 1 << 0;
    }

    /// Interrupt status flags from `INT_STATUS3`.
    #[derive(Clone, Copy, Eq, PartialEq, Debug, Default)]
    pub struct ApexInterruptStatus: u8 {
        /// Step detection interrupt.
        const STEP_DETECT = 1 << 5;
        /// Step count overflow interrupt.
        const STEP_COUNT_OVERFLOW = 1 << 4;
        /// Tilt detection interrupt.
        const TILT_DETECT = 1 << 3;
        /// Wake event interrupt.
        const WAKE = 1 << 2;
        /// Sleep event interrupt.
        const SLEEP = 1 << 1;
        /// Tap detection interrupt.
        const TAP_DETECT = 1 << 0;
    }
}
