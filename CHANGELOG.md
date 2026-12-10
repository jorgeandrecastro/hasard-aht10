# Changelog

## [0.1.0] - 2026-12-10

### Added
- Initial release.
- Async driver on `embedded-hal-async` 1.0 (`I2c` + `DelayNs`).
- Layered modules: `command`, `config`, `error`, `status`, `measurement`, `driver`.
- Backend features aligned with the Hasard ecosystem: `riscv` / `time-riscv`
  (`hasard-time`) and `arm` / `time-arm` (`embassy-time`), mutually exclusive.
- `TimerDelay` and `Aht10::new_with_timer` for the selected backend.
- `Error<E>` (`I2c`, `NotCalibrated`, `Timeout`, `InvalidData`) with
  `is_recoverable()`, `Display` and `core::error::Error`.
- `Config` with datasheet timings; `with_address` / `with_config` builders.
- `recover()` and `measure_with_retry(n)` for automatic recovery.
- Detection of lost calibration and implausible all-zero frames.
- `f32` and integer-only conversions (°C, °F, %RH) for FPU-less MCUs.
- Optional `defmt` feature.
