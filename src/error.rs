//! Driver error type.

/// Errors returned by the driver.
///
/// `E` is the error type of the underlying I²C bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<E> {
    /// Underlying I²C bus error (NACK, arbitration loss, ...).
    I2c(E),
    /// The sensor reports that its calibration coefficients are not loaded.
    ///
    /// Call [`Aht10::init`](crate::Aht10::init) or
    /// [`Aht10::recover`](crate::Aht10::recover).
    NotCalibrated,
    /// The sensor stayed busy for longer than the configured poll limit.
    Timeout,
    /// The sensor answered with a frame that cannot be a valid reading
    /// (all-zero data, a typical symptom of a glitch or a brown-out).
    InvalidData,
}

impl<E> Error<E> {
    /// `true` for errors that
    /// [`Aht10::recover`](crate::Aht10::recover) can usually fix
    /// (everything except a bus error).
    pub fn is_recoverable(&self) -> bool {
        !matches!(self, Error::I2c(_))
    }

    /// Returns the bus error, if this is one.
    pub fn into_i2c(self) -> Option<E> {
        match self {
            Error::I2c(e) => Some(e),
            _ => None,
        }
    }
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::I2c(e) => write!(f, "I2C bus error: {:?}", e),
            Error::NotCalibrated => f.write_str("AHT10 is not calibrated"),
            Error::Timeout => f.write_str("AHT10 measurement timed out"),
            Error::InvalidData => f.write_str("AHT10 returned invalid data"),
        }
    }
}

impl<E: core::fmt::Debug> core::error::Error for Error<E> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recoverable_classification() {
        assert!(!Error::I2c(()).is_recoverable());
        assert!(Error::<()>::Timeout.is_recoverable());
        assert!(Error::<()>::NotCalibrated.is_recoverable());
        assert!(Error::<()>::InvalidData.is_recoverable());
    }

    #[test]
    fn into_i2c_extracts_bus_error() {
        assert_eq!(Error::I2c(7u8).into_i2c(), Some(7));
        assert_eq!(Error::<u8>::Timeout.into_i2c(), None);
    }

    #[test]
    fn display_messages() {
        assert_eq!(
            format!("{}", Error::<u8>::Timeout),
            "AHT10 measurement timed out"
        );
        assert_eq!(format!("{}", Error::I2c(3u8)), "I2C bus error: 3");
    }
}
