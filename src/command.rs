//! AHT10 opcodes, status bits and frame constants.

/// Fixed 7-bit I²C address of the AHT10.
pub const DEFAULT_ADDRESS: u8 = 0x38;

/// Soft reset command (single byte).
pub const SOFT_RESET: u8 = 0xBA;

/// Initialisation / calibration enable command.
pub const INITIALIZE: [u8; 3] = [0xE1, 0x08, 0x00];

/// Trigger a single temperature + humidity measurement.
pub const TRIGGER_MEASUREMENT: [u8; 3] = [0xAC, 0x33, 0x00];

/// Status bit 7: a measurement is in progress.
pub const STATUS_BUSY: u8 = 0x80;

/// Status bit 3: calibration coefficients are loaded.
pub const STATUS_CALIBRATED: u8 = 0x08;

/// Length of a measurement frame: 1 status byte + 5 data bytes.
pub const FRAME_LEN: usize = 6;

/// Full-scale value (2^20) of the raw 20-bit readings.
pub const RAW_FULL_SCALE: u32 = 1 << 20;
