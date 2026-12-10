# hasard-aht10

[![Crates.io](https://img.shields.io/crates/v/hasard-aht10.svg)](https://crates.io/crates/hasard-aht10)
[![Docs.rs](https://img.shields.io/docsrs/hasard-aht10)](https://docs.rs/hasard-aht10)
[![CI](https://github.com/jorgeandrecastro/hasard-aht10/actions/workflows/ci.yml/badge.svg)](https://github.com/jorgeandrecastro/hasard-aht10/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![No Std](https://img.shields.io/badge/no__std-compatible-green.svg)](https://docs.rs/hasard-aht10)
[![GitHub](https://img.shields.io/badge/GitHub-jorgeandrecastro-181717?logo=github)](https://github.com/jorgeandrecastro/hasard-aht10)

Asynchronous `no_std` driver for the **AHT10** temperature and humidity sensor
over I²C, part of the [Hasard](https://github.com/jorgeandrecastro/Hasard)
ecosystem.

## Features

- Async API on `embedded-hal-async` 1.0, zero allocation, zero `unsafe`
- Professional error handling: typed `Error<E>`, recoverable-error
  classification, automatic recovery and retry
- Detects lost calibration and implausible (all-zero) frames
- Configurable timings and busy-poll limit (`Config`)
- `f32` conversions (°C, °F, %RH) and **integer-only** conversions
  (milli-units) for MCUs without an FPU
- Optional `defmt` support

## Backends

Select one of two mutually exclusive backends:

| Backend | Cargo configuration                                   | Time crate     |
|---------|-------------------------------------------------------|----------------|
| `riscv` | default                                               | `hasard-time`  |
| `arm`   | `default-features = false, features = ["arm"]`        | `embassy-time` |
| none    | `default-features = false` (bring your own `DelayNs`) | -              |

Do not enable features from both backend families, including their individual
`time-*` features. The application must provide the selected framework's time
driver.

## Installation

```toml
# RISC-V / Hasard
hasard-aht10 = "0.1"

# ARM / Embassy
hasard-aht10 = { version = "0.1", default-features = false, features = ["arm"] }
```

## Usage

```rust
use embedded_hal_async::i2c::I2c;
use hasard_aht10::{Aht10, Error};

async fn run<I: I2c>(i2c: I) -> Result<(), Error<I::Error>> {
    let mut sensor = Aht10::new_with_timer(i2c);
    sensor.init().await?;

    // Measure, with up to 2 automatic recoveries on recoverable errors.
    let m = sensor.measure_with_retry(2).await?;

    let t = m.temperature_celsius();               // f32, °C
    let h = m.humidity_percent();                  // f32, %RH

    let t_milli = m.temperature_milli_celsius();   // 23_450 = 23.450 °C
    let h_milli = m.humidity_milli_percent();      // 51_200 = 51.200 %RH
    Ok(())
}
```

With your own delay: `Aht10::new(i2c, my_delay)`.

### Configuration

```rust
use hasard_aht10::{Aht10, Config};

let sensor = Aht10::new_with_timer(i2c)
    .with_address(0x38)
    .with_config(Config::DEFAULT.with_max_polls(20).with_poll_interval_ms(5));
```

## Error handling

| Variant                | Meaning                                  | Recoverable |
|------------------------|------------------------------------------|-------------|
| `Error::I2c(e)`        | Bus failure (NACK, arbitration, ...)     | no          |
| `Error::NotCalibrated` | Calibration flag not set                 | yes         |
| `Error::Timeout`       | Sensor stayed busy past `max_polls`      | yes         |
| `Error::InvalidData`   | Implausible all-zero frame               | yes         |

`Error::is_recoverable()` tells them apart. `Aht10::recover()` performs a soft
reset and re-calibration; `Aht10::measure_with_retry(n)` calls it for you.
`Error` implements `Display` and `core::error::Error`.

## Wiring

| AHT10 | MCU     |
|-------|---------|
| VIN   | 3.3 V   |
| GND   | GND     |
| SDA   | I²C SDA |
| SCL   | I²C SCL |

The AHT10 address is fixed at `0x38`; use `with_address` for clones or
multiplexers.

## Architecture

| Module        | Role                                                    |
|---------------|---------------------------------------------------------|
| `command`     | AHT10 opcodes, status bits and frame constants          |
| `config`      | Timing and polling parameters (`Config`)                |
| `error`       | `Error<E>` with recovery classification                 |
| `status`      | Status byte decoding (`Status`)                         |
| `measurement` | `Measurement` with float and integer-only conversions   |
| `driver`      | `Aht10`: init, recovery, measurement                    |
| `delay`       | `TimerDelay` for the selected backend                   |

## API overview

| Item                          | Description                                        |
|-------------------------------|----------------------------------------------------|
| `Aht10::new_with_timer`       | Driver using the selected time backend             |
| `Aht10::new`                  | Driver with your own `DelayNs`                     |
| `Aht10::init`                 | Power-up wait, reset, calibration, check           |
| `Aht10::recover`              | Soft reset + re-calibration                        |
| `Aht10::soft_reset`           | Reset only                                         |
| `Aht10::status`               | Read the status byte                               |
| `Aht10::measure`              | Single measurement                                 |
| `Aht10::measure_with_retry`   | Measurement with automatic recovery                |
| `Aht10::read`                 | Shortcut returning `(°C, %RH)`                     |
| `Aht10::release`              | Give back the I²C bus and the delay                |

## Minimum Supported Rust Version

Rust 1.85 or newer (edition 2024, like the other Hasard crates).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
