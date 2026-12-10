//! Temperature / humidity reading and unit conversions.

use crate::command::{FRAME_LEN, RAW_FULL_SCALE};

const RAW_MASK: u32 = RAW_FULL_SCALE - 1;

/// A single temperature / humidity reading (raw 20-bit values).
///
/// Provides `f32` conversions and **integer-only** conversions
/// (thousandths of a unit) for MCUs without an FPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Measurement {
    raw_humidity: u32,
    raw_temperature: u32,
}

impl Measurement {
    /// Builds a measurement from raw 20-bit values (extra bits are masked).
    pub const fn from_raw(raw_humidity: u32, raw_temperature: u32) -> Self {
        Self {
            raw_humidity: raw_humidity & RAW_MASK,
            raw_temperature: raw_temperature & RAW_MASK,
        }
    }

    /// Decodes a 6-byte frame (status + 5 data bytes).
    ///
    /// Returns `None` for an all-zero data payload, which the sensor never
    /// produces for a real reading (it would mean -50 °C and 0 %RH).
    pub(crate) fn from_frame(b: &[u8; FRAME_LEN]) -> Option<Self> {
        let raw_humidity = ((b[1] as u32) << 12) | ((b[2] as u32) << 4) | ((b[3] as u32) >> 4);
        let raw_temperature = (((b[3] & 0x0F) as u32) << 16) | ((b[4] as u32) << 8) | (b[5] as u32);
        if raw_humidity == 0 && raw_temperature == 0 {
            None
        } else {
            Some(Self {
                raw_humidity,
                raw_temperature,
            })
        }
    }

    /// Raw 20-bit humidity value.
    pub const fn raw_humidity(&self) -> u32 {
        self.raw_humidity
    }

    /// Raw 20-bit temperature value.
    pub const fn raw_temperature(&self) -> u32 {
        self.raw_temperature
    }

    /// Relative humidity in %RH.
    pub fn humidity_percent(&self) -> f32 {
        self.raw_humidity as f32 * 100.0 / RAW_FULL_SCALE as f32
    }

    /// Temperature in degrees Celsius.
    pub fn temperature_celsius(&self) -> f32 {
        self.raw_temperature as f32 * 200.0 / RAW_FULL_SCALE as f32 - 50.0
    }

    /// Temperature in degrees Fahrenheit.
    pub fn temperature_fahrenheit(&self) -> f32 {
        self.temperature_celsius() * 1.8 + 32.0
    }

    /// Relative humidity in thousandths of %RH (`51_200` = 51.2 %RH).
    ///
    /// Integer-only: no floating point is used.
    pub const fn humidity_milli_percent(&self) -> u32 {
        ((self.raw_humidity as u64 * 100_000) >> 20) as u32
    }

    /// Temperature in thousandths of °C (`23_450` = 23.45 °C).
    ///
    /// Integer-only: no floating point is used.
    pub const fn temperature_milli_celsius(&self) -> i32 {
        (((self.raw_temperature as u64 * 200_000) >> 20) as i32) - 50_000
    }

    /// Temperature in thousandths of °F.
    ///
    /// Integer-only: no floating point is used.
    pub const fn temperature_milli_fahrenheit(&self) -> i32 {
        self.temperature_milli_celsius() * 9 / 5 + 32_000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_mid_scale_frame() {
        let m = Measurement::from_frame(&[0x18, 0x80, 0x00, 0x08, 0x00, 0x00]).unwrap();
        assert_eq!(m.raw_humidity(), 0x80000);
        assert_eq!(m.raw_temperature(), 0x80000);
        assert!((m.humidity_percent() - 50.0).abs() < 1e-3);
        assert!((m.temperature_celsius() - 50.0).abs() < 1e-3);
        assert!((m.temperature_fahrenheit() - 122.0).abs() < 1e-2);
        assert_eq!(m.humidity_milli_percent(), 50_000);
        assert_eq!(m.temperature_milli_celsius(), 50_000);
        assert_eq!(m.temperature_milli_fahrenheit(), 122_000);
    }

    #[test]
    fn rejects_all_zero_payload() {
        assert_eq!(Measurement::from_frame(&[0x18, 0, 0, 0, 0, 0]), None);
    }

    #[test]
    fn extremes() {
        let low = Measurement::from_raw(0, 0);
        assert_eq!(low.temperature_milli_celsius(), -50_000);
        assert_eq!(low.humidity_milli_percent(), 0);

        let high = Measurement::from_raw(u32::MAX, u32::MAX);
        assert_eq!(high.raw_humidity(), RAW_FULL_SCALE - 1);
        assert!(high.humidity_milli_percent() <= 100_000);
        assert!(high.temperature_milli_celsius() <= 150_000);
    }

    #[test]
    fn integer_and_float_agree() {
        let m = Measurement::from_raw(0x6B3A1, 0x5C2F0);
        let f = m.temperature_celsius();
        let i = m.temperature_milli_celsius() as f32 / 1000.0;
        assert!((f - i).abs() < 0.01);
        let f = m.humidity_percent();
        let i = m.humidity_milli_percent() as f32 / 1000.0;
        assert!((f - i).abs() < 0.01);
    }
}
