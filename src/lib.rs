//! # hasard-aht10
//!
//! Asynchronous `no_std` driver for the AHT10 temperature and humidity sensor
//! over I²C, part of the [Hasard](https://github.com/jorgeandrecastro/Hasard)
//! ecosystem.
//!
//! Select one of two mutually exclusive backends:
//!
//! - `riscv` (default): Hasard async time dependencies for RISC-V.
//! - `arm`: Embassy time dependencies for ARM/Cortex-M.
//!
//! For Embassy, disable default features and select `arm`:
//!
//! ```toml
//! hasard-aht10 = { version = "0.1", default-features = false, features = ["arm"] }
//! ```
//!
//! Do not enable features from both backend families, including their
//! individual `time-*` features. The application must provide the selected
//! framework's time driver. Without any backend feature, the driver still
//! works with your own [`DelayNs`](embedded_hal_async::delay::DelayNs).
//!
//! The crate is organized into independent layers:
//!
//! | Module          | Role                                                    |
//! | --------------- | ------------------------------------------------------- |
//! | [`command`]     | AHT10 opcodes, status bits and frame constants          |
//! | [`config`]      | Timing and polling parameters ([`Config`])              |
//! | [`error`]       | [`Error`] type with recovery classification             |
//! | [`status`]      | Status byte decoding ([`Status`])                       |
//! | [`measurement`] | [`Measurement`] with `f32` and integer-only conversions |
//! | [`driver`]      | [`Aht10`]: init, recovery, measurement                  |
//!
//! ## Error handling
//!
//! Every fallible method returns `Result<_, Error<I2C::Error>>`:
//!
//! | Variant                   | Meaning                                | Recoverable |
//! | ------------------------- | -------------------------------------- | ----------- |
//! | [`Error::I2c`]            | Bus failure (NACK, arbitration, ...)   | no          |
//! | [`Error::NotCalibrated`]  | Calibration flag not set               | yes         |
//! | [`Error::Timeout`]        | Sensor stayed busy past `max_polls`    | yes         |
//! | [`Error::InvalidData`]    | Implausible all-zero frame             | yes         |
//!
//! [`Aht10::measure_with_retry`] automatically calls [`Aht10::recover`]
//! (soft reset + calibration) on recoverable errors.
//!
//! ## Example
//!
//! ```ignore
//! use hasard_aht10::Aht10;
//! use embedded_hal_async::i2c::I2c;
//!
//! async fn run<I: I2c>(i2c: I) -> Result<(), hasard_aht10::Error<I::Error>> {
//!     let mut sensor = Aht10::new_with_timer(i2c);
//!     sensor.init().await?;
//!
//!     let m = sensor.measure_with_retry(2).await?;
//!     let _t = m.temperature_celsius();           // f32, °C
//!     let _h = m.humidity_percent();              // f32, %RH
//!     let _t_milli = m.temperature_milli_celsius(); // 23_450 = 23.450 °C, no FPU
//!     Ok(())
//! }
//! ```
//!
//! ## Notes
//!
//! - The AHT10 has a **fixed I²C address** of `0x38`.
//! - It needs at least 40 ms after power-up; [`Aht10::init`] waits for it.
//! - The AHT10 provides no CRC (unlike the AHT20).

#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![forbid(unsafe_code)]

#[cfg(all(feature = "time-riscv", feature = "time-arm"))]
compile_error!(
    "the `riscv` and `arm` backends are mutually exclusive: enable features from one family only"
);

pub mod command;
pub mod config;
pub mod driver;
pub mod error;
pub mod measurement;
pub mod status;

#[cfg(any(feature = "time-riscv", feature = "time-arm"))]
pub mod delay;

#[cfg(test)]
mod test_util;

pub use command::DEFAULT_ADDRESS;
pub use config::Config;
#[cfg(any(feature = "time-riscv", feature = "time-arm"))]
pub use delay::TimerDelay;
pub use driver::Aht10;
pub use error::Error;
pub use measurement::Measurement;
pub use status::Status;
