//! Status byte decoding.

use crate::command::{STATUS_BUSY, STATUS_CALIBRATED};

/// Decoded AHT10 status byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Status(u8);

impl Status {
    /// Wraps a raw status byte.
    pub const fn from_raw(raw: u8) -> Self {
        Self(raw)
    }

    /// Raw status byte as read from the sensor.
    pub const fn raw(&self) -> u8 {
        self.0
    }

    /// `true` while a measurement is in progress.
    pub const fn is_busy(&self) -> bool {
        self.0 & STATUS_BUSY != 0
    }

    /// `true` once the calibration coefficients are loaded.
    pub const fn is_calibrated(&self) -> bool {
        self.0 & STATUS_CALIBRATED != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_bits() {
        let s = Status::from_raw(0x98);
        assert!(s.is_busy());
        assert!(s.is_calibrated());
        assert_eq!(s.raw(), 0x98);

        let s = Status::from_raw(0x00);
        assert!(!s.is_busy());
        assert!(!s.is_calibrated());
    }
}
