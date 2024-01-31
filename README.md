# ICM42688P

An SPI [embedded-hal] driver for [ICM-42688-P].

[embedded-hal]: https://github.com/rust-embedded/embedded-hal
[ICM-42688-P]: https://invensense.tdk.com/products/motion-tracking/6-axis/icm-42688-p/

## Features

- Blocking SPI transport with an external chip-select pin.
- Device ID verification and soft reset.
- Accelerometer and gyroscope configuration:
  - full-scale ranges from ±2 g to ±16 g and ±15.625 °/s to ±2000 °/s,
  - output data rates from 1.5625 Hz to 32 kHz,
  - low-power, low-noise and standby modes,
  - UI filter bandwidth and order.
- Burst reads of acceleration, angular velocity and temperature.
- FIFO configuration, packet decoding (16-bit and 20-bit packets), timestamps,
  watermark and lost-packet counters.
- INT1/INT2 pin configuration, interrupt routing and status flags.
- Access to every register bank through the low-level register API.

## Usage

The SPI bus must use mode 0 or mode 3, MSB first, at up to 24 MHz. The
chip-select pin is driven by the driver.

```rust
use icm42688p::{Config, Icm42688p};

let mut imu = Icm42688p::new(spi, chip_select, delay)?;
imu.reset()?;
imu.configure(Config::default())?;

let [x, y, z] = imu.acceleration_g()?;
let [gx, gy, gz] = imu.angular_velocity_dps()?;
let temperature = imu.temperature_celsius()?;
```

`Config::default()` enables both sensors in low-noise mode at 1 kHz with
±16 g and ±2000 °/s ranges. Use `with_config` to reset and configure in one
step:

```rust
let mut imu = Icm42688p::with_config(spi, chip_select, delay, config)?;
```

Raw samples and a single-burst read are also available:

```rust
let data = imu.read_sensor_data()?;
let acceleration_g = data.acceleration_g(imu.accel_range()?);
let angular_velocity_dps = data.angular_velocity_dps(imu.gyro_range()?);
```

### FIFO

```rust
use icm42688p::{FifoConfig, FifoMode};

imu.set_fifo_config(FifoConfig {
    mode: FifoMode::Stream,
    watermark: 128,
    accel_enabled: true,
    gyro_enabled: true,
    temperature_enabled: true,
    ..default()
})?;

while let Some(packet) = imu.read_fifo_packet()? {
    if let Some(acceleration) = packet.acceleration_g(imu.accel_range()?) {
        // ...
    }
}
```

### Interrupts

```rust
use icm42688p::{
    InterruptPin, InterruptPinConfig, InterruptSources,
    InterruptMode, InterruptDrive, InterruptPolarity,
};

imu.configure_interrupt_pin(
    InterruptPin::Int1,
    InterruptPinConfig {
        mode: InterruptMode::Latched,
        drive: InterruptDrive::PushPull,
        polarity: InterruptPolarity::ActiveHigh,
    },
)?;
imu.set_interrupt_sources(InterruptPin::Int1, InterruptSources::DATA_READY)?;
```

## License

Licensed under either of

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT license](LICENSE-MIT)

at your option.
